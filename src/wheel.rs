//! What a radial menu needs on every system: where the finger points, and how the mouse gets
//! there.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep};
use tracing::warn;

/// How often the mouse moves, and how far at most each time, so that no game misses a movement...
const TICK: Duration = Duration::from_millis(8);
const STRIDE: f64 = 12.0;
/// ...but it gets from the middle to any place in so many steps.
const STEPS: f64 = 10.0;
/// If a step is so late, odial was stopped, and someone else may be at the screen. The next effect
/// of the dial only comes if that is not so.
pub const PATIENCE: Duration = Duration::from_millis(500);
/// The stick, or the mouse, goes back so long after the button, because the game has to see where
/// it points when the button is released.
pub const AFTER: Duration = Duration::from_millis(60);

/// To the right and down, with the length 1. 0 degrees are up.
pub fn direction(degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (sin, -cos)
}

/// The next step of the mouse, in whole units. None is left at the place closest to `to`, so it
/// does not matter how the mouse has come there.
pub fn stride(at: (i32, i32), to: (f64, f64), longest: f64) -> (i32, i32) {
    let (x, y) = (to.0.round() - f64::from(at.0), to.1.round() - f64::from(at.1));
    let part = (longest / x.hypot(y)).min(1.0);
    ((x * part).round() as i32, (y * part).round() as i32)
}

/// A task that ends when this is dropped.
pub struct Task(JoinHandle<()>);

impl Task {
    /// Must be called within a Tokio runtime.
    pub fn start(task: impl Future<Output = ()> + Send + 'static) -> Self {
        Self(tokio::spawn(task))
    }

    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }
}

impl Drop for Task {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// One movement of the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// From the place before.
    pub by: (i32, i32),
    /// Where it leads, seen from where the mouse was at first.
    pub at: (i32, i32),
}

/// The mouse on its way, as long as this exists.
pub struct Way {
    to: watch::Sender<(f64, f64)>,
    /// How far it has come.
    at: Arc<Mutex<(i32, i32)>>,
    _task: Task,
}

impl Way {
    /// Moves the mouse in small steps, which `send` carries out, to this place and later to others.
    /// All are seen from where it is now, and `reach` is how far they are. Must be called within a
    /// Tokio runtime.
    pub fn start(
        to: (f64, f64),
        reach: f64,
        send: impl FnMut(Step) -> io::Result<()> + Send + 'static,
    ) -> Self {
        let (to, targets) = watch::channel(to);
        let at = Arc::default();
        let task = move_mouse(send, targets, Arc::clone(&at), STRIDE.max(reach / STEPS));
        Self { to, at, _task: Task::start(task) }
    }

    pub fn turn(&self, to: (f64, f64)) {
        self.to.send_replace(to);
    }

    /// Stops the mouse, and says how far it has come.
    pub fn end(self) -> (i32, i32) {
        *self.at.lock().unwrap()
    }
}

/// Goes to the latest target until it is ended.
async fn move_mouse(
    mut send: impl FnMut(Step) -> io::Result<()>,
    mut targets: watch::Receiver<(f64, f64)>,
    place: Arc<Mutex<(i32, i32)>>,
    longest: f64,
) {
    let mut pause = TICK;
    loop {
        let to = *targets.borrow_and_update();
        let from = *place.lock().unwrap();
        // Windows only looks at the clock every 16 ms, so two steps can be due at once.
        let due = pause.div_duration_f64(TICK).round().max(1.0);
        let by = stride(from, to, longest * due);
        if by == (0, 0) || pause > PATIENCE {
            if targets.changed().await.is_err() {
                return;
            }
            pause = TICK;
            continue;
        }
        let at = (from.0 + by.0, from.1 + by.1);
        if let Err(error) = send(Step { by, at }) {
            return warn!("cannot move the mouse: {error}");
        }
        *place.lock().unwrap() = at;
        let start = Instant::now();
        sleep(TICK).await;
        pause = start.elapsed();
    }
}

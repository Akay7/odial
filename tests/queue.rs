//! The threads that write the log on Windows, with an output that is as slow as the test wants.

#![cfg(target_os = "windows")]

use std::io::{self, Write};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::sleep;
use std::time::{Duration, Instant};

use odial::windows::queue::Queue;

const LIMIT: Duration = Duration::from_secs(10);
/// Of the queues here: five lines.
const ROOM: usize = 50;

/// Takes each message only when the test lets it, or after the limit.
struct Output {
    begun: mpsc::Sender<()>,
    allowed: mpsc::Receiver<()>,
    written: Arc<Mutex<String>>,
}

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _ = self.begun.send(());
        let _ = self.allowed.recv_timeout(LIMIT);
        *self.written.lock().unwrap() += std::str::from_utf8(bytes).unwrap();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Rig {
    queue: Queue,
    begun: mpsc::Receiver<()>,
    /// Without it, the output takes everything at once.
    allow: Option<mpsc::Sender<()>>,
    written: Arc<Mutex<String>>,
}

impl Rig {
    fn new() -> Self {
        let ((begin, begun), (allow, allowed)) = (mpsc::channel(), mpsc::channel());
        let written = Arc::<Mutex<String>>::default();
        let output = Output { begun: begin, allowed, written: written.clone() };
        let queue = Queue::start("test", ROOM, output).unwrap();
        Self { queue, begun, allow: Some(allow), written }
    }

    fn push(&self, numbers: impl IntoIterator<Item = usize>) {
        for number in numbers {
            self.queue.push(line(number).as_bytes());
        }
    }

    /// Waits until the output has got one more message, which it may not have taken yet.
    fn begins(&self) {
        self.begun.recv_timeout(LIMIT).expect("nothing is written");
    }

    /// Lets the output take everything, and returns it.
    fn all(&mut self) -> String {
        self.allow = None;
        self.queue.finish(Instant::now() + LIMIT);
        self.written.lock().unwrap().clone()
    }
}

/// Has ten bytes.
fn line(number: usize) -> String {
    format!("line {number:4}\n")
}

fn lines(numbers: impl IntoIterator<Item = usize>) -> String {
    numbers.into_iter().map(line).collect()
}

fn missing(count: usize) -> String {
    format!("Lines missing here, because writing was too slow: {count}\n")
}

#[test]
fn lines_keep_their_order_and_the_end_waits_for_them() {
    let mut rig = Rig::new();
    for number in 0..200 {
        rig.push([number]);
        // All at the end if it did not wait.
        assert!(number % 5 != 4 || rig.all() == lines(0..=number), "{number}");
    }
}

#[test]
fn a_blocked_output_holds_nobody_up() {
    let (blocked, mut other) = (Rig::new(), Rig::new());
    let start = Instant::now();
    blocked.push(0..1000);
    other.push([1]);
    assert_eq!(other.all(), lines([1]));
    blocked.queue.finish(Instant::now() + Duration::from_millis(100));
    let waited = start.elapsed();
    assert!((100..2000).contains(&waited.as_millis()), "{waited:?}");
    assert_eq!(*blocked.written.lock().unwrap(), "");
}

#[test]
fn it_says_how_many_lines_are_missing_and_where() {
    let mut rig = Rig::new();
    rig.push([0]);
    rig.begins();
    // Five have room, two have not.
    rig.push(1..8);
    rig.allow.as_ref().unwrap().send(()).unwrap();
    rig.begins();
    // The first two are on their way, so one has room again, and three have not.
    rig.push(8..12);
    let expected = lines(0..6) + &missing(2) + &line(8) + &missing(3);
    assert_eq!(rig.all(), expected, "also if no other line follows");
    rig.push([12]);
    assert_eq!(rig.all(), expected + &line(12), "only once");
}

/// More than there is room for, but it is the only one.
#[test]
fn a_long_line_is_not_left_out() {
    let mut rig = Rig::new();
    rig.queue.push(&[b'x'; 2 * ROOM]);
    assert_eq!(rig.all(), "x".repeat(2 * ROOM));
}

#[test]
fn the_rest_is_written_after_the_queue_is_gone() {
    let Rig { queue, begun: _begun, allow, written } = Rig::new();
    queue.push(lines(0..3).as_bytes());
    drop((queue, allow));
    let start = Instant::now();
    // The thread has the other one until it ends.
    while Arc::strong_count(&written) > 1 {
        assert!(start.elapsed() < LIMIT, "the thread goes on");
        sleep(Duration::from_millis(1));
    }
    assert_eq!(*written.lock().unwrap(), lines(0..3));
}

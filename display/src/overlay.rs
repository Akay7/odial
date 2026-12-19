//! Puts the picture on the screen, above everything else and out of the way of the mouse.

use std::time::Duration;

use anyhow::{Context, anyhow};
use odial::config::{Display, Position};
use resvg::tiny_skia::Pixmap;
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, Region};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::generic::Generic;
use smithay_client_toolkit::reexports::calloop::{
    EventLoop, Interest, LoopHandle, Mode, PostAction,
};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::reexports::client::globals::registry_queue_init;
use smithay_client_toolkit::reexports::client::protocol::{wl_output, wl_shm, wl_surface};
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::slot::SlotPool;
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{delegate_dispatch2, delegate_registry, registry_handlers};

use crate::message::View;
use crate::picture::{Painter, SIZE};
use crate::receiver::Receiver;

const BYTES_PER_PIXEL: u32 = 4;

/// GNOME, for example. Trying again does not help.
#[derive(Debug, thiserror::Error)]
#[error("this desktop has no overlays (layer shell), so the dial cannot be shown")]
pub struct NoOverlays;

struct Overlay {
    registry: RegistryState,
    outputs: OutputState,
    compositor: CompositorState,
    layers: LayerShell,
    shm: Shm,
    pool: SlotPool,
    queue: QueueHandle<Self>,
    painter: Painter,
    place: Display,
    view: View,
    /// Exists while the dial is on.
    surface: Option<Surface>,
    /// Once per message, so that it cannot go on forever.
    may_reopen: bool,
    error: Option<anyhow::Error>,
}

struct Surface {
    layer: LayerSurface,
    scale: u32,
    /// The compositor wants to see this before the first picture.
    configured: bool,
}

/// Shows what arrives at `receiver`. Only returns with an error.
pub fn run(receiver: Receiver, place: Display) -> anyhow::Result<()> {
    let connection = Connection::connect_to_env().context("cannot connect to the desktop")?;
    let (globals, events) = registry_queue_init(&connection)?;
    let queue = events.handle();
    let shm = Shm::bind(&globals, &queue)?;
    let pool = SlotPool::new((SIZE * SIZE * BYTES_PER_PIXEL) as usize, &shm)?;
    let mut overlay = Overlay {
        registry: RegistryState::new(&globals),
        outputs: OutputState::new(&globals, &queue),
        compositor: CompositorState::bind(&globals, &queue)?,
        layers: LayerShell::bind(&globals, &queue).map_err(|_| NoOverlays)?,
        shm,
        pool,
        queue,
        painter: Painter::new(),
        place,
        view: View::Off,
        surface: None,
        may_reopen: false,
        error: None,
    };
    // Look for the fonts now rather than when the dial is first used.
    let sample = View::Function { title: "odial".into(), value: None, unit: None };
    overlay.painter.paint(&sample, 1);

    let mut events_loop = EventLoop::<Overlay>::try_new()?;
    let handle: LoopHandle<_> = events_loop.handle();
    WaylandSource::new(connection, events)
        .insert(handle.clone())
        .map_err(|error| anyhow!("cannot listen to the desktop: {error}"))?;
    let messages = Generic::new(receiver, Interest::READ, Mode::Level);
    handle
        .insert_source(messages, |_, receiver, overlay| {
            if let Some(view) = receiver.latest()? {
                overlay.show(view);
            }
            Ok(PostAction::Continue)
        })
        .map_err(|error| anyhow!("cannot listen to odial: {error}"))?;
    loop {
        events_loop.dispatch(None::<Duration>, &mut overlay)?;
        if let Some(error) = overlay.error.take() {
            return Err(error);
        }
    }
}

impl Overlay {
    fn show(&mut self, view: View) {
        self.may_reopen = true;
        if view == self.view && (view == View::Off || self.surface.is_some()) {
            return;
        }
        self.view = view;
        if self.view == View::Off {
            self.surface = None;
            return;
        }
        if self.surface.is_none() {
            self.reopen();
        }
        self.draw();
    }

    fn reopen(&mut self) {
        match self.open() {
            Ok(surface) => self.surface = Some(surface),
            Err(error) => self.error = Some(error),
        }
    }

    /// Asks for a surface. The picture follows when the desktop has answered.
    fn open(&self) -> anyhow::Result<Surface> {
        let surface = self.compositor.create_surface(&self.queue);
        // Nothing of it takes the mouse.
        let nowhere = Region::new(&self.compositor)?;
        surface.set_input_region(Some(nowhere.wl_region()));
        let name = Some("odial-display");
        let layer =
            self.layers.create_layer_surface(&self.queue, surface, Layer::Overlay, name, None);
        let margin = i32::from(self.place.margin);
        layer.set_anchor(anchor(self.place.position));
        layer.set_margin(margin, margin, margin, margin);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.set_size(SIZE, SIZE);
        layer.commit();
        let scales = self.outputs.outputs().filter_map(|output| self.outputs.info(&output));
        // A good guess until the desktop tells the scale of the screen it chose.
        let scale = scales.map(|output| output.scale_factor).max().unwrap_or(1);
        Ok(Surface { layer, scale: scale.max(1) as u32, configured: false })
    }

    fn draw(&mut self) {
        if let Err(error) = self.try_draw() {
            self.error = Some(error.context("cannot draw the dial"));
        }
    }

    fn try_draw(&mut self) -> anyhow::Result<()> {
        let Some(surface) = self.surface.as_ref().filter(|surface| surface.configured) else {
            return Ok(());
        };
        let picture = self.painter.paint(&self.view, surface.scale);
        let side = (SIZE * surface.scale) as i32;
        let stride = side * BYTES_PER_PIXEL as i32;
        let format = wl_shm::Format::Argb8888;
        let (buffer, canvas) = self.pool.create_buffer(side, side, stride, format)?;
        copy(&picture, canvas);
        let target = surface.layer.wl_surface();
        target.set_buffer_scale(surface.scale as i32);
        target.damage_buffer(0, 0, side, side);
        buffer.attach_to(target)?;
        surface.layer.commit();
        Ok(())
    }
}

/// Wayland wants the bytes of a pixel in the order blue, green, red, alpha.
fn copy(picture: &Pixmap, canvas: &mut [u8]) {
    for (pixel, target) in picture.pixels().iter().zip(canvas.as_chunks_mut::<4>().0) {
        *target = [pixel.blue(), pixel.green(), pixel.red(), pixel.alpha()];
    }
}

fn anchor(position: Position) -> Anchor {
    match position {
        Position::Center => Anchor::empty(),
        Position::Top => Anchor::TOP,
        Position::Bottom => Anchor::BOTTOM,
        Position::Left => Anchor::LEFT,
        Position::Right => Anchor::RIGHT,
        Position::TopLeft => Anchor::TOP | Anchor::LEFT,
        Position::TopRight => Anchor::TOP | Anchor::RIGHT,
        Position::BottomLeft => Anchor::BOTTOM | Anchor::LEFT,
        Position::BottomRight => Anchor::BOTTOM | Anchor::RIGHT,
    }
}

impl LayerShellHandler for Overlay {
    /// The screen is gone, for example, so the dial moves to another one.
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        // If that does not work either, the next message or a new screen opens it.
        if self.surface.take_if(|surface| surface.layer == *layer).is_some()
            && std::mem::take(&mut self.may_reopen)
        {
            self.reopen();
        }
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        _: LayerSurfaceConfigure,
        _: u32,
    ) {
        if let Some(surface) = &mut self.surface
            && surface.layer == *layer
        {
            surface.configured = true;
            self.draw();
        }
    }
}

impl CompositorHandler for Overlay {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        target: &wl_surface::WlSurface,
        factor: i32,
    ) {
        let scale = factor.max(1) as u32;
        if let Some(surface) = &mut self.surface
            && surface.layer.wl_surface() == target
            && surface.scale != scale
        {
            surface.scale = scale;
            self.draw();
        }
    }

    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }

    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}

    fn surface_enter(
        &mut self,
        connection: &Connection,
        queue: &QueueHandle<Self>,
        target: &wl_surface::WlSurface,
        output: &wl_output::WlOutput,
    ) {
        // The toolkit does not report a scale of 1, so our guess would stay.
        if let Some(output) = self.outputs.info(output) {
            self.scale_factor_changed(connection, queue, target, output.scale_factor);
        }
    }

    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for Overlay {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }

    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {
        if self.view != View::Off && self.surface.is_none() {
            self.reopen();
        }
    }

    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}

    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl ShmHandler for Overlay {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for Overlay {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }

    registry_handlers![OutputState];
}

delegate_registry!(Overlay);
delegate_dispatch2!(Overlay);

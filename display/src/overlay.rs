//! Puts the dial on the screen, above everything else. The mouse can drag it, and a click opens
//! the settings.
//!
//! The overlay is an invisible sheet over the free area of the screen, with the dial as a
//! surface on it. So the mouse is measured on something that does not move with the dial.

use std::time::Duration;

use anyhow::{Context, anyhow};
use odial::config::{Config, Display};
use odial::opener::Opener;
use odial::{files, scheme};
use resvg::tiny_skia::Pixmap;
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, Region};
use smithay_client_toolkit::dispatch2::Dispatch2;
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::generic::Generic;
use smithay_client_toolkit::reexports::calloop::{
    EventLoop, Interest, LoopHandle, Mode, PostAction,
};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::reexports::client::globals::registry_queue_init;
use smithay_client_toolkit::reexports::client::protocol::wl_pointer::WlPointer;
use smithay_client_toolkit::reexports::client::protocol::wl_seat::WlSeat;
use smithay_client_toolkit::reexports::client::protocol::wl_subsurface::WlSubsurface;
use smithay_client_toolkit::reexports::client::protocol::wl_surface::WlSurface;
use smithay_client_toolkit::reexports::client::protocol::{wl_output, wl_shm, wl_surface};
use smithay_client_toolkit::reexports::protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::Shape;
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::reexports::protocols::wp::viewporter::client::wp_viewport::{
    self, WpViewport,
};
use smithay_client_toolkit::reexports::protocols::wp::viewporter::client::wp_viewporter::{
    self, WpViewporter,
};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::pointer::cursor_shape::CursorShapeManager;
use smithay_client_toolkit::seat::pointer::{
    BTN_LEFT, PointerEvent, PointerEventKind, PointerHandler,
};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::slot::SlotPool;
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::subcompositor::SubcompositorState;
use smithay_client_toolkit::{delegate_dispatch2, delegate_registry, registry_handlers};

use crate::drag::Drag;
use crate::look::Look;
use crate::message::{Message, View};
use crate::picture::{Painter, strips};
use crate::place::{Place, room};
use crate::receiver::Receiver;
use crate::reload::{self, Requests};

const BYTES_PER_PIXEL: u32 = 4;
/// How often to look whether the settings are open while the dial is on the screen.
const SETTINGS_INTERVAL: Duration = Duration::from_millis(500);

/// GNOME, for example. Trying again does not help.
#[derive(Debug, thiserror::Error)]
#[error("this desktop has no overlays (layer shell), so the dial cannot be shown")]
pub struct NoOverlays;

struct Overlay {
    registry: RegistryState,
    outputs: OutputState,
    seats: SeatState,
    pointer: Option<(WlSeat, WlPointer)>,
    /// Missing on old desktops, which then show any pointer they like.
    cursor: Option<CursorShapeManager>,
    settings: Opener,
    compositor: CompositorState,
    layers: LayerShell,
    subsurfaces: SubcompositorState,
    viewporter: WpViewporter,
    shm: Shm,
    pool: SlotPool,
    queue: QueueHandle<Self>,
    painter: Painter,
    /// The style of `configured`, also for a dial that is on the screen.
    look: Look,
    configured: Display,
    /// Where it was dragged to.
    place: Option<Place>,
    /// While the left button is down.
    drag: Option<Drag>,
    view: View,
    /// As in `Message`.
    other_active: Option<bool>,
    /// Exists while the dial is on the screen.
    surface: Option<Surface>,
    /// Once per message, so that it cannot go on forever.
    may_reopen: bool,
    error: Option<anyhow::Error>,
}

/// The sheet with the dial on it.
struct Surface {
    layer: LayerSurface,
    /// Stretches the one pixel of the sheet.
    viewport: WpViewport,
    dial: WlSurface,
    on_sheet: WlSubsurface,
    level: Layer,
    scale: u32,
    /// Its style is not used here. A new position is for the next time the dial appears.
    configured: Display,
    /// The size of the sheet in points. Unknown until the desktop has answered.
    area: Option<(i32, i32)>,
}

impl Drop for Surface {
    fn drop(&mut self) {
        self.viewport.destroy();
        self.on_sheet.destroy();
        self.dial.destroy();
    }
}

/// Shows what arrives at `receiver`. Uses `load` when `requests` ask for the configuration to be
/// read again. Only returns with an error.
pub fn run(
    receiver: Receiver,
    configured: Display,
    requests: Requests,
    load: impl Fn() -> anyhow::Result<Config> + 'static,
) -> anyhow::Result<()> {
    let connection = Connection::connect_to_env().context("cannot connect to the desktop")?;
    let (globals, events) = registry_queue_init(&connection)?;
    let queue = events.handle();
    let shm = Shm::bind(&globals, &queue)?;
    let look = Look::of(configured.style, configured.size, scheme::chosen);
    let pool = SlotPool::new((look.size * look.size * BYTES_PER_PIXEL) as usize, &shm)?;
    let compositor = CompositorState::bind(&globals, &queue)?;
    let subsurfaces =
        SubcompositorState::bind(compositor.wl_compositor().clone(), &globals, &queue)?;
    let mut overlay = Overlay {
        registry: RegistryState::new(&globals),
        outputs: OutputState::new(&globals, &queue),
        seats: SeatState::new(&globals, &queue),
        pointer: None,
        cursor: CursorShapeManager::bind(&globals, &queue).ok(),
        settings: Opener::default(),
        compositor,
        subsurfaces,
        viewporter: globals.bind(&queue, 1..=1, Silent).map_err(|_| NoOverlays)?,
        layers: LayerShell::bind(&globals, &queue).map_err(|_| NoOverlays)?,
        shm,
        pool,
        queue,
        painter: Painter::new(),
        look,
        configured,
        place: files::display_place().ok().and_then(|path| Place::load(&path)),
        drag: None,
        view: View::Off,
        other_active: None,
        surface: None,
        may_reopen: false,
        error: None,
    };
    // Look for the fonts now rather than when the dial is first used.
    let sample = View::Function { title: "odial".into(), value: None, unit: None };
    overlay.painter.paint(&sample, &overlay.look, 1);

    let mut events_loop = EventLoop::<Overlay>::try_new()?;
    let handle: LoopHandle<_> = events_loop.handle();
    WaylandSource::new(connection, events)
        .insert(handle.clone())
        .map_err(|error| anyhow!("cannot listen to the desktop: {error}"))?;
    let messages = Generic::new(receiver, Interest::READ, Mode::Level);
    handle
        .insert_source(messages, |_, receiver, overlay| {
            if let Some(Message { view, other_active }) = receiver.latest()? {
                overlay.other_active = other_active;
                overlay.show(view);
            }
            Ok(PostAction::Continue)
        })
        .map_err(|error| anyhow!("cannot listen to odial: {error}"))?;
    let requests = Generic::new(requests, Interest::READ, Mode::Level);
    handle
        .insert_source(requests, move |_, requests, overlay| {
            // SAFETY: the file is only read, and stays open.
            if unsafe { requests.get_mut() }.take()? {
                overlay.reconfigure(reload::display(overlay.configured, load()));
            }
            Ok(PostAction::Continue)
        })
        .map_err(|error| anyhow!("cannot listen to signals: {error}"))?;
    loop {
        let interval = overlay.surface.is_some().then_some(SETTINGS_INTERVAL);
        events_loop.dispatch(interval, &mut overlay)?;
        overlay.change_level();
        if let Some(error) = overlay.error.take() {
            return Err(error);
        }
    }
}

impl Overlay {
    fn show(&mut self, view: View) {
        self.may_reopen = true;
        let is_new = view != self.view;
        self.view = view;
        if is_new || self.surface.is_some() != self.is_visible() {
            self.update();
        }
    }

    /// Uses other settings, also for a dial that is on the screen.
    fn reconfigure(&mut self, configured: Display) {
        self.configured = configured;
        // The colours of KDE may have changed, too.
        let look = Look::of(configured.style, configured.size, scheme::chosen);
        let is_new = look != self.look;
        self.look = look;
        if self.surface.is_some() != self.is_visible() {
            self.update();
        } else if is_new {
            self.arrange();
            self.draw();
        }
    }

    fn is_visible(&self) -> bool {
        self.view.is_visible(&self.configured)
    }

    /// Makes the screen show what it should.
    fn update(&mut self) {
        if !self.is_visible() {
            self.close();
            return;
        }
        if self.surface.is_none() {
            self.reopen();
        }
        self.draw();
    }

    /// Takes the dial off the screen, also while it is dragged: the desktop does not tell about
    /// the button any more.
    fn close(&mut self) {
        self.surface = None;
        self.end_drag();
    }

    fn reopen(&mut self) {
        match self.open() {
            Ok(surface) => self.surface = Some(surface),
            Err(error) => self.error = Some(error),
        }
    }

    /// Above everything else, or where the desktop can put the settings window above the dial.
    fn level(&mut self) -> Layer {
        // The settings are only in the way of the dial while they are the active window. On the
        // lower layer, a window that fills the screen would cover the dial.
        let may_be_in_front = self.other_active != Some(true);
        // Always asked, because that also clears away a window that has ended.
        if self.settings.is_open() && may_be_in_front { Layer::Top } else { Layer::Overlay }
    }

    /// The settings may have been opened or closed while the dial is on the screen.
    fn change_level(&mut self) {
        if self.surface.is_none() {
            return;
        }
        let level = self.level();
        if let Some(surface) = &mut self.surface
            && surface.level != level
        {
            surface.level = level;
            surface.layer.set_layer(level);
            surface.layer.commit();
        }
    }

    /// Asks for a sheet. The dial follows when the desktop has told how large it is.
    fn open(&mut self) -> anyhow::Result<Surface> {
        let sheet = self.compositor.create_surface(&self.queue);
        let (on_sheet, dial) = self.subsurfaces.create_subsurface(sheet.clone(), &self.queue);
        // The sheet takes the mouse for the dial.
        dial.set_input_region(Some(Region::new(&self.compositor)?.wl_region()));
        // New pictures appear without waiting for the sheet.
        on_sheet.set_desync();
        let viewport = self.viewporter.get_viewport(&sheet, &self.queue, Silent);
        let name = Some("odial-display");
        let level = self.level();
        let layer = self.layers.create_layer_surface(&self.queue, sheet, level, name, None);
        // As large as possible beside the panels.
        layer.set_anchor(Anchor::all());
        layer.set_size(0, 0);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.commit();
        let scales = self.outputs.outputs().filter_map(|output| self.outputs.info(&output));
        // A good guess until the desktop tells the scale of the screen it chose.
        let scale = scales.map(|output| output.scale_factor).max().unwrap_or(1).max(1) as u32;
        Ok(Surface {
            layer,
            viewport,
            dial,
            on_sheet,
            level,
            scale,
            configured: self.configured,
            area: None,
        })
    }

    /// Where the dial is on its sheet. Unknown until the size of the sheet is.
    fn place(&self) -> Option<Place> {
        let surface = self.surface.as_ref()?;
        Some(Place::choose(self.place, &surface.configured, self.room(surface)?))
    }

    /// How far the dial can go. Unknown until the size of the sheet is.
    fn room(&self, surface: &Surface) -> Option<(i32, i32)> {
        Some(room(surface.area?, self.look.size))
    }

    /// Puts the dial where it belongs and lets it take the mouse there.
    fn arrange(&mut self) {
        if let Err(error) = self.try_arrange() {
            self.error = Some(error.context("cannot place the dial"));
        }
    }

    fn try_arrange(&mut self) -> anyhow::Result<()> {
        let Some(surface) = &self.surface else { return Ok(()) };
        let Some(place) = self.place() else { return Ok(()) };
        // Everything beside the circle belongs to what is below.
        let circle = Region::new(&self.compositor)?;
        for [left, top, width, height] in strips(self.look.size) {
            circle.add(place.x + left, place.y + top, width, height);
        }
        surface.layer.set_input_region(Some(circle.wl_region()));
        surface.on_sheet.set_position(place.x, place.y);
        surface.layer.commit();
        Ok(())
    }

    fn grab(&mut self, mouse: (f64, f64)) {
        self.drag = self.place().map(|place| Drag::new(mouse, place));
    }

    /// Moves the dial with the mouse while the button is down.
    fn follow(&mut self, mouse: (f64, f64)) {
        let Some(surface) = &self.surface else { return };
        let Some(room) = self.room(surface) else { return };
        let Some(place) = self.drag.as_mut().and_then(|drag| drag.motion(mouse, room)) else {
            return;
        };
        if self.place != Some(place) {
            self.place = Some(place);
            surface.on_sheet.set_position(place.x, place.y);
            surface.layer.commit();
        }
    }

    /// Remembers the place, and tells whether it was only a click.
    fn end_drag(&mut self) -> bool {
        let Some(drag) = self.drag.take() else { return false };
        if drag.is_click() {
            return true;
        }
        if let Some(place) = self.place {
            let saved = files::display_place().and_then(|path| Ok(place.save(&path)?));
            if let Err(error) = saved {
                eprintln!("odial-display: cannot remember the place of the dial: {error:#}");
            }
        }
        self.arrange();
        false
    }

    fn open_settings(&mut self) {
        if let Err(error) = self.settings.open() {
            eprintln!("odial-display: {error}");
        }
    }

    fn forget_pointer(&mut self, seat: &WlSeat) {
        if let Some((_, pointer)) = self.pointer.take_if(|(owner, _)| owner == seat) {
            pointer.release();
            self.end_drag();
        }
    }

    fn draw(&mut self) {
        if let Err(error) = self.try_draw() {
            self.error = Some(error.context("cannot draw the dial"));
        }
    }

    fn try_draw(&mut self) -> anyhow::Result<()> {
        let Some(surface) = self.surface.as_ref().filter(|surface| surface.area.is_some()) else {
            return Ok(());
        };
        let picture = self.painter.paint(&self.view, &self.look, surface.scale);
        let side = (self.look.size * surface.scale) as i32;
        let stride = side * BYTES_PER_PIXEL as i32;
        let format = wl_shm::Format::Argb8888;
        let (buffer, canvas) = self.pool.create_buffer(side, side, stride, format)?;
        copy(&picture, canvas);
        surface.dial.set_buffer_scale(surface.scale as i32);
        surface.dial.damage_buffer(0, 0, side, side);
        buffer.attach_to(&surface.dial)?;
        surface.dial.commit();
        Ok(())
    }
}

/// Wayland wants the bytes of a pixel in the order blue, green, red, alpha.
fn copy(picture: &Pixmap, canvas: &mut [u8]) {
    for (pixel, target) in picture.pixels().iter().zip(canvas.as_chunks_mut::<4>().0) {
        *target = [pixel.blue(), pixel.green(), pixel.red(), pixel.alpha()];
    }
}

/// For objects that the desktop never sends anything about.
struct Silent;

impl Dispatch2<WpViewporter, Overlay> for Silent {
    fn event(
        &self,
        _: &mut Overlay,
        _: &WpViewporter,
        _: wp_viewporter::Event,
        _: &Connection,
        _: &QueueHandle<Overlay>,
    ) {
    }
}

impl Dispatch2<WpViewport, Overlay> for Silent {
    fn event(
        &self,
        _: &mut Overlay,
        _: &WpViewport,
        _: wp_viewport::Event,
        _: &Connection,
        _: &QueueHandle<Overlay>,
    ) {
    }
}

impl LayerShellHandler for Overlay {
    /// The screen is gone, for example, so the dial moves to another one.
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        // If that does not work either, the next message or a new screen opens it.
        if !self.surface.as_ref().is_some_and(|surface| surface.layer == *layer) {
            return;
        }
        self.close();
        if std::mem::take(&mut self.may_reopen) {
            self.reopen();
        }
    }

    /// Tells the size at the start and whenever the screen or its panels change.
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _: u32,
    ) {
        let Some(surface) = &mut self.surface else { return };
        if surface.layer != *layer {
            return;
        }
        let (width, height) = configure.new_size;
        // The desktop leaves it to us if it says 0, which it has no reason to do here.
        let area = (width.max(self.look.size) as i32, height.max(self.look.size) as i32);
        let is_new = surface.area.replace(area).is_none();
        surface.viewport.set_destination(area.0, area.1);
        if is_new {
            let format = wl_shm::Format::Argb8888;
            let sheet = surface.layer.wl_surface();
            let covered = self.pool.create_buffer(1, 1, BYTES_PER_PIXEL as i32, format).map(
                |(buffer, canvas)| {
                    canvas.fill(0);
                    buffer.attach_to(sheet)
                },
            );
            if covered.is_err() {
                self.error = Some(anyhow!("cannot draw the sheet of the dial"));
                return;
            }
        }
        self.arrange();
        if is_new {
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
            && (surface.dial == *target || surface.layer.wl_surface() == target)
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
        if self.is_visible() && self.surface.is_none() {
            self.reopen();
        }
    }

    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}

    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl SeatHandler for Overlay {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}

    fn new_capability(
        &mut self,
        _: &Connection,
        queue: &QueueHandle<Self>,
        seat: WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer && self.pointer.is_none() {
            let pointer = self.seats.get_pointer(queue, &seat).ok();
            self.pointer = pointer.map(|pointer| (seat, pointer));
        }
    }

    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        seat: WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer {
            self.forget_pointer(&seat);
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, seat: WlSeat) {
        self.forget_pointer(&seat);
    }
}

impl PointerHandler for Overlay {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        queue: &QueueHandle<Self>,
        pointer: &WlPointer,
        events: &[PointerEvent],
    ) {
        for event in events {
            match event.kind {
                PointerEventKind::Enter { serial } => {
                    if let Some(cursor) = &self.cursor {
                        let device = cursor.get_shape_device(pointer, queue);
                        device.set_shape(serial, Shape::Pointer);
                        device.destroy();
                    }
                }
                PointerEventKind::Press { button: BTN_LEFT, .. } => self.grab(event.position),
                PointerEventKind::Motion { .. } => self.follow(event.position),
                PointerEventKind::Release { button: BTN_LEFT, .. } => {
                    self.follow(event.position);
                    if self.end_drag() {
                        self.open_settings();
                    }
                }
                _ => {}
            }
        }
    }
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

    registry_handlers![OutputState, SeatState];
}

delegate_registry!(Overlay);
delegate_dispatch2!(Overlay);

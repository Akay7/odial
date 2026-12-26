//! The two windows of the dial. The disc takes the mouse: a circle that nobody can see, the same
//! in every style. The picture is above it and only drawn, so clicks on its shadow or between its
//! lines reach what is below.
//!
//! They exist all the time and are hidden while there is nothing to show. Windows only tells
//! windows about new screens and colours, and only those without an owner, such as the disc.

use std::cell::RefCell;
use std::{io, mem, ptr, slice};

use resvg::tiny_skia::Pixmap;
use windows::Win32::Foundation::{
    COLORREF, ERROR_CLASS_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT,
    SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, HBITMAP, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemServices::MK_LBUTTON;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetMessagePos, HWND_TOPMOST, IDC_HAND,
    LoadCursorW, MA_NOACTIVATE, PostMessageW, RegisterClassW, SW_HIDE, SWP_ASYNCWINDOWPOS,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetWindowPos, ShowWindow,
    ULW_ALPHA, UpdateLayeredWindow, WINDOW_EX_STYLE, WM_APP, WM_CAPTURECHANGED, WM_CLOSE,
    WM_DISPLAYCHANGE, WM_DPICHANGED, WM_DWMCOLORIZATIONCOLORCHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Owned, PCWSTR, w};

use crate::picture::{copy, mouse_area};

const CLASS: PCWSTR = w!("odial-display");
/// Something has arrived from odial.
const ARRIVED: u32 = WM_APP;
/// Lets the loop look at the events.
const NEWS: u32 = WM_APP + 1;

/// What has happened to the disc. The mouse is in pixels of all screens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Arrived,
    Pressed((i32, i32)),
    Moved((i32, i32)),
    Released((i32, i32)),
    /// The mouse belongs to another window now, or no button is down any more.
    Lost,
    /// Perhaps the screens or the colours are others now.
    Changed,
}

thread_local! {
    static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
}

/// What has happened since the last time.
///
/// Windows can call `answer` in the middle of other functions here, so that only notes what it
/// gets.
pub fn events() -> Vec<Event> {
    EVENTS.with_borrow_mut(mem::take)
}

fn note(window: HWND, event: Event) {
    let is_first = EVENTS.with_borrow_mut(|events| {
        // Windows tells each change several times.
        if events.last() != Some(&event) {
            events.push(event);
        }
        events.len() == 1
    });
    if is_first {
        // Some messages never reach the loop. They are answered while it waits for others.
        // SAFETY: it only takes numbers. It fails while the queue is full, which wakes, too.
        let _ = unsafe { PostMessageW(Some(window), NEWS, WPARAM(0), LPARAM(0)) };
    }
}

/// Windows calls this for every message to the windows, on the thread that they belong to.
extern "system" fn answer(window: HWND, id: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let event = match id {
        ARRIVED => Event::Arrived,
        WM_LBUTTONDOWN => Event::Pressed(mouse()),
        WM_MOUSEMOVE if wparam.0 & MK_LBUTTON.0 as usize != 0 => Event::Moved(mouse()),
        // Perhaps it was released while another window had the mouse.
        WM_MOUSEMOVE => Event::Lost,
        WM_LBUTTONUP => Event::Released(mouse()),
        WM_CAPTURECHANGED => Event::Lost,
        // All settings, because it is cheap to look, and there are few changes.
        WM_DISPLAYCHANGE
        | WM_DPICHANGED
        | WM_SETTINGCHANGE
        | WM_DWMCOLORIZATIONCOLORCHANGED
        | WM_SYSCOLORCHANGE => Event::Changed,
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // Any program may send it, and Windows would destroy the window.
        WM_CLOSE => return LRESULT(0),
        // SAFETY: these are the arguments that Windows has passed.
        _ => return unsafe { DefWindowProcW(window, id, wparam, lparam) },
    };
    note(window, event);
    LRESULT(0)
}

/// Where the mouse was when the message was sent. The numbers in the message itself count from the
/// disc, which moves.
fn mouse() -> (i32, i32) {
    // SAFETY: always allowed.
    let place = unsafe { GetMessagePos() };
    // Both halves have a sign: there may be a screen to the left.
    (i32::from(place as i16), i32::from((place >> 16) as i16))
}

pub struct Layers {
    /// Before the disc, so that it is destroyed first.
    picture: Window,
    disc: Window,
    /// The width of the disc while they are on the screen.
    shown: Option<u32>,
}

impl Layers {
    /// They belong to this thread, which has to pass on their messages.
    pub fn new() -> io::Result<Self> {
        let disc = Window::new(WINDOW_EX_STYLE(0), None)?;
        // Windows always keeps it above its owner.
        let picture = Window::new(WS_EX_TRANSPARENT, Some(disc.0))?;
        Ok(Self { picture, disc, shown: None })
    }

    /// Lets the loop have an `Arrived`, from any thread.
    pub fn waker(&self) -> impl Fn() + Send + Sync + 'static {
        let window = self.disc.0.0 as isize;
        // SAFETY: it only takes numbers, and fails if the window is gone.
        move || {
            drop(unsafe { PostMessageW(Some(HWND(window as _)), ARRIVED, WPARAM(0), LPARAM(0)) })
        }
    }

    /// Puts the picture on the screen, above all other windows if it was not there. The corner is
    /// in pixels of all screens. `settings` finds the settings window if the user works with it.
    ///
    /// After an error, they are not on the screen: a disc without a picture would take clicks.
    pub fn show(
        &mut self,
        picture: &Pixmap,
        corner: (i32, i32),
        settings: impl FnOnce() -> Option<HWND>,
    ) -> io::Result<()> {
        let result = self.put(picture, corner, settings);
        if result.is_err() {
            self.hide();
        }
        result
    }

    fn put(
        &mut self,
        picture: &Pixmap,
        corner: (i32, i32),
        settings: impl FnOnce() -> Option<HWND>,
    ) -> io::Result<()> {
        let side = picture.width();
        // With everything in one call each, nothing can be seen at an old place.
        if self.shown == Some(side) {
            // It has looked the same since the dial appeared. Drawing it again takes a third of the
            // time for the picture.
            self.disc.move_to(corner)?;
        } else {
            self.disc.draw(&mouse_area(side), corner)?;
        }
        self.picture.draw(picture, corner)?;
        if self.shown.is_none() {
            let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
            for window in [&self.disc, &self.picture] {
                // SAFETY: the window belongs to this thread.
                unsafe { SetWindowPos(window.0, Some(HWND_TOPMOST), 0, 0, 0, 0, how) }?;
            }
            if let Some(settings) = settings() {
                // They are above all others, too, and otherwise the dial would now cover them.
                // Their program may be busy, so nobody waits for it.
                let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
                // SAFETY: always allowed. It fails if the window is gone.
                let _ = unsafe { SetWindowPos(settings, Some(HWND_TOPMOST), 0, 0, 0, 0, how) };
            }
        }
        self.shown = Some(side);
        Ok(())
    }

    pub fn move_to(&self, corner: (i32, i32)) -> io::Result<()> {
        self.disc.move_to(corner)?;
        self.picture.move_to(corner)
    }

    pub fn hide(&mut self) {
        for window in [&self.picture, &self.disc] {
            // SAFETY: as above. The answer is whether it was visible.
            let _ = unsafe { ShowWindow(window.0, SW_HIDE) };
        }
        self.shown = None;
    }

    /// Gets the mouse also outside of the disc, until `release` or `Event::Lost`.
    pub fn capture(&self) {
        // SAFETY: the window belongs to this thread. The answer is who had the mouse.
        unsafe { SetCapture(self.disc.0) };
    }

    pub fn release(&self) {
        // SAFETY: always allowed. If it fails, the mouse belongs to somebody else already.
        let _ = unsafe { ReleaseCapture() };
    }
}

struct Window(HWND);

impl Window {
    fn new(style: WINDOW_EX_STYLE, owner: Option<HWND>) -> io::Result<Self> {
        // Not in the taskbar or in Alt + Tab, and a click does not make it active.
        let common = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        // SAFETY: the text lives for ever, and `answer` has the signature that Windows expects.
        let window = unsafe {
            let program = HINSTANCE::from(GetModuleHandleW(None)?);
            let class = WNDCLASSW {
                lpfnWndProc: Some(answer),
                hInstance: program,
                // Without it, the pointer would keep the shape that it had.
                hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            // One is enough for both.
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(io::Error::last_os_error());
            }
            let style = style | common;
            let program = Some(program);
            CreateWindowExW(style, CLASS, None, WS_POPUP, 0, 0, 0, 0, owner, None, program, None)
        };
        Ok(Self(window?))
    }

    fn move_to(&self, (x, y): (i32, i32)) -> io::Result<()> {
        let how = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        // SAFETY: the window belongs to this thread.
        Ok(unsafe { SetWindowPos(self.0, None, x, y, 0, 0, how) }?)
    }

    /// Replaces what is in the window, and moves it.
    fn draw(&self, picture: &Pixmap, (x, y): (i32, i32)) -> io::Result<()> {
        let (width, height) = (picture.width() as i32, picture.height() as i32);
        let bitmap = bitmap(picture)?;
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        // SAFETY: all of it lives until the end. The bitmap is out of `memory` before both are
        // deleted.
        unsafe {
            let memory = CreateCompatibleDC(None);
            let before = SelectObject(memory, (*bitmap).into());
            let result = UpdateLayeredWindow(
                self.0,
                None,
                Some(&POINT { x, y }),
                Some(&SIZE { cx: width, cy: height }),
                Some(memory),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            SelectObject(memory, before);
            let _ = DeleteDC(memory);
            Ok(result?)
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: it belongs to this thread, and nobody else destroys it.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

fn bitmap(picture: &Pixmap) -> io::Result<Owned<HBITMAP>> {
    let header = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: picture.width() as i32,
        // From the top to the bottom, which is unusual for Windows.
        biHeight: -(picture.height() as i32),
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let info = BITMAPINFO { bmiHeader: header, ..Default::default() };
    let mut pixels = ptr::null_mut();
    // SAFETY: Windows makes the room for the pixels, as many as the header says, and it exists as
    // long as the bitmap. Nobody else uses it.
    unsafe {
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut pixels, None, 0)?;
        let bitmap = Owned::new(bitmap);
        copy(picture, slice::from_raw_parts_mut(pixels.cast(), picture.data().len()));
        Ok(bitmap)
    }
}

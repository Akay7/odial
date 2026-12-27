# Design

## Context

See proposal.md for the reasons, the specs for the behaviour, and `prepare-for-windows` for the platform boundary.

`message`, `place`, `drag`, `look` and `picture` in the display are already independent of the system, apart from the scale and opening icons. `overlay`, `fonts::find` and `scheme::chosen` are Linux.

From the earlier stages this one needs:

- 1: the folders `linux` and `windows` in each crate, and `files::display_place` below `%LOCALAPPDATA%\odial`.
- 2: `config/default-windows.toml`. It cannot name the style `windows` or the icons yet, so this stage adds them.
- 4: views, reload and stop on the thread of the window (decision 1).

### Seen on the PX13 with Windows 11 (2026-12-26)

| What | Result |
|---|---|
| Two screens, 100 % and 150 %, one with negative coordinates | `GetDpiForMonitor` says 96 and 144 |
| Pixels of a layered window with opacity 1/255 | Take clicks. Those with 0 do not |
| Window with `WS_EX_TRANSPARENT` above such a window | Takes no clicks, the one below gets them. The active window stays active |
| `UISettings` in a program without a package | Gives mode, accent colour and its six shades |
| `SegUIVar.ttf` | Axes `wght` and `opsz`. `usvg` 0.51 sets `opsz` to the text size by itself |
| `GetFileInformationByHandle` for a named pipe | Succeeds and says "normal file". So `is_file()` of Rust would, too |
| Letters that only `seguisym.ttf` might have | Of 6738 letters in it, DirectWrite names a font that draws them for all but 5 control characters |
| A program with windows on a desktop of its own (`CreateDesktopW`) | `WindowFromPoint` works there as on the visible one, also while the computer is locked |
| The dial on the built-in screen at 250 % | 590 pixels wide, sharp. The active window stayed active |

### Measured there (release build)

| What | Result |
|---|---|
| Memory of `odial-display` alone, before the first picture and while the dial is shown at 250 % | 2 MB of its own. With the fonts and libraries that are only read, 15 and 20 MB |
| Usual time for a picture at 200 %: menu, selected part, value, pressed centre | 9, 9, 6 and 3 ms, while other programs were compiled |
| The same at 250 %, as the built-in screen has it | 13, 13, 9 and 5 ms |
| The same at 250 % while all processors are busy: usual and longest time | 11 and 87 ms. With a priority above normal, 8 and 13 ms |
| `odial-display.exe` | 6 MB |

### Not known yet

What has to be tried by hand is in docs/windows-trials.md.

- Whether a mouse or finger that moves fast loses the dial (decision 4).
- Whether new colours can be read as soon as Windows tells about them (decision 5), and how the light mode and a contrast theme look on a real screen. The colours of these modes were only calculated, because nobody may change the settings of the laptop without its owner.
- Whether the dial moves on when its screen is unplugged, its scale changes or the taskbar moves, and whether it is on a second virtual desktop.
- Whether `display/tests/window.rs` can make a desktop on GitHub (decision 9).

## Goals / Non-Goals

**Goals:** the same painter and the same rules for places and dragging as on Linux; as few lines as possible that only a person at the laptop can check.

**Non-Goals:** opening the settings, and their window above the dial (stage 6). The translucent backdrops of Windows (Mica, Acrylic): the dial gets the plain colours that Windows uses without transparency. Moving the dial from screen to screen with the mouse. Fractional scales on Linux.

## Decisions

### 1. Two windows: a picture and a disc

- The **disc** takes the mouse. It is a layered window with a circle of black at opacity 1/255 in the size of the dial, and nothing else. Nobody can see it.
- The **picture** is what `Painter` draws, with its shadow. It has `WS_EX_TRANSPARENT` in addition, so it takes no clicks. The disc owns it, so Windows keeps it directly above the disc.

So the clickable area is the same circle in every style, also in `minimal`, which is mostly empty. The other plan was to raise empty pixels of the picture to 1/255 and to put the shadow on a second window. That would need two pictures from the painter and special rules per style. `WM_NCHITTEST` with `HTTRANSPARENT` only passes clicks to windows of the same thread.

Both windows are `WS_POPUP` with `WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`. That keeps them out of the taskbar and Alt + Tab, and a click does not activate them. `WM_MOUSEACTIVATE` answers `MA_NOACTIVATE`. The cursor of the class is `IDC_HAND`.

They are made once and then shown and hidden, because a hidden disc still gets the messages about screens and colours, which Windows only sends to top-level windows without an owner. A message-only window would not get them.

To show the dial: `UpdateLayeredWindow` for both, with position, size and picture in one call, so that nothing flashes at the old place; then `SetWindowPos` with `HWND_TOPMOST` and `SWP_NOACTIVATE | SWP_SHOWWINDOW`, which also puts it above other topmost windows. The disc is only drawn when the dial appears or has another size, and is only moved otherwise: drawing it takes a third of the time for a picture. The pixels are a 32-bit DIB section (top-down, premultiplied, blue first). `copy` in the Linux overlay already makes that order and becomes shared.

One thread has the windows and a `GetMessageW` loop. Views, reload and stop from stage 4 arrive as a message posted to the disc. The window procedure only notes what happened, and the loop acts after `DispatchMessageW`: `SetWindowPos` and others call the procedure again while they run, which must not find the state in use. Messages about screens and colours are sent and not posted, so they never end a `GetMessageW`. The procedure therefore posts a message of its own when it has noted something.

Other programs can send `WM_CLOSE` and `WM_QUIT`. Both are ignored: ending the display is the task of `odial --stop`.

If a picture cannot be drawn, that is logged, both windows are hidden, and the next message tries again. A disc without a picture would take clicks although nobody sees it. Only if the windows cannot be made, the program ends.

The thread has a priority above normal. The display is never the active program, so while others use all processors, single pictures took up to 87 ms. It waits most of the time, so it takes nothing from others.

### 2. Points and pixels

The program calls `SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2)` before anything else with windows. Otherwise Windows stretches the picture. The manifest could say the same, but the tests and examples do not have it.

`Painter::paint` takes the scale as `f64`. The side is `(look.size * scale).round()`, and everything else is already calculated from side / 236 as `f64`. Whole numbers give the same value as before, bit by bit, which `classic.rs` shows. The Linux overlay keeps its whole number, because Wayland's buffer scale is one, and only converts it for `paint`. The places that change are `paint` with its two uses of `look.size * scale`, two calls in the Linux overlay, and the calls in the tests.

`windows/screen.rs` is pure: a `Screen` has its free area in pixels (`rcWork`) and its scale (dpi / 96), and calculates

- the area in points, rounded down, for `room`;
- the corner in pixels for a `Place`. Rounding place and side separately can go one pixel too far, so it is limited to the area;
- the mouse in points from the corner of the area, for `Drag`.

So `Place`, `Drag` and the file `display-place` stay in points, as on Linux.

### 3. Which screen

Chosen each time the dial appears: `MonitorFromWindow` of `GetForegroundWindow`, with `MONITOR_DEFAULTTOPRIMARY`. The desktop itself (`GetShellWindow`, or the class `WorkerW`) covers all screens, so it counts as no window. The display asks Windows itself, so it does not need stage 3.

While the dial is shown, it stays on its screen. On `WM_DISPLAYCHANGE`, `WM_DPICHANGED` and every `WM_SETTINGCHANGE` it reads that screen again, and places and draws the dial anew if something changed. If `GetMonitorInfoW` fails, the screen is gone, and another one is chosen. If there is none at that moment, the dial is hidden and appears again with the next of these messages. The rectangle that `WM_DPICHANGED` suggests is ignored.

### 4. Dragging

`WM_LBUTTONDOWN` starts a `Drag` and calls `SetCapture`; `WM_MOUSEMOVE` moves both windows; `WM_LBUTTONUP` ends it, and so does `WM_CAPTURECHANGED`. A `WM_MOUSEMOVE` without a pressed button ends it, too: if the button goes up before the disc has the mouse, `WM_LBUTTONUP` goes to another window, and the dial would follow the mouse until the next click. If it was a click, nothing happens yet. Hiding the dial ends a drag, too.

The mouse comes from `GetMessagePos`, in pixels of the screen. The coordinates in the message count from the disc, which moves. Both halves are signed: a screen on the left has negative ones.

Not certain: Microsoft's page on `SetCapture` says that a window in the background keeps the mouse while the button is down, and also that only the active window can. The owner has dragged the dial once, and it stayed where it was dropped. Whether a fast mouse can leave it behind is not known, see task 5.8. If so, a timer reads `GetCursorPos` and `GetAsyncKeyState` during the drag instead.

### 5. Colours of Windows

`scheme::chosen` keeps its name. On Windows it reads, in `src/windows/scheme.rs`, with `UISettings`: dark mode if the colour `Foreground` is light, which is how Microsoft describes it, and the shades of the accent. A pure function makes a `Scheme` of them. If something cannot be read, it is light mode with the standard blue, so there is always a scheme.

| `Scheme` | Dark | Light |
|---|---|---|
| `window` (ring) | `#202020` | `#F3F3F3` |
| `view` (centre) | `#2B2B2B` | `#FBFBFB` |
| `button` | `#2D2D2D` | `#FBFBFB` |
| `text`, `button_text` | `#FFFFFF` | `#1A1A1A` |
| `quiet_text` | `#CCCCCC` | `#5C5C5C` |
| `selection`, `focus` | `AccentLight2` | `AccentDark1` |
| `selected_text` | black or white | black or white |
| `negative` | `#FF99A4` | `#C42B1C` |
| `line` (new) | 0.12 | 0.12 |

These are the values of WinUI, with its half-transparent ones mixed with the background. Windows itself does not use the plain accent colour for its controls but these two shades.

`selected_text` is whichever of black and white has the higher contrast. That is at least 4.58 to 1 on every colour. For the standard blue it gives the same as Windows. Windows always takes white in light mode, which is hard to read on yellow.

`line` is new in `Scheme`: how strong the lines between surfaces are. KDE keeps 0.25, so its pictures stay the same. Windows uses 0.06 to 0.08 for such lines, which is too weak between the parts of the ring: in the light mode, one hardly sees it. 0.12 is clearly visible in both modes and still thinner than KDE's. This was judged by pictures of 0.06, 0.12, 0.18 and 0.25. The owner has seen the look with 0.12 and decided to keep it.

With a contrast theme (`SPI_GETHIGHCONTRAST`), the scheme comes from `GetSysColor` instead: `COLOR_WINDOW`, `COLOR_WINDOWTEXT`, `COLOR_BTNFACE`, `COLOR_BTNTEXT`, `COLOR_GRAYTEXT`, `COLOR_HIGHLIGHT` and `COLOR_HIGHLIGHTTEXT`, with `line` 1.

The scheme is read each time the dial appears and on a reload. While the dial is shown, also after every `WM_SETTINGCHANGE`, `WM_DWMCOLORIZATIONCOLORCHANGED` and `WM_SYSCOLORCHANGE`. `WM_SETTINGCHANGE` says with a pointer what has changed. Any program can send it, so the pointer is not read; looking once too often costs nothing. It is not certain that the new colours can be read already when these arrive; reading at every appearance makes that harmless.

### 6. One look, two names

`Look::kde` becomes `Look::desktop`, for `Style::Kde` and `Style::Windows` alike. `Style` gets:

- `ALL` with all six names, for reading files.
- `DESKTOP`: `Windows` on Windows, else `Kde`.
- `LOOKS`: the five to choose from, with `DESKTOP`. The settings window lists these instead of `ALL`. Otherwise it would show both names on Linux from this stage on.
- `look()`, which turns both names into `DESKTOP`, so that the window marks the right one for a file from the other system.

`Display::default` has `windows` on Windows. The texts of the settings window for Windows belong to stage 6.

### 7. Fonts

`OneByOne`, `Known` and `Face::draws` are shared. Only `find` differs. On Windows the usual font is `SegUIVar.ttf` in the folder of fonts (`FOLDERID_Fonts`), or else `segoeui.ttf`. Nothing is copied or shipped.

For a letter that it lacks, `IDWriteFontFallback::MapCharacters` names a font, with the user's language, so that Chinese and Japanese get their own shapes. It needs a small `IDWriteTextAnalysisSource` of our own (`#[implement]`, which needs the crate `windows-core` directly). The path comes from `GetFontFace`, `GetFiles` and `IDWriteLocalFontFileLoader`, the place in the file from `GetIndex`. If that does not draw the letter, or if DirectWrite fails, the letter is the empty box of the usual font, and the rest of the text stays. The first plan was to try `seguisym.ttf` then, but it has nothing that DirectWrite does not find. `all_fonts`, with "Segoe UI" added to its names, takes over only if neither of the usual fonts can be read.

### 8. Icons

Fluent UI System Icons, "regular" in 24 points, which is the size of icons on the ring. They are kept in `display/icons` under the names of the Breeze icons that they stand for, with `LICENSE` (MIT, Microsoft) and `SOURCES.md` with this table and the commit they are from.

| Name in odial | Used for | `ic_fluent_…_24_regular.svg` |
|---|---|---|
| `rotation-allowed-symbolic` | Scroll | `arrow_bidirectional_up_down` |
| `audio-volume-medium-symbolic` | Volume | `speaker_2` |
| `brightness-high` | Brightness | `brightness_high` |
| `view-list-icons` | A new group | `apps_list` |
| `zoom-in` | Zoom | `zoom_in` |
| `edit-undo` | Undo and redo | `arrow_undo` |
| `tab-duplicate` | Switch tab, switch sheet | `tab_desktop_multiple` |
| `draw-brush` | Brush size | `paint_brush` |
| `format-font-size-more` | Font size | `font_increase` |
| `go-next` | Measures | `arrow_right` |
| `go-next-view-page` | Page up and down | `document_arrow_right` |
| `go-up` | Pitch | `arrow_up` |
| `keyframe-next` | Keyframes | `diamond` |
| `mail-read` | Messages | `mail_read` |
| `media-seek-forward` | Seek, frame by frame, move cursor | `fast_forward` |
| `media-skip-forward` | Cuts, frame by frame in mpv | `next` |
| `music-note-16th` | Notes | `music_note_2` |
| `object-order-raise` | Layers, stacking order | `position_forward` |
| `player-volume` | Player volume | `speaker_box` |
| `speedometer` | Speed | `top_speed` |
| `tools-report-bug` | Problems | `bug` |
| `transform-rotate` | Rotate | `arrow_rotate_clockwise` |
| `transform-scale` | Scale | `resize` |
| `view-media-track` | Tracks | `timeline` |
| `view-presentation` | Change slide | `slide_text` |

These are all 25 names in `config/default.toml`, `presets` and `layouts`. All files exist. They have one colour, and `silhouette` only uses the opacity of an icon, so they are recoloured like Breeze.

**Built into the program.** `odial-display` for Windows contains them with `include_str!`, 27 kB. The first plan was a folder beside the programs. Built in, there is nothing to install or to protect, `cargo run` and tests have them, and a name cannot lead out of a folder.

In a configuration the icon is a file name such as `zoom-in.svg`. `Painter::icon` asks the platform for the content. On Windows, a text with only one normal path component is a name and is only looked up in the set. Anything else is a path, and has to be on a drive of this computer. Paths to other computers and network drives (`GetDriveTypeW`) are not opened: Windows tries for 21 seconds to reach a computer that does not answer, and the dial would stay on the screen meanwhile, take clicks, and not even react to "off". The opened file must also be of the type `FILE_TYPE_DISK` (`GetFileType`) before it is read, because the check on Linux, `is_file()`, lets a pipe through, and reading that may never end. The limit of 64 KiB stays.

`presets::shortcuts` and `presets::group` write the short name on Windows and the path of Breeze on Linux.

The licence stays beside the icons and not in `LICENSES`. All files there go into the Linux package, which does not contain the icons, and `packaging/test-package.sh` compares that list. The installer of stage 7 has to add it.

### 9. Tests

On both systems: scale, colours, styles and names of the icons. On Windows also places in pixels, fonts and icons, and `display/tests/window.rs` with the real windows. It asks Windows with `WindowFromPoint`, `GetForegroundWindow` and `GetWindowLongPtrW`, so it needs no mouse.

These windows are on a desktop of their own, which nobody sees (`CreateDesktopW` and `SetThreadDesktop`). On the visible one, the tests failed as soon as the computer was locked, and they would disturb whoever uses it. The mouse of the user is never moved, and nothing is pressed. Some tests post messages to their own disc, which is enough to see who has the mouse. Others give the events to `Overlay` directly, with places of a mouse that does not exist. `Surroundings` is what `Overlay` asks Windows about: the colours, the active screen, and the size of a screen. The tests change these and send the messages that Windows would send.

Only the last test shows the dial on the visible desktop for a moment, and says that it was skipped if nobody is there. Whether GitHub's Windows computers can make a desktop is not known. If not, the test says that it was skipped and runs on the laptop.

`display/examples/views.rs` shows a menu, a selected part, a value and a pressed centre one after the other. It is for trying the mouse, without a touchpad. `display/examples/pictures.rs` writes the look into files, also in the modes that Windows does not have at the moment.

## Risks / Trade-offs

- [Something is above the dial: the Start menu, a program that has the whole screen for itself (exclusive mode), or another topmost window that appears later] → Windows does not allow more for an ordinary program. The dial goes on top each time it appears.
- [The dial is missing on another virtual desktop] → Windows without an entry in the taskbar should be on all of them. Task 5.10 checks that.
- [While the pointer is on the dial, scrolling reaches the dial and not the window below] → As on Linux today. Changing it is a change of its own for both systems.
- [An icon is on this computer and still slow: a link to another computer, or a file that is only in the cloud] → The dial waits for it, as on Linux with a network folder. It only affects who has chosen such an icon.
- [`UISettings` and DirectWrite need much memory] → They do not, see "Measured there".
- [An icon of Fluent does not say what the Breeze icon says] → The owner sees all of them in a picture.

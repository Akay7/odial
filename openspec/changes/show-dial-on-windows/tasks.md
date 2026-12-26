# Tasks

Implement after `connect-windows-programs`. "On the laptop" means the PX13 with Windows, "on Linux" a computer or GitHub with Linux.

## 1. Scale

- [x] 1.1 Write failing tests in `display/tests/picture.rs`: 354 pixels at a scale of 1.5, 198 for the compact size at 1.25, and the selected part at the same angles. Then let `Painter::paint` take `f64`; they pass, and `classic.rs` passes on Linux with unchanged pictures. (They pass on Windows and, on GitHub for 17cb9ff, on Linux.)

## 2. Style and colours

- [x] 2.1 Write failing tests in `tests/config.rs` for `style = "windows"` on both systems and the default of each. Then add `Style::Windows`, `DESKTOP`, `LOOKS` and `look()`, and set the style in `config/default-windows.toml`; they pass, and both default files name both styles in their comment
- [x] 2.2 Write a failing test that the settings window on Linux offers five styles, without "Windows colours", and marks "KDE colours" for `style = "windows"`. Then use `LOOKS` and `look()` there; it passes. (On Windows, the window offers five looks and marks "Windows colours" for `style = "kde"`. The test passes there and, on GitHub for 17cb9ff, on Linux.)
- [x] 2.3 Write failing tests for the scheme on Windows: dark, light, a contrast theme, nothing readable, and at least 4.5 to 1 on a grid of accent colours. Then add the pure function and `line` in `Scheme`; they pass on both systems. (They pass on Windows and, on GitHub for 17cb9ff, on Linux.)
- [x] 2.4 Write failing tests that `kde` and `windows` give the same look, that lines are as strong as the scheme says, and that KDE's look is unchanged. Then make `Look::desktop` of `Look::kde`; they and the rest of `styles.rs` pass
- [ ] 2.5 Read mode, accent colour and contrast theme from Windows in `scheme::chosen`; on the laptop, a small test prints the colours that the settings of Windows show, in both modes and with a contrast theme. Afterwards the settings are as before. (Done, and the test prints the dark mode with its accent colour that the laptop has now. Open, with the owner: the light mode and a contrast theme.)

## 3. Fonts

- [x] 3.1 Let `display/tests/fonts.rs` run on Windows, where it asks DirectWrite instead of `fc-list`, and see it fail. Then add `find` for Windows; every script that Windows has a font for is visible
- [x] 3.2 Write a failing test that a letter without any font leaves the rest of the title visible on Windows; then make it pass. The font for symbols is not needed for it, see design decision 7

## 4. Icons

- [x] 4.1 Write failing tests: every icon in `config/default-windows.toml`, `presets` and `layouts` for Windows has a file in `display/icons`, and every file there can be drawn and is not empty. Then add the 25 icons with `LICENSE` and `SOURCES.md`, and the short names; they pass
- [x] 4.2 Write failing tests for Windows: a known name, an unknown one beside a file with that name in the current folder, a path, a path from Linux, and a named pipe that must not be read (with a time limit). Then add the icons to the display; they pass
- [x] 4.3 Add the icons and their licence to "Credits and license" in the README; the link opens the licence

## 5. Window

- [x] 5.1 Write failing tests for `Screen`: free area in points, places at 100, 125 and 150 % that never leave the area, negative coordinates, a screen smaller than the dial, and a drag from corner to corner. Then add it; they pass
- [ ] 5.2 Write the failing test `display/tests/window.rs`: the active window stays active, the circle takes clicks in every style and size, the shadow and the corners do not, both windows are kept out of Alt + Tab by their styles, and "off" hides them. Then add the two windows with the scale of their screen; it passes on the laptop, and design.md says whether it runs on GitHub. (Done; it passes on the laptop, on a desktop that nobody sees, and also tests the mouse and the messages about changes. Open: GitHub, see "Not known yet" in design.md.)
- [x] 5.3 Connect views, reload and stop from `connect-windows-programs`, with a failing test that a reload changes the style of a dial that is shown and that `show = false` hides it; it passes
- [ ] 5.4 Write `display/examples/views.rs` and add dragging. On the laptop: a fast drag does not lose the dial, it stops at the edges, it is at the same place after a restart of the display, and a click does nothing. Write into design.md what `SetCapture` does. (The example and dragging are there, and the example was run on the laptop. A saved place is used after a restart, which `window.rs` tests. Open, with a mouse or finger: everything else.)
- [ ] 5.5 Write failing tests for choosing the screen: a window on the second one, only the desktop, no window. Then add it with the messages about screens; on the laptop, the dial is sharp on both screens, and moves when its screen is unplugged, the scale changes or the taskbar moves. (Done apart from trying it: the tests pass, and the dial is sharp on the built-in screen at 250 %. Open, with the owner: another screen, unplugging it, another scale and a moved taskbar.)
- [ ] 5.6 Apply new colours to a running display. On the laptop: another accent colour and the other mode show while the dial is on the screen and at the next appearance, and the dial is there on a second virtual desktop. (Done in the program. Open, with the owner: trying all of it, because it changes the settings of Windows or the desktop.)

## 6. Look

- [x] 6.1 Show the owner pictures of the new look in light and dark mode, at 100 and 150 %, in both sizes: menu, selected part, value, pressed centre, all icons, and a very light accent colour. Change what they do not like, and write the final strength of the lines into design.md. (The pictures are made with `display/examples/pictures.rs`. The owner has decided that the look is good as it is, so the lines keep 0.12.)

## 7. Checks and review

- [x] 7.1 On the laptop, measure the memory of the display and the time for a picture at 200 %, and tell the owner; a picture takes less than 16 ms
- [ ] 7.2 Set the stage to done in docs/features.md; the table names what the user gets. (The table says what the user gets. It stays "in progress" until the open tasks are done.)
- [ ] 7.3 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on Linux. (On GitHub, all of it passed on Linux for 17cb9ff, also `tests/vm/run.sh`. Since then, the review only changed files for Windows here. On Windows, all three pass. Open: the test that shows the dial on the visible screen, `it_can_be_seen_on_the_screen_that_is_used`, was left out of the last run, because the laptop was in use.)
- [x] 7.4 Independent review by a subagent done and findings resolved. (Icons on other computers, tests for the mouse and for changes, a drag without a button, the priority of the thread, drawing the disc less often, hiding after an error, and a moment without a screen. The owner is asked whether scrolling should reach the window below the dial.)

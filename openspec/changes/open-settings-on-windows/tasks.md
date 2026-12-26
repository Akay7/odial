# Tasks

Implement after `show-dial-on-windows`. "On the laptop" means the PX13 with Windows, "on Linux" a computer or GitHub with Linux.

## 1. Window and look

- [x] 1.1 Let `odial-settings` open its window on Windows, with the file, the menu of the last app and the preview from `link::send`, and an empty list of programs. All tests in `settings/tests` that are not about Linux run on Windows and pass (That a draft arrives in the preview of odial is tested in `settings/tests/windows_link.rs`. Seeing it is 1.7)
- [x] 1.2 Write failing tests in `settings/tests/colours.rs`, on both systems, for `Colours::windows`: the colours of the table in design.md for each state in light and dark mode, 4.5 to 1 on the main button for a grid of accent colours, and a contrast theme with visible lines and its own colours for the chosen entry. Then add it; they pass, and those for Breeze pass unchanged
- [x] 1.3 Write a failing test that a button is 32 high and a switch 40 by 20 with the sizes for Windows, and as today with those for Breeze. Then replace the numbers in `window.rs` by `Colours::sizes`; it passes, and a picture of each page on Linux is the same before and after (`settings/examples/pages.rs` drew 14 pages in both schemes before and after, on Windows but with the words of Linux: all 28 files are the same)
- [x] 1.4 Set font, text size, drag and drop, and the icon. A failing test reads both sizes of the icon of `C:\Windows\explorer.exe` and none from a program without one, then passes. On the laptop, headings are semibold in Segoe UI and the title bar is dark in dark mode (seen in dark mode at 250 %; the program has no icon before `install-on-windows`)
- [x] 1.5 Write failing tests that a new `Scheme` keeps everything that was entered, and that an unchanged one is not sent. Then listen to `ColorValuesChanged`; they pass
- [ ] 1.6 On the laptop in dark mode, look whether the window flashes white when it opens. If so, keep it cloaked until its first frame, as design.md describes. Write the result there (not tried; moved to docs/windows-trials.md. At 250 % in dark mode, its surface was dark from the start, but nobody has looked with their eyes for it)
- [ ] 1.7 On the laptop, a changed menu shows on the dial before it is saved (not tried; moved to docs/windows-trials.md)
- [ ] 1.8 On the laptop, mode, accent colour and a contrast theme change an open window within a second, and the title bar with it. Write into design.md whether the second reading is needed. Afterwards the settings of Windows are as before (not tried; moved to docs/windows-trials.md)

## 2. Words

- [x] 2.1 Write failing tests for the words of Windows: "Win + Tab", "PrtScn", the three choices and their question, "Start menu" and the example of a command; those of Linux stay as they are. Then add the two files `words.rs`; they pass on their system
- [x] 2.2 Write failing tests for the page of the dial on Windows: "Windows colours" is selected for a file without a style and for `style = "kde"`, a click on it changes nothing, and "KDE colours" is not there. Then add its text; they pass, and so do those for Linux
- [x] 2.3 Write a failing test that a close request with changes restores a minimised window on Windows; then add it (`a_question_restores_a_minimised_window`)
- [ ] 2.4 On the laptop, closing the minimised window in the taskbar shows the question (not tried; moved to docs/windows-trials.md)

## 3. Programs

- [x] 3.1 Write failing tests, on both systems, for the function that makes an `Application` of an entry: Firefox with its id, a package, the File Explorer, `blender-launcher.exe`, `gimp-3.0.exe`, `obs64.exe`, LibreOffice Writer, Squirrel, `cmd.exe` with a script, `explorer.exe` with a website, a website, a document, an uninstaller, and each kind of id that does not count. One takes the class that `describe` from `follow-windows-desktop` gives for Firefox and finds the menu with `match = ["firefox"]`. Then add the function; they pass
- [x] 3.2 Read the Start menu on its own thread. On the laptop, a test prints entries and time: each program of the Start menu is there once, no website, document or uninstaller is, and an entry of the Microsoft Store has its name. Do not put the list of programs into the repository (The list was looked at. The test only prints numbers, so it always runs: `cargo test --workspace --test windows_desktop start_menu -- --nocapture`. It took 0.6 to 1.1 seconds)
- [x] 3.3 Write failing tests that the window opens without programs after 500 ms, and that a list which comes later gives the menus their names, while the search and all changes stay. Then add `Message::Programs`; they pass
- [x] 3.4 Check every shortcut in `layouts` for Windows against the documentation or the source of its program, and write the source beside each that differs. Write failing tests with a table for Windows beside the one in `settings/tests/layouts.rs`: `chrome` has the menu of Chrome, "Undo and redo" is Ctrl + Y, and Krita, Kdenlive and Blender keep Ctrl + Shift + Z. Then change `layouts` and `presets`; they pass, and the table for Linux is unchanged (against the sources; for **Cuts** in Kdenlive only against lists by others)
- [ ] 3.5 On the laptop, add Firefox, a program from the Microsoft Store, the File Explorer and two programs with a ready-made menu. Each menu applies while its program is active, and each of its functions does what it says. Name the programs that were tried only in the review, not in the repository (not tried; moved to docs/windows-trials.md. Only the menu for Edge has been used, see `menu-for-edge`)
- [ ] 3.6 Extend "Windows" in the README: what to do when a menu does not apply; the steps work as written (not tried; moved to docs/windows-trials.md. It is written. Since `settings-by-holding-on-windows`, it says to hold the centre in that program, and the settings then add the right name)
- [ ] 3.7 Open the window right after a restart of the computer, when reading the Start menu takes longest (not tried; moved to docs/windows-trials.md. That it opens after 500 ms without the names is tested, see 3.3)

## 4. Recording keys

- [x] 4.1 Write failing tests for keys without a name on Windows: `0xE05F` is `KEY_SLEEP`, an unknown code is refused with the text as today; on Linux the numbers of Xkb go on working. Then ask the platform in `keys::name`; they pass
- [x] 4.2 Write failing tests for Windows: Win and then a lost focus, Win + Shift released without another key, Win + F13 with all keys seen, and Ctrl + C with a lost focus. The first two keep the old shortcut and show the hint, the third is recorded, the fourth ends as today. Then add the rule; they pass, and Linux is unchanged
- [x] 4.3 Add to the README how to write a shortcut that Windows keeps into the file, and that PrtScn needs it, too; a copied example works (a test reads the example from the README)
- [ ] 4.4 On the laptop, record Ctrl + Shift + Z, AltGr + E, a volume key, Win + Tab, Win + D and Win + Shift + S. The first three are right and the others show the hint (not tried; moved to docs/windows-trials.md)

## 5. One window, and the dial

- [x] 5.1 Let `display/tests/settings.rs` run on Windows with a small `.cmd` file that ends by itself after ten seconds, and write failing tests: the program is found with its `.exe`, the settings count as open from the click until that program ends, and a second click starts it with `--raise`. Then add the thread that keeps the lock, and unlock in `is_settings_open`; they pass on both systems (`started.rs` in `linux` and `windows` of the display)
- [x] 5.2 Write failing tests for `odial::windows::settings`: `find` finds a window only if it is visible, has no owner and belongs to the right file, with other case too, and also if it is minimised; `raise` restores it and keeps it maximised. They use a window of the test itself, and skip the part about being active where Windows does not allow it. Then add both; they pass
- [x] 5.3 Let a click on the dial open and raise the window (`a_click_opens_the_settings` clicks on a desktop that nobody sees. Whether `AllowSetForegroundWindow` is enough no longer matters: since `settings-by-holding-on-windows`, the settings get the right to come to the front by themselves if Windows refuses)
- [x] 5.4 Write failing tests with `odial-settings` itself and `ODIAL_PIPES`, each with a time limit: `--raise` without a window ends with status 1 and a line in the log, a second start ends and leaves one window, two starts at once leave one window, a start while the first is closing opens a new one, and `--config` opens a second one. Then add the mutex and `--raise`; they pass on the laptop (they open windows, so they need `CI` or `ODIAL_TAKE_FOCUS`)
- [x] 5.5 Write failing tests for the function that chooses the place in the order: focused, another window active, none active, and a topmost one active. Then use it in the settings window; they pass
- [x] 5.6 Write a failing test in `display/tests/window.rs`: the dial appears while a stand-in for the settings window is active, and is below it, while both are topmost. Then put the window on top again in the display; it passes on the laptop (on a desktop of its own that nobody sees, so the test says itself which window is active)
- [ ] 5.7 On the laptop, go through the scenarios of `active-window` in this change, also with Alt + Tab and the taskbar. All are as the spec says (not tried; moved to docs/windows-trials.md. The order of the windows is tested on a desktop that nobody sees, in `settings/tests/windows_desktop.rs` and `display/tests/window.rs`. The second screen and the virtual desktop are in `show-dial-on-windows`)
- [ ] 5.8 On the laptop, with another program active: a click opens the window in front; a click raises it when it is minimised, and when it is covered, with everything that was entered and the menu of the current app; the dial stays on the screen while the window opens (not tried; moved to docs/windows-trials.md)

## 6. Saving, and the dial of ASUS

- [x] 6.1 Write failing tests for `service::apply` on Windows, with own pipes and a stand-in for starting odial: both reached, only odial reached, nobody reached and then started, and nobody reached in time (with a short limit). Then add it; they pass, and the last one names the log folder
- [x] 6.2 On the laptop: saving changes the dial that is on without switching it off (The owner has saved in the settings on 26 December while the dial was on. The log says that odial used the new configuration, the next touch nine seconds later opened the dial without a swipe, and it had the menu for Edge from that file. What the window says if odial does not start is tested, in `windows_link.rs` and `window.rs`, so nobody has to rename a program for it)
- [x] 6.3 Write failing tests for the bar about ASUS: on both pages and in the search, with the service running, with a refused answer, gone after a new answer without any, and still there after saving. Then add it and ask at the start and with every `Focused`; they pass
- [ ] 6.4 On the laptop, with the owner, because it needs an administrator: the bar is there while the service runs, menus can be edited, and it goes away after stopping it in **Services** as the text says and coming back. Afterwards the service is as the owner wants it (not tried; moved to docs/windows-trials.md. Only the bar was seen, while the service ran)
- [ ] 6.5 On the laptop: after `odial --stop`, saving starts odial and the display (not tried; moved to docs/windows-trials.md)

## 7. Look and documentation

- [x] 7.1 Show the owner pictures of the window in light and dark mode: the menu, the page for the dial, the search for apps, the dialog, the bar about ASUS and a contrast theme, at 100 and 150 %, and one with a very light accent colour. Change what they do not like, and write it into design.md (Drawn with `cargo run -p odial-settings --example pages -- FOLDER windows`. The owner has looked at them and decided that the look is good as it is)
- [x] 7.2 Describe the settings window in "Windows" in the README, and what differs from Linux. Set the stage to done in docs/features.md; the table names what the user gets
- [ ] 7.3 Every sentence of that was tried on the laptop (not tried; what is left is in docs/windows-trials.md, together with 3.6, 4.4, 5.8 and 6.4)

## 8. Checks and review

- [x] 8.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on Linux (All of it passed for f97664e: on Linux in run 51943839924 on GitHub, and on Windows with 856 tests. Those that need `ODIAL_TAKE_FOCUS` skip themselves there, see 9.6)
- [x] 8.2 Independent review by a subagent done and findings resolved (Its findings are below. Only running the test of 9.6 is left)

## 9. Findings of the review

- [x] 9.1 Write failing tests with windows on a desktop that nobody sees: a click on the empty desktop, a dialog with its main window, and a window that opens behind the taskbar. Then change `order`; they pass
- [x] 9.2 Write failing tests for `=name` in `match`, for odial, the names in the list, "Added", the ready-made menus and the Start menu. Then add `config::fits` and use it everywhere; they pass, and patterns without `=` work as before
- [x] 9.3 Write failing tests for a window that closes while it is raised, a mutex of an administrator, and a window for another file in front of the usual one; then change `only` and `odial::windows::settings`; they pass
- [x] 9.4 Write failing tests for the release of PrtScn, the notice about ASUS beside a mistake in the file, and the chosen style with a contrast theme while the dial is off; then change the window; they pass
- [x] 9.5 Let the tests fail if the window does not ask again when it is used, or if the File Explorer is missing in the Start menu
- [ ] 9.6 Let `there_is_one_window_for_the_usual_file` fail if a window is not raised, also with one for another file in front; it passes on the laptop with `ODIAL_TAKE_FOCUS` (Written, but not run since then, because it takes the focus; moved to docs/windows-trials.md)

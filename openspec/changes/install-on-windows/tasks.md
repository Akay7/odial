# Tasks

All other changes for Windows must be finished. "On the laptop" means the PX13 with Windows, "on GitHub" its Windows computers. `packaging/windows/test-installer.ps1` changes the computer, so it only ever runs on GitHub, for a pushed branch; ask the owner before the first push. Where a task says "see it fail", look at that run.

## 1. The programs as the installer needs them

- [ ] 1.1 Write a failing test that looks for the stand-ins of `prepare-for-windows` in the `windows` folders of all three crates, by the comment `STAND-IN`, and compare each part in the table of its design, decision 2, with the code. None is left, and the test passes; a missing part is reported to the owner before going on
- [ ] 1.2 Write failing tests for `--autostart`: `off`, `off` twice, `on` without `off`, and after each a start with `--autostart` and one with `--session`, which starts in any case. They use their own `LOCALAPPDATA`. Then add it on Windows; they pass, and `odial --help` on Linux is unchanged
- [ ] 1.3 Write failing tests for the rule about an administrator's rights: elevated by the prompt, an administrator without prompts, an ordinary user, session 0, and `ODIAL_PIPES`. Then add it to `--session`; they pass. On the laptop, `odial --session` in a terminal that runs as administrator says why it does not start, and ends with status 2
- [ ] 1.4 Write a failing test that reads name and version from the three built programs, then add the version information to each `build.rs`; it passes on Windows, and `cargo build` on Linux needs nothing new
- [ ] 1.5 Draw `dist/odial.svg`, turn it into `dist/odial.ico` with an example, and show it to the owner at 16, 32 and 256 pixels in light and dark mode. Change what they do not like; Explorer shows it for all three programs
- [x] 1.7 Write failing tests for the switch in the settings window: only there if Windows starts odial, saved at once, and what cannot be written is told; and for the rule with a stand-in for the registry, and the choice in a folder of its own. Then add it; they pass
- [ ] 1.6 Name both systems where only Linux is named: README, AGENTS.md, the context in `openspec/config.yaml`, the description in `Cargo.toml` and the help of `odial`. AGENTS.md also says that a new program or file needs an entry in the installer and its check, and that only Setup has an administrator's rights; `git grep -n "on Linux"` shows only places that mean Linux

## 2. Notices and licences

- [ ] 2.1 Give `tests/notices.rs` a list for Windows, among them `clipboard-win`, `windows`, `winit` and `iced`, and without `sctk-adwaita`; see it fail on GitHub, where Python is. Then read the output of `cargo` as UTF-8
- [ ] 2.2 Write failing tests for `packaging/missing-licences`: a text is used for a library without one, and is an error if the library has its own. Then add the folder with `clipboard-win.txt`; the tests of 2.1 and 2.2 pass on both systems
- [ ] 2.3 Compare `rust-standard-library.txt` with `COPYRIGHT-library.html` of the toolchain for Windows, and look in the list of libraries for ones that are only under Apache-2.0 in `odial` and `odial-display`. Extend the text, and the table of licences in the README for Windows; every crate that the page names for Windows is in the text

## 3. Installer

- [ ] 3.1 Write `inno-setup.ps1` and try it on GitHub with a wrong checksum first: it stops without running the file. With the right one, `ISCC` answers
- [ ] 3.2 Write `build-installer.ps1` without the flag for the C library, and see its check for `VCRUNTIME140.dll` fail. Then add the flag; the three programs and `THIRD-PARTY.txt` are built
- [ ] 3.3 Write the parts "First installation", "Rights" and "Programs" of `test-installer.ps1`, and that it refuses without `CI` and beside an odial; see it fail with an empty Setup. Then write `odial.iss` with files, shortcut, `Run`, and the start; it passes. Fill in what is known about GitHub in design.md
- [ ] 3.4 Write the part "Too old", see it fail, then add the lowest version and its message; it passes
- [ ] 3.5 Write the part "Update", see it fail because files are in use, then add looking and ending in `PrepareToInstall`; it passes, and nothing outside the program folder was ended
- [ ] 3.6 Add closing the settings window with its questions. On the laptop, install and then run Setup again while the window is open: without changes, with changes and saving, with "Cancel" (odial still runs, and the old files are there), minimised, and open in a second account
- [ ] 3.7 Write the part "Uninstalling" without the dial of ASUS, see it fail while odial runs, then add ending the programs there; it passes
- [ ] 3.8 On the laptop, with the owner: install as an ordinary user, by "Run as administrator", and from a second account without administrator rights. The Task Manager shows for each who runs odial and that it is not elevated, and the last page is right. Restart, switch odial off under the startup apps, restart, and switch it on again. Fill in the last row of "Not known yet" in design.md
- [ ] 3.9 README: installing on Windows with the warning, Smart App Control and the checksum; updating, other accounts, the start at sign-in with `--autostart`, the log, `--check` and `--reload`, and removing with the folders that stay. The section "Windows (in development)" becomes a normal one and also says that the dial does not work while the touchpad is switched off in Windows. Each command was run as written, in PowerShell

## 4. Dial of ASUS

- [ ] 4.1 On the laptop, after asking the owner, because it needs an administrator: stop `ASUSDialService` and look for one minute which programs of ASUS stay and whether one still reacts to the dial. Start it again and look which programs come back, now and after signing in again. Fill in the table in design.md and correct steps 3 and 4 of decision 6 and the spec if needed; the services are as before
- [ ] 4.2 Write the stand-ins for both services and the part "Dial of ASUS" of `test-installer.ps1` for not asked, asked and declined; see it fail, then add the offer and switching off; it passes
- [ ] 4.3 Add two updates, a removed service, a delayed start and uninstalling to that part; see it fail, then add bringing back; it passes, and no key of odial is left
- [ ] 4.4 On the laptop, with the owner: the window has the offer selected. Install with it, restart, and use odial; the ASUS dial is off, and the pointer, two-finger scrolling and the other functions of ASUS work. Install again: no offer. Uninstall: the ASUS dial works as before. Then the same with the offer deselected: odial waits, and the settings window says why
- [ ] 4.5 README: the offer, what exactly is changed, how to switch the ASUS dial off or on later without odial, and what an update by ASUS can do; the commands were run as written

## 5. Release

- [ ] 5.1 Add the job `windows-installer` to `ci.yml`. A branch whose Setup lacks a file on purpose fails, without it the job passes, and Setup and checksum are in the artifact
- [ ] 5.2 Add both files to `release.yml`, and see on a fork, or in a private copy without the variable for OBS, that a tag with a broken installer publishes nothing and one with a good installer publishes the archive, Setup and both checksums. Ask the owner before creating that copy, and before deleting it
- [ ] 5.3 docs/releasing.md: the installer, its version of Inno Setup and how to change it, the texts in `missing-licences`, and the list for the laptop. The list has light, swipe and ring, the pointer, menus per app, preview, dragging, the light and dark mode, sleep, locking, signing out while the dial is on, a second account, updating with the settings window open, and uninstalling with the ASUS dial back, also from an account without administrator rights; each entry says what must be seen

## 6. Everything together

- [ ] 6.1 On the laptop, with the owner and the Setup of the last commit: go through the whole list of docs/releasing.md. Everything is as it says, and what is not is corrected with a failing test first, or written down as a limit in the README if the owner agrees
- [ ] 6.2 Set the stage in docs/features.md to done, so that all seven are; the table says what the user gets, and the README names Windows 11 24H2 as supported
- [ ] 6.3 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, `tests/vm/run.sh` on Linux, and all jobs on GitHub for the last commit
- [ ] 6.4 Independent review by a subagent done and findings resolved

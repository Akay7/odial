# Tasks

"On the laptop" means the PX13 with Windows, "on Linux" a computer or GitHub with Linux. Tests without either run with `cargo test` on Windows, also on GitHub. Each of them has pipes of its own, so that an installed odial is left alone.

## 1. Pipes

- [x] 1.1 Write a failing test that `odial --check`, started with an `APPDATA` of its own, reads the configuration there; change `files` if it asks Windows for the folder instead. Add the dependencies of design decision 1; `cargo clippy --workspace --all-targets` passes on both systems, and `cargo tree` on Linux is as before
- [x] 1.2 Write failing tests for the names: two users, two sessions, three programs and `ODIAL_PIPES`; then add `Names`, and the tests pass
- [x] 1.3 Write failing tests for `Listener`: a second one gets `AddrInUse`, the name is free after the first is gone although a client and a started program still run, the descriptor names only the own user, and several clients can connect; then add it, and they pass
- [x] 1.4 Write failing tests for `pipe::connect`: nobody there, an owner other than the expected one, who receives nothing, and a moment without a free instance; then add it, and they pass
- [x] 1.5 Write failing tests for `Lines`: a message in two parts, two in one part, a cancelled wait in the middle, a line of the greatest length and one that is a byte longer; then add it, and they pass
- [x] 1.6 Describe `ODIAL_PIPES` for tests in AGENTS.md; the names there match those of a program that runs with it

## 2. odial and the settings window

- [x] 2.1 Write failing tests that compare every message with its text in design decision 2, and for one of an unknown type; then add `requests`, and they pass
- [x] 2.2 Write failing tests for odial's end: `open`, a preview, one with a mistake, `active`, `recall` with one open and one other connection, `reload`, `stop`, a line that cannot be read, a broken connection, and a second window that takes over; then add `Link`, and they pass
- [x] 2.3 Write failing tests for the window's end, after those in `tests/kde.rs`: it learns the menu and sends its drafts, an odial that starts later or again gets the draft, `opened` is dropped without odial, and an odial that does not answer is given up after two seconds; then add `send`, `is_active` and `recall`, and they pass
- [x] 2.4 Write a failing test that runs `daemon::operate` with simulated touches and this end of the pipe: a reload with a new menu keeps the dial on, one with a mistake keeps the old menu, and `stop` releases the pointer and switches the dial off; then use `link` in `main`, and it passes

## 3. Display

- [x] 3.1 `display::feed` has the way to the display from `prepare-for-windows` (design decision 4); `tests/display.rs` and `display/tests/feed.rs`, which now run on both systems, and `tests/vm/run.sh` pass on Linux
- [x] 3.2 Let these tests run on Windows, apart from value commands, which need `read-windows-touchpad`, and see them fail. Add failing ones for a display that ends and comes back, and one with another owner. Then add the way on Windows, and they pass
- [x] 3.3 Write failing tests for `Receiver`: the last of several pictures, nonsense, `reload`, `stop`, `Off` when odial's connection ends, a second display, and a free name after it is dropped; then add it, and they pass
- [x] 3.4 Write failing tests that start `odial-display`: a second one and one with a mistake in the file end with status 2, `stop` ends it with status 0, and a reload with a mistake does not end it; then use the receiver in its `main`, and they pass

## 4. Terminal, log and commands

- [x] 4.1 Write failing tests that each of the three programs has the entry of design decision 9 in its file, and that `odial --check` ends with status 0 without a console and prints into a pipe; then add the manifest and the build scripts, and they pass. On the laptop, `odial --check && echo ok` works in cmd, and `odial-display` has no terminal if a program without one starts it through the shell, as Win + R does
- [x] 4.2 Write failing tests for `LogFile` with a small limit: a full file, an older one that exists, two instances on one path, a file that cannot be renamed, and a message that is too long; then add it, and they pass
- [x] 4.3 Write failing tests that a mistake in the file is in the log with time, file and problem but without colours, for odial and the display, and that turning the dial leaves no positions there; then add `log::start` and `log::problem` and use them in all three programs. They pass, and `tests/vm/run.sh` passes on Linux
- [x] 4.4 Write failing tests for `--reload` and `--stop`: nobody runs, only the display runs, a stand-in for odial with the real `Link` in a process of its own, and that this process has ended when `--stop` returns; then add both, and they pass. `odial --help` names them on Windows and not on Linux
- [x] 4.5 Add to AGENTS.md that the programs stay console programs, and where their log is; both match a program that was started

## 5. Running, restarting and signing out

- [ ] 5.1 Write failing tests for the hidden window, with messages that the test sends: `WM_ENDSESSION` stops and only returns after `close` or three seconds, and a sign-out that was called off changes nothing; then add `ending`, and they pass on the laptop and on GitHub *(the tests are in `tests/ending.rs` and pass on the laptop. On GitHub they need its job for Windows, which belongs to task 5.1 of `install-on-windows` now)*
- [x] 5.2 Write failing tests for the rules on both systems: status 0, 2 and others, 19 and 20 failures within 120 seconds, 20 in a longer time, `start` afterwards, and the same numbers as in `dist/*.service`; then add `restart`, and they pass
- [x] 5.3 Write failing tests for the supervisor with stand-in programs and short times: a failure, status 2, a second start while one program runs and one has ended, `stop` while it waits to start one again, a program that does not react, and an application that goes on; then add `odial --session` and `launch`, and they pass
- [x] 5.4 On the laptop: run `odial --session` in a terminal and end `odial-display` by force; it is back after three seconds. Close the terminal; no program is left
- [ ] 5.5 On the laptop, with the owner: start `odial --session` with Win + R and sign out and in; its log has the end by signing out, and no failure or new start after it. If `read-windows-touchpad` is merged already, sign out with the dial on, and the light is off *(not tried; moved to docs/windows-trials.md. The light stays as it is, because the driver of ASUS switches it)*
- [x] 5.6 Update the stage in docs/features.md; it says what works by now and that nothing is drawn yet

## 6. Checks and review

- [x] 6.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass on both systems, and `tests/vm/run.sh` on Linux *(on Linux all of it passed on GitHub for f97664e, run 51943839924; on Windows 856 tests passed for the same commit)*
- [x] 6.2 Independent review by a subagent done and findings resolved. Write failing tests for them: a session whose output nobody reads, `--stop` with a program that hangs, a connection with low integrity, what the programs keep of the session, a second session while the first ends, a name that somebody else has, a request during the start, and the help on both systems; then resolve them, and the tests pass. No test can start an odial that would use the touchpad, even with broken code

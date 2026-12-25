# Design

## Context

See proposal.md for the reasons. The boundary comes from `prepare-for-windows`, design decision 2. This change fills `link` and `files` for Windows, and adds `log`, which the table there does not name. Where names in the code of stage 1 differ from those below, the code counts.

How it works on Linux, and what has to take its place:

| Linux | Code today |
|---|---|
| Object `org.odial.Settings` on the session bus: preview, current menu, whether the window is active | `src/preview.rs`, `settings/src/link.rs` |
| The bus name `org.odial.Daemon`: one odial per user | `kde::claim_name` |
| Datagrams to `odial-display.sock`: pictures, and one display per user | `display::feed`, `display/src/receiver.rs` |
| `SIGUSR1`, `SIGTERM`, `SIGINT`, `SIGHUP` | `run` in `src/main.rs`, `display/src/reload.rs` |
| `Restart=on-failure` and its limits | `dist/*.service` |
| Everything on stderr goes to the journal | `src/log.rs`, `eprintln!` in all three programs |

Until `read-windows-touchpad` is merged, `odial` on Windows ends with "no ASUS touchpad found" before it reaches its loop. So its end of the pipe is tested here with simulated touches, as in `tests/daemon.rs`, and the real program only later.

### Tried on the laptop (Windows 11, build 26300, ordinary user, 2026-12-26)

| What | Result |
|---|---|
| Creating the first instance of a pipe that exists | Error 5, access denied |
| The same after the server is gone, while an old client still has its handle | Works, so a hanging client does not block a restart |
| Connecting while no instance is free | Error 231, busy. Without a server: error 2. If the pipe does not allow us: error 5 |
| Security descriptor `O:<me>D:P(A;;GA;;;<me>)` | Accepted. The client can read the owner with `GetSecurityInfo`. Another account as owner is refused (error 1307) |
| Data written just before the client closes | Still arrives |
| Console program with `consoleAllocationPolicy` `detached` in its manifest, started by a program without a console | No console, no window, no handles for output |
| The same started in a terminal | Prints there, and the shell gets its status |

## Goals / Non-Goals

**Goals:** stages 5 and 6 can be written against decisions 2 to 5 without reading the code. The rules are tested on both systems, everything else on GitHub, without a touchpad.

**Non-Goals:** drawing, the settings window, starting at sign-in, the README for Windows. Windows 11 before 24H2, see decision 9. Protection against other programs of the same user: they could change the configuration or the programs' memory anyway.

## Decisions

### 1. One kind of pipe

`odial::windows::pipe` has what all ends share. `tokio` needs the feature `io-util` for Windows in addition; `odial-display` gets `tokio` as a dependency for Windows. The functions of Windows named below are in the features `Win32_Security_Authorization`, `Win32_System_Pipes`, `Win32_System_RemoteDesktop`, `Win32_System_Threading` and `Win32_UI_WindowsAndMessaging` of the crate `windows`.

**Names.** `Names { prefix, session, user }` gives `\\.\pipe\odial-<session>-<SID>`, and `odial-display-…` and `odial-session-…` for `Program::{Odial, Display, Session}`. The session comes from `ProcessIdToSessionId`, the user from the process token (`TokenUser`, `ConvertSidToStringSidW`). All pipes of a computer share one name space, so both have to be in the name.

The variable `ODIAL_PIPES` replaces the prefix `odial`. With it, tests start the real programs without touching an installed odial. Started programs inherit it.

**Creating.** `Listener::claim` uses `ServerOptions` with `first_pipe_instance(true)` and `reject_remote_clients(true)`, bytes in both directions, through `create_with_security_attributes_raw`:

- The descriptor is `O:<SID>D:P(A;;GA;;;<SID>)`. The owner is set because objects of an elevated program otherwise belong to the group of administrators, and the check below would fail.
- The handle is not inheritable. An application started from the dial would otherwise keep the name after odial has ended.
- Error 5 becomes `io::ErrorKind::AddrInUse`, as from a Unix socket. The programs then end with status 2 and say that they are already running or that somebody else has taken their name.

`Listener::next` creates the next instance before it returns a connected one, so that clients always find one.

**Connecting.** `pipe::connect` uses `ClientOptions`, whose default only lets the server identify the client, not act for it. Before anything is sent, it reads the owner of the handle (`GetSecurityInfo`, `SE_KERNEL_OBJECT`, `OWNER_SECURITY_INFORMATION`) and compares it with `Names::user`. Another owner, error 5 and error 2 all mean that nobody is there. After "busy" it tries again every 20 ms, for two seconds.

The server needs no check: the descriptor lets nobody else in.

**Lines.** Every message is one JSON value in UTF-8 on a line of its own, ended by `\n`. `serde_json` writes line breaks in texts as `\n`, so they cannot split a message. `Lines` collects bytes until a line is complete. It keeps them if waiting for it is cancelled, which `read_line` of `tokio` does not. A line may have 1 MiB to odial and `MAX_MESSAGE` (16 KiB) to the display, not counting its end. After a longer one the connection is closed, and the log says so without the content.

Alternatives: message pipes keep messages apart, but then the length needs a second rule for messages that come in parts. D-Bus would have to be installed. TCP is open to other accounts.

### 2. Messages

`odial::windows::messages` has them as the enums `Request` and `Answer`, with `serde(tag = "type", rename_all = "kebab-case")`. A menu is its number among the `[[app]]` of the configuration, or `null` for all other applications, so that no special number is needed as on D-Bus.

To odial:

| Request | Answer | Meaning |
|---|---|---|
| `{"type":"open"}` | `{"type":"menu","menu":2}` | "I am a settings window." The menu is the one for the window that was used last. From now on, this connection gets `recalled` |
| `{"type":"show","text":"…","menu":2}` | `done` or `refused` | The preview: the text of a whole configuration, or `null` for the file as it is, and the chosen menu |
| `{"type":"active"}` | `{"type":"active","active":true}` | Whether the settings window is the active one |
| `{"type":"recall"}` | `done` | Sends `{"type":"recalled","menu":0}` to every connection that has sent `open` |
| `{"type":"reload"}`, `{"type":"stop"}` | `done` | As the signals on Linux |

To the display:

| Request | Answer | Meaning |
|---|---|---|
| `{"enabled":…}` | none | The pictures of `display-feed`, unchanged |
| `{"type":"reload"}`, `{"type":"stop"}` | `done` | |

To `odial --session`: `{"type":"start"}` and `{"type":"stop"}`, both with `done`.

- `done` is `{"type":"done"}`. It means that the request has arrived, not that it is finished. So `--reload` also succeeds with a mistake in the file, as `systemctl reload` does; `odial --check` finds it before.
- `refused` is `{"type":"refused","reason":"…"}`. It is also the answer to a line that odial or the session cannot read. The connection stays. The display ignores such lines, as today.
- Answers come in the order of the requests. `recalled` can come between them.
- A preview belongs to its connection. When that ends, for whatever reason, the preview ends, unless another connection has shown a later one. That is the rule for names on the bus today, with a number for each connection as its owner.

### 3. The ends of odial and of the settings window

In `odial::windows::link`, with the same meaning as on Linux:

```rust
pub fn connect(names: &Names, setups: watch::Receiver<Arc<Setup>>, windows: watch::Receiver<Active>) -> io::Result<Link>;
pub struct Link { pub controls: UnboundedReceiver<Control>, pub previews: watch::Receiver<Option<Preview>>, /* … */ }
impl Link { pub async fn close(self); }

// For the settings window
pub async fn send(names: &Names, opened: impl FnOnce(Menu), recalled: impl Fn(Menu), drafts: watch::Receiver<Option<Draft>>) -> io::Result<()>;
pub async fn is_active(names: &Names) -> io::Result<bool>;
pub async fn recall(names: &Names) -> io::Result<()>;
// Tells who was reached
pub async fn reload(names: &Names) -> io::Result<Reached>; // { odial: bool, display: bool }
```

- Each connection has a task of its own on odial's one thread. The rules of the preview stay in `preview`; this only calls them.
- `send` tries again every 500 ms while odial does not run, because no message says that it has started. After each new connection it sends `open` and the latest draft. If the first try fails, it drops `opened`, so that the window does not wait.
- Every answer has two seconds, as `CALL_TIMEOUT` today. A window that does not take what odial sends for two seconds loses its connection.
- `link::reload` is for saving in the window, too. If it did not reach odial, the window calls `supervisor::launch`, see decision 7.

### 4. The way to the display

`display::feed` keeps its state, its pace and its texts, and gets the way to the display instead of `socket` and `user`. Both systems offer it as a type with `reach`, which fails if nobody listens, and `send`, which says `WouldBlock` if the display is behind. For Linux that is today's `connect` and `send`.

On Windows it keeps its connection:

- `reach` first looks whether the connection has ended: `try_read` then returns 0 or an error instead of `WouldBlock`. After that it connects anew. So no value command runs without a display. "Busy" counts as `WouldBlock`.
- `send` uses `try_write`. `mio` reports success as soon as a write has begun, and `WouldBlock` as long as an earlier one is not finished, which is what `feed` needs. A failure only shows at the next write. `feed` then connects once more and sends the picture again.
- The buffer of 64 KiB takes several pictures. Data that is in it arrives even if odial has ended.

### 5. The display's end

The window of stage 5 has a loop of its own for messages of Windows. So `odial_display::windows::receiver` listens on a thread with a small `tokio` runtime:

```rust
pub fn listen(names: &Names, wake: impl Fn() + Send + 'static) -> io::Result<Receiver>; // AddrInUse: already running
impl Receiver { pub fn take(&self) -> io::Result<Arrived>; } // { view: Option<View>, reload: bool, stop: bool }
```

- Of several pictures only the last is kept. `wake` is called after something has arrived; stage 5 posts a message to its window there. Dropping the `Receiver` ends the thread and frees the name.
- When the connection that the last picture came from ends, the view is `Off`. Otherwise the dial would stay on the screen after odial has crashed.
- `reload::display` is used as it is. `Requests` stays in `linux`.

Until stage 5, `main` on Windows reads the configuration, listens, reloads and stops, and logs that it draws nothing yet.

### 6. `odial --reload` and `odial --stop`

Both, and `--session`, only exist on Windows and exclude all other options (`exclusive` in `clap`).

`--reload` asks odial and the display. It ends with status 0 if odial was reached. A missing display is only mentioned.

`--stop` has to return only when the files can be replaced:

1. Connect to all three pipes. Take each process with `GetNamedPipeServerProcessId` and `OpenProcess(PROCESS_SYNCHRONIZE)` while the connection is open, so that the number cannot mean another process. If nobody is there, say so and end with status 1.
2. Send `stop` to the session and wait for `done`; from then on it starts nothing. Then send it to odial and the display, which may run without a session.
3. Wait for all processes, together at most ten seconds. Otherwise name those that are left and end with status 1.

An open settings window is not closed. The installer has to do that.

### 7. `odial --session`

`odial::windows::supervisor` runs `odial.exe` and `odial-display.exe` from its own folder, with `DETACHED_PROCESS` and without input and output. It has no job object, so applications from the dial go on. `launch(program)` starts `odial --session` in the same way, for the settings window.

**One per user** by the pipe `odial-session`, which is also how a second start reaches the first. It sends `start`, and the first starts what had ended for good. If the first is just ending, the second takes its place; it tries that for two seconds.

**Rules** in `restart`, pure and for both systems, so that its tests run everywhere:

- Status 0: ended for good. Status 2: for the user, also ended for good.
- Anything else, also a crash: again after 3 seconds. The 20th failure within 120 seconds ends it for good. systemd counts starts instead of failures, which is the same for a program that fails at once.
- `start` forgets earlier failures.

A test compares the numbers with those in `dist/*.service`.

**Stopping.** On `stop`, Ctrl+C or a closed terminal it sends `stop` to both programs, repeats that while a program has no pipe yet, and ends by force what is left after five seconds. When both programs have ended for good, it ends, too.

If somebody ends only the session by force, both programs go on. A new session then finds their names taken, gets status 2 from its own, and leaves them alone, but does not watch them. That is accepted: it needs the Task Manager, and `odial --stop` still reaches them.

### 8. Signing out and closing the terminal

Windows tells windows that the session ends. It does not tell console programs that load `user32.dll`, and it does not tell message-only windows. So `odial::windows::sign_out` has a thread with an ordinary top-level window that is never shown.

- `WM_QUERYENDSESSION`: returns `TRUE` and does nothing else, because another program can still keep the user signed in.
- `WM_ENDSESSION` with `TRUE`: sends `Control::Stop` and does not return before `Link::close` was called, or three seconds have passed. Windows may end the process as soon as it returns, and does so after five seconds in any case. With `FALSE` nothing happens.

The installer's "Restart Manager" uses the same messages, which is fine.

`--session` uses the same window, but only to start nothing any more and to end. odial gets the message itself.

`ctrl_c`, `ctrl_break` and `ctrl_close` from `tokio::signal::windows` also become `Control::Stop`. For `ctrl_close`, `tokio` 1.54 keeps the process alive until it ends by itself or Windows ends it.

A program that is ended by force cannot clean up. As on Linux, the light then goes off when odial starts again.

### 9. Console programs that open no console

The usual way is a GUI program that attaches to the console it was started from. But a shell does not wait for a GUI program and does not get its status, so `odial --check && odial --reload` would not work, and its text would appear behind the next prompt.

Windows 11 24H2 (build 26100) has a better way: a console program with `<consoleAllocationPolicy>detached</consoleAllocationPolicy>` in its manifest uses the console it is started from, and gets none otherwise. All three programs stay console programs. `dist/windows.manifest` is built in by a `build.rs` of each crate, with the linker arguments `/MANIFEST:EMBED` and `/MANIFESTINPUT:`, and only for Windows. Stage 5 can add what it needs about scaling there.

Without a console there are no handles for output. Rust then ignores what is printed.

An older Windows 11 ignores the entry and would show an empty terminal at sign-in. Microsoft no longer supports these versions. The installer should refuse them, which is for `install-on-windows`.

### 10. Log files

Every running program has its own file in `files`' folder for state, `%LOCALAPPDATA%\odial`: `odial.log`, `odial-session.log`, `odial-display.log` and `odial-settings.log`, each with one older file `….old.log`. Each file has at most 500,000 bytes, so all eight together have 4 MB.

`odial::windows::log::LogFile` is an `io::Write` that appends each message with one write:

- Before it writes, it looks at the length of the open file. If the message does not fit, it opens the path again, because another instance may have changed files already, and only then renames the file to the older one. If renaming fails, it empties the file. So the limit always holds, apart from two instances writing at the same moment.
- A message that is longer than a file is cut.

`log::start(program, hide_touches)` sets up `log::subscriber` with that file and stderr, so that a terminal shows the same. Colours are off on Windows. A panic is logged as well. `--check`, `--reload`, `--stop` and `--help` only print.

The final errors and the messages of the display and the settings window go to stderr with `eprintln!` today, without `tracing`. They change to `log::problem(program, text)`, which on Linux prints exactly the same line, and on Windows logs it with the time.

Touches are logged at the level `trace`, and the default is `odial=info`. `hide_touches` stays off on Windows: every program of the user can read the touchpad there anyway, so there is nothing to protect from them. `ODIAL_LOG=odial=trace` is the user's request.

Alternative: the session collects the output of both programs, as the journal does. But then a crash of the session would lose the log, the settings window would have none, and the output of applications would be in it.

## Risks / Trade-offs

- [Another account takes the name of a pipe first] → It gets nothing, because the owner is checked. But odial then ends with status 2. Accepted: this needs an account of the same computer that means harm, and the message says it.
- [Signing out behaves differently in reality than in the test, which sends the messages itself] → Task 5.5 signs out on the laptop. With the light, this can only be checked once `read-windows-touchpad` is merged, so the list of `install-on-windows` needs it, too.
- [The computers of GitHub have no usable desktop for the hidden window] → Task 5.1 shows it. Then that test only runs on the laptop, and AGENTS.md says so.
- [Tests stop or change an odial that is in use] → Every test has its own `ODIAL_PIPES`, `APPDATA` and `LOCALAPPDATA`. So `files` has to read these variables instead of asking Windows for the folders. If stage 1 did it otherwise, task 1.1 changes it.
- [`display::feed` changes for Linux, too] → Its tests stay as they are, apart from how the feed is created, and `tests/vm/run.sh` passes.

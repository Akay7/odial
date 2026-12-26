# Design

## Context

See proposal.md for the reasons, the specs for the behaviour, and `prepare-for-windows` for the platform boundary. Where names in the code of earlier stages differ from those below, the code counts.

Shared already: `window` (what the window shows and does), `document`, `file`, `presets`, `layouts`, and the merging and recognising in `applications`. Linux only: reading `.desktop` files, `link`, `service` with `systemctl`, raising through KWin, and the colours of KDE.

### What this stage needs from the others

| Stage | What |
|---|---|
| 1 | `config::Key`, the folders `linux` and `windows` in `settings/src`, and `files::settings_lock` below `%LOCALAPPDATA%\odial`, in a folder that exists |
| 2 | The table of scan codes, also in the other direction: from a code such as `0xE05F` (extended) to a `Key` |
| 3 | `windows::asus`, which says whether `ASUSDialService` is in the way, and whether the driver of ASUS switches the dial. The class of a window as `firefox 308046B0AF4A39CB`: file name without `.exe`, a space, application id. `odial-settings.exe` beside `odial.exe` counts as the settings window |
| 4 | `link::send`, `is_active`, `recall` and `reload` (`Reached`), `supervisor::launch`, `log::start` and `log::problem`, and the manifest without a console |
| 5 | `scheme::chosen` with a `Scheme` in every case, `Style::LOOKS` and `look()`, short icon names in `presets` and `layouts`, and the place in the display where a click arrives |

### Seen in the sources of iced 0.14 (iced_winit 0.14.1, winit 0.30.13, cosmic-text 0.15)

| What | Result |
|---|---|
| Title bar | iced makes it dark or light to fit the theme of the window. Nothing to do |
| `system::theme_changes` | Reports light and dark on Windows, but no new accent colour. iced does not pass on messages of Windows |
| `window::set_level` | `Normal` is `HWND_NOTOPMOST`, see decision 8 |
| `window::gain_focus` | Does nothing for a minimised window. Otherwise it presses Alt for a moment to get the right |
| `window::run` | Gives the handle of the window, on its thread. For everything that iced cannot do |
| Keys without a name | `NativeCode::Windows(u16)`, the scan code with `0xE000` for extended ones |
| AltGr | The Ctrl that Windows adds is left out |
| Semibold text | Only from a font file that lists exactly this weight. Fonts with variable weight count with their normal one |
| Drag and drop | On by default, and calls `OleInitialize`, which ends the program if the thread already uses COM in another way |

### Tried on the PX13 as an ordinary user (2026-12-26)

| What | Result |
|---|---|
| A child that inherits the handle of a locked file | Has no lock. It is gone as soon as the parent closes the file, although the child still runs |
| `HWND_NOTOPMOST` for the settings window after another one was activated | The settings window covers that one |
| `SetWindowPos` with the other window as `hWndInsertAfter` | The settings window is no longer topmost and directly below the other one |
| Dial made topmost again while the settings window is topmost | The dial covers it. `HWND_TOPMOST` for the settings window brings it back above, and all stay topmost |
| Inserting the dial after the settings window instead | The dial can lose "topmost" |
| Start menu folder | 124 entries. 77 have a target, 47 are packages. Reading all took a second through PowerShell |
| Entries among them | Websites, a help file, consoles for administrators (`.msc`), a website opened by `explorer.exe`, `cmd.exe` with a script |
| `SegUIVar.ttf` | One family, "Segoe UI Variable", with weights from 300 to 700 |
| The program itself, unoptimised, at 250 % in dark mode | The title bar is dark, the text is Segoe UI and headings are semibold. The surface of the window was `#191A1B` when it was seen first and `#202020` from its first picture on, never white |
| The same, optimised | The window is there 0.95 seconds after the start and has its first picture 0.1 seconds later. It uses 24 MB |
| Reading the Start menu in Rust | 0.6 to 1.1 seconds, unoptimised and not right after a start of the computer |
| Another helper window of winit | It is visible for Windows, 32 points large, transparent, and a tool window. A search for visible windows without an owner finds it |

## Goals / Non-Goals

**Goals:** one window code for both systems. What decides is a pure function and is tested on both, also the look of Windows on Linux. Nothing changes on Linux.

**Non-Goals:** Mica and other translucent backdrops: the window is drawn by the processor and gets the plain colours that Windows uses without transparency. Animations. An own icon, see `install-on-windows`. Recording shortcuts that Windows keeps.

## Decisions

### 1. A second set of controls beside Breeze

`Colours` gets a private field with the toolkit, `Breeze` or `Windows`. `Colours::of(scheme)` stays Breeze, `Colours::windows(scheme)` is new. Every style function, such as `button` or `switch`, chooses by it; those for Windows are in `settings/src/colours/windows.rs`. `Colours::sizes()` gives what `window.rs` has as numbers today. Both sets compile on both systems.

| Size | Breeze, as today | Windows |
|---|---|---|
| Text, small text | 16, 13 | 14, 12 |
| Text on the small buttons beside a function | 13 | 14 |
| Heading | 20 | 20, semibold |
| Corners of controls, of dialogs and lists that open | 5, 5 | 4, 8 |
| Space in a button, above and beside the text | 5, 10 | 6.9, 11, so with a line of 18.2 it is 32 high |
| Space in a field | 5 | 6.9, 10 |
| Switch, choice (`radio`) | 16, 16 | 20 with a knob of 12, 20 |

The colours are those of WinUI (`Common_themeresources_any.xaml`), with its opacities as they are. `Scheme` gives the backgrounds, texts and the two shades of the accent.

| Part | Light | Dark |
|---|---|---|
| Line around controls and cards | black 6 % | white 7 % |
| Button: normal, pointer on it, pressed | white 70 %, `#F9F9F9` 50 %, 30 % | white 6 %, 8 %, 3 % |
| Main button | `selection`, then 90 %, 80 % of it, with `selected_text`, no border | the same |
| Not available: button, its text | `#F9F9F9` 30 %, black 36 % | white 4 %, white 36 % |
| Not available: main button, its text | black 22 %, white | white 16 %, white 53 % |
| Entry in a list: chosen or pointer on it, pressed | black 3.5 %, 2.4 % | white 6 %, 4 % |
| Outline of a switch or choice that is off | black 45 % | white 55 % |
| Behind a dialog | black 30 % | black 30 % |
| Notice about ASUS | `#FFF4CE` | `#433519` |

- **A chosen entry** keeps its text colour and gets a bar in the accent colour at its left edge, 3 wide and 16 high. A tab gets it below its text, 16 wide.
- **A switch or choice that is on** is filled with the accent colour, and its knob or dot has `selected_text`.
- **A field** has the same border on all sides, in the accent colour while it is used. Windows only draws a stronger line at the bottom, which `text_input` cannot do.
- **The main button** keeps its full colour under the pointer if its text could not be read on 90 % of it, with a contrast below 4.5 to 1. While it is pressed it has 80 %, as in Windows, and 3 to 1 is enough for that moment.
- **The dialog** has three buttons of the same width, in a part of their own with the colour of the window, as in Windows.
- **With a contrast theme** (`line` of the scheme is 1), lines have the colour of the text, and a chosen entry has `selection` and `selected_text`. Opacities would make them invisible.

### 2. Font and window

On Windows, `iced::application` gets `default_text_size` 14 and `default_font` "Segoe UI Variable". If that is missing, cosmic-text takes "Segoe UI" by itself. Headings name "Segoe UI" with the weight semibold, which has a file of its own. With "Segoe UI Variable" they would end in some other font, because of the rule for semibold text above.

`drag_and_drop` is off: nothing can be dropped here, and `OleInitialize` is one risk less.

winit gives the window no icon. `ExtractIconExW` reads the first one of the program's own file, and `WM_SETICON` sets it in both sizes. Without one nothing happens. `install-on-windows` puts the icon into the file.

Closing a minimised window with changes, for example from its picture in the taskbar, restores it first with `window::minimize(id, false)`. Otherwise nobody would see the question.

### 3. Changes in Windows while the window is open

`UISettings.ColorValuesChanged` reports mode, accent and contrast themes. It calls from a thread of its own, and only as long as the object lives. The handler sends into a channel, and the stream from it, which also keeps the object, becomes `Message::Colours`, in the same way as `Recalled` today. For every event `scheme::chosen` is read again. An unchanged scheme is not sent. Whether the new colours can already be read when the event comes is not certain, so it is read once more 200 ms later. Task 1.8 tries it. `changes::follow` has these rules, and gets the events, the pause and what to read, so its test needs no Windows settings.

`Message::Mode` stays for Linux without KDE.

### 4. Words

Constants with the same names in `settings/src/linux/words.rs` and `settings/src/windows/words.rs`:

| Where | Linux | Windows |
|---|---|---|
| `KEY_LEFTMETA`, `KEY_RIGHTMETA` | Meta, Right Meta | Win, Right Win |
| `KEY_SYSRQ` | Print | PrtScn |
| Choices when closing | Save, Discard, Cancel | Save, Don't save, Cancel |
| Question | Do you want to save your changes or discard them? | Do you want to save your changes? |
| Where the window is found | in the program menu | in the Start menu |
| Example of a command | konsole | notepad |
| Style of the desktop | KDE colours | Windows colours |

The page for the dial already lists `Style::LOOKS` and marks `document.style().look()`. A click on the style that is marked changes nothing, so `kde` stays in a file that is also used on Linux.

### 5. Programs of the Start menu

`settings/src/windows/applications.rs` reads the folder `shell:AppsFolder`, which has desktop programs and packages alike: `SHGetKnownFolderItem(FOLDERID_AppsFolder)`, `BindToHandler(BHID_EnumItems)`, and for each `IShellItem2` the name (`SIGDN_NORMALDISPLAY`), the id (`SIGDN_PARENTRELATIVEPARSING`), `PKEY_Link_TargetParsingPath` and `PKEY_Link_Arguments`. Neither an entry that fails nor an unknown one stops the rest.

A pure function in `settings/src/start_menu.rs`, tested on both systems, makes an `Application` of these four texts, or nothing. Its classes must fit the class that stage 3 builds:

1. **Package** (no target, id with `!`): the id. The version is not in it, so it survives updates.
2. **File Explorer** (id `Microsoft.Windows.Explorer`): `explorer`.
3. **Target that is not an `.exe`:** left out. These are websites, documents, `.msc` and folders.
4. **Uninstaller** (file name starts with `unins`): left out.
5. **Otherwise** the file name without `.exe` and the id, as far as they count.

The file name does not count if it is the name of a host: `cmd`, `powershell`, `pwsh`, `wscript`, `cscript`, `mshta`, `rundll32`, `mmc`, `control`, `explorer`, `msiexec`, `java`, `javaw`, `python`, `pythonw`, `chrome_proxy`, `msedge_proxy`, `update`, `setup`. Neither does it if the arguments contain `://`. A menu for `cmd` would otherwise fit every such window. For Squirrel (`Update.exe --processStart Discord.exe`), the file named there counts.

The name loses `-launcher` at the end, and a version after a `-`, `_` or space: `blender-launcher` is `blender`, and `gimp-3.0` is `gimp`, which also fits the next version. Digits without a separator stay: `obs` instead of `obs64` would also fit Obsidian.

The id counts if a program chose it itself: not `Microsoft.AutoGenerated.…`, no path (it starts with `{` or a drive letter), and not only hexadecimal digits, such as the one of Firefox, which belongs to its folder. It is needed for LibreOffice: all of its windows belong to `soffice.bin`, and only the id says which program it is, such as `TheDocumentFoundation.LibreOffice.Writer`. The original plan named `soffice.bin` for the layouts; that would give Writer, Calc and Impress the same one.

If nothing is left, the entry is left out. Merging and sorting stay as they are.

**Whole names.** The names that are found this way are short, and odial looks for them everywhere: `steam` is also in Teams and in the folder of every game from Steam, and `Code` in `Adobe Media Encoder.exe`. So `match` gets a form for whole names, `=Code`, as `layouts` had it already. `config::fits` is the rule, and everything uses it: odial for a window, and the settings window for the mark "Added", the names in the list of apps and the ready-made menus. It compares the class, the file name with or without `.exe`, and the application id, which `describe` puts behind the name of the program.

The window saves this form for what it finds in the Start menu, for example `match = ["=firefox"]`. Only a name that has lost a version stays without it: `gimp` has to fit `gimp-3.2.exe`, too. On Linux nothing changes, because a class there often is a part of another one that belongs to the same program. A pattern without `=` works as before, so do all existing files.

What this costs: a program whose windows belong to another file of its folder, such as `tool.exe` with `toolui.exe`, was found by chance before and is not any more. The README says what to do then: hold the centre of the dial in that program, and the settings add it with the right name.

COM needs a thread with a single-threaded apartment, so this runs on its own, started before the window. The window waits for it for up to 500 ms, together with the menu from odial. If it comes later, `Message::Programs` replaces the list. Names in the list of apps then change from the pattern to the name.

### 6. Shortcuts on Windows

Presets and layouts keep one table with a branch where the systems differ.

| Function | Windows | Source |
|---|---|---|
| "Undo and redo" in the list | Ctrl + Y | Usual in Windows |
| Audacity 3 | Only Ctrl + Y | `src/menus/EditMenus.cpp` |
| Audacity 4 | Only Ctrl + Shift + Z. Its program is `Audacity4.exe`, so it has an entry of its own | `src/app/configs/data/shortcuts.json`, `src/app/CMakeLists.txt` |
| Shotcut | Only Ctrl + Y | `src/mainwindow.cpp` |
| FreeCAD | Ctrl + Y, the first one that Qt has for `QKeySequence::Redo` on Windows | `src/Gui/CommandDoc.cpp`, `qplatformtheme.cpp` in Qt |
| GIMP | Ctrl + Y, as on Linux | `app/actions/edit-actions.c` |
| Inkscape, LibreOffice, MuseScore | Both, so Ctrl + Y | `share/keys/inkscape.xml`, `Accelerators.xcu`, Qt's standard keys |
| Blender, Krita, Kdenlive | Ctrl + Shift + Z | `blender_default.py`, `kritamenu.action`, `kstandardshortcut.cpp` in KConfig |

Every other function of `layouts` has the same shortcut on Windows. Checked on 2026-12-26 against the newest sources: Firefox and Thunderbird (`browser-sets`, `ShortcutUtils`, `mainKeySet`), Chrome (`accelerator_table.cc` and its help for Windows), LibreOffice, Shotcut, Blender, GIMP, Krita, Inkscape, FreeCAD, Audacity, MuseScore, VLC (`libvlc-module.c`), mpv (`input.conf`), Okular and VS Code. For **Cuts** in Kdenlive only lists of shortcuts by others were found, which agree. None of it was tried in the programs on Windows yet, see task 3.5.

Names: `chrome.exe` needs the entry `=chrome` in `layouts`. It must be the whole class, because websites that Chrome installed have the id `Chrome._crx_…`. All others are found by the names that are there already.

### 7. Recording keys

`keys::name` asks the platform for keys without a name. On Linux that is the number of Xkb, on Windows stage 2's table with the scan code. winit already names most keys; those left are such as sleep (`0xE05F`).

Windows carries out many shortcuts with the Windows key itself. The window then sees only the first keys, and either loses the focus or gets a release that looks like the end. So on Windows:

- A recording that consists only of modifiers and has a Windows key is not taken.
- The same if the focus is lost while a Windows key is held.
- The same if PrtScn is released without having been pressed. That is all that Windows shows of it, and it may open its Snipping Tool.

In all three cases the recording ends, the old shortcut stays, and the bar says: "Windows keeps this shortcut for itself. Write it into the file, as the README shows."

A low-level keyboard hook during the recording would get all of these keys, but virus scanners distrust it. The owner has decided against it: it works as in the app of ASUS, which only records what it sees. The window says what to do instead, and has no button for it.

### 8. The order of the windows

The settings window sets its place in the order through `window::run` and `SetWindowPos`, always with `SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE`:

- **Focused, or opened as the active one:** `HWND_TOPMOST`. It is then above the dial, which is topmost, too.
- **Unfocused:** below the active window, or below the main window that it belongs to (`GA_ROOTOWNER`) if it is a dialog. Otherwise the settings would come between the two. That takes "topmost" away and lets the new window cover it. If there is no such window or it is topmost itself, such as Alt + Tab: `HWND_NOTOPMOST`.
- **After a click on the empty desktop** the same, because that is a window as well, behind all others: `GetShellWindow()`, or one with the class `WorkerW` or `Progman` of the same program.

When it opens, it is also moved into the free part of its screen (`rcWork`), and made smaller if it has no room there. Windows places a new window without looking where it ends. At 250 % on the PX13, **Save** could be behind the taskbar.

iced's own `set_level` is not enough: `HWND_NOTOPMOST` puts the window above all ordinary ones, also above the one that the user has just activated.

The dial makes itself topmost each time it appears, and would then cover an active settings window. So after that, if `GetForegroundWindow()` is the settings window, the display puts that one on top again with `HWND_TOPMOST` and `SWP_ASYNCWINDOWPOS`. If the user changes to another window in the same moment, the settings can stay on top until they are used the next time.

`odial::windows::settings` finds the window, for the display and for raising: `find()` goes through `EnumWindows` from front to back and takes the first that is visible, has no owner, and whose program (`QueryFullProcessImageNameW`) is `odial-settings.exe` beside the own program, without case. A minimised window is visible for Windows. A helper window of winit is visible, too, but a tool window, so these are left out. It draws nothing, so it may be in `odial`.

### 9. Opening and raising with a click on the dial

`Opener` in the display opens the window or starts `odial-settings --raise`, as on Linux. Two things differ on Windows:

- **The lock.** On Linux, the new window gets the locked file as its input and so counts as open at once. On Windows that does not work, see above: odial would let the dial hide while the window is still starting. So the display keeps its lock until the window ends. A thread waits for that and then drops the lock. `is_open` asks whether the thread has finished, and then the file as before. Both ways are in `platform::started`.
- **The right to come to the front.** Windows only gives it to the program that got the last input, which is the display with its click. It passes it on with `AllowSetForegroundWindow` before it starts the program, and to all programs until the next click or key (`ASFW_ANY`): for the new program alone, Windows answers "The parameter is incorrect", because that has no window yet. It was not certain that the display has it, because its window takes no focus. `settings-by-holding-on-windows` has made that harmless: if Windows refuses, the settings program sends an empty mouse event and asks again. If Windows still refuses, the button in the taskbar flashes, which is what Windows does by itself.

The program is `odial-settings.exe` beside the display. It is not looked for in `PATH`, as on Linux: all programs of odial are in one folder here.

`File::create` of a locked file works, and shared locks by several programs too. `is_settings_open` unlocks before it closes: Windows gives a lock back some time after closing, not at once.

`odial-settings --raise` on Windows:

1. Ask odial with `is_active`. If it does not answer, go on.
2. `find()`. `ShowWindowAsync(SW_RESTORE)` if it is minimised, which keeps it maximised if it was. Then `SetForegroundWindow`.
3. Look for up to a second whether it is in front, and try again meanwhile. If not, log it and end with status 1.
4. If the window was not the active one before, `recall`, as on Linux.

### 10. One window from the Start menu

A second start from the Start menu must not trust the lock: while a click on the dial is opening a window, the display holds it for that window. So the window has the mutex `Local\odial-settings`, which exists as long as the window does. `ODIAL_PIPES` takes the place of `odial` in its name, so that tests do not meet a window in use.

A start without `--config` creates it. If it is new, the window opens. If it exists, this start raises the other window as in decision 9, but without `recall`, because nobody has clicked on the dial, and ends. The other window may still be starting or just ending, so both steps are repeated every 50 ms for up to five seconds.

If the window closes while this start tries to raise it, this start opens its own. "Access is denied" for the mutex means that it exists, for example if the first program was started as administrator.

A start with `--config` opens a window of its own, as on Linux, because it is about another file. So that it is not taken for the usual one, that one marks itself with a property of its window (`SetPropW`). A second start only looks for the mark. `--raise` prefers it, and takes any other window if there is none.

### 11. Saving

`service::apply` on Windows does what `systemctl` does on Linux:

1. `link::reload`. If it reached odial and the display, done.
2. Otherwise `supervisor::launch`. A running session starts what has ended for good, so this is also right if only the display is missing.
3. Try to reach odial for up to five seconds. If that fails: "odial does not start. The reason is in the log, in `%LOCALAPPDATA%\odial`."

The result is `Ok(true)` or an error, so `Message::Applied` and the texts stay. odial then runs also for a user who has switched off its start at sign-in, but only until they sign out.

`file` works unchanged. A file with the line ends of Windows is read and saved like any other.

### 12. The notice about ASUS

At the start and with every `Focused`, the window asks `windows::asus`. On Linux there is no such question. `Message::InTheWay(Option<String>)` has the reason, if there is one. The view shows them in a bar below the tabs, on both pages and also in the search, because the line beside **Save** is replaced by other news:

> odial does not react, because the dial of ASUS is on. To use odial, open **Services** in Windows as administrator, stop "ASUS Dial Service", and set it to Disabled.

It is called `ASUSDialService` inside, but **Services** lists it under this name. `AsusDialPadService` must stay on, see `follow-windows-desktop`, decision 6.

If Windows refuses the answer, stage 3 counts that as in the way, too. The bar then says so instead. The installer offers to do this as well, see `install-on-windows`. The text does not say so, because it has to be right for an odial without the installer, too.

While the driver of ASUS switches the dial, the setting `idle_timeout` has no effect. The page of the dial does not show it, so the window has nothing to say about that.

Asking each time the window becomes active needs no timer, and that is when the user comes back from **Services**.

## Risks / Trade-offs

- [Rules for the Start menu miss a program: its window belongs to another file, as with Git Bash] → Its menu never applies. The user can hold the centre of the dial in it, and the settings then add the right name. New hosts and helpers are added to the list.
- [Reading the Start menu takes longer after the computer has just started] → The window opens anyway, and names come later. Task 3.7 tries it.
- [The window flashes white before its first picture in dark mode: iced shows it, and draws after that] → Its surface was dark from the start, see above. Task 1.6 looks with eyes. If it does flash: open it with `visible: false`, hide it from the user with `DWMWA_CLOAK` in `window::run`, show it with `set_mode`, and take the cloak away after the first frame. A window that is only hidden would never draw that frame. This way is not tried yet.
- [Two starts at the same moment] → The mutex decides, and only one opens a window.
- [A program that runs as administrator is in front] → Windows lets no ordinary program come before it. The button in the taskbar flashes.
- [The colours of WinUI change with a new Windows] → They are copied as numbers, and stay as they are until someone changes them.

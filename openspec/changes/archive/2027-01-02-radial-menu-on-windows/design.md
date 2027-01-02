# Design

## Context

`Dial` decides when a wheel opens, points and closes, and both systems get the same `Effect::Wheel`. Only the output differs. On Linux, `Grips` in `src/linux/wheel.rs` sends events of virtual devices, and the kernel removes these when odial dies. Windows has no such devices: a program sends events with `SendInput`, and nobody takes a key back if the program dies.

Tried on the ProArt PX13 with Windows 11 on 1 January 2027, with small programs outside of odial. The acceleration was on, as Windows comes:

| Question | Answer |
|---|---|
| What does a movement of 120 become? | In 10 steps of 12, the cursor went 330 pixels; in one step, 754 |
| What do games get that read raw input? | Exactly what was sent |
| Can the cursor be put at an exact pixel with an absolute event? | Yes, if the place on the axis is rounded up. 60 of 60 places were right, and 16 of 60 if it is rounded to the nearest |
| Does odial's hook keep a movement from raw input? | No. The cursor stays, but raw input still gets it |
| Does a controller from `InputInjector.InitializeGamepadInjection` reach games? | No. Every call succeeds, but neither XInput nor `Windows.Gaming.Input` nor the list of raw devices has one, not even after 5 s |

## Goals / Non-Goals

**Goals:** the same behaviour as on KDE Plasma, with the same settings.

**Non-Goals:** installing a driver, and changing settings of Windows.

## Decisions

### 1. What both systems share

`src/wheel.rs` gets the direction, the steps of the mouse, the loop that moves it, and the times. `src/linux/wheel.rs` uses it instead of its own. The events and the order of devices stay separate: sharing them would need a layer for what only one system has.

`src/windows/wheel.rs` has `Grips` with the same calls as on Linux. It asks Windows through the trait `Desk`: send events, say where the window and the cursor are, whether a key is down, and whether the active window takes input. The tests have a desk of their own, so they send nothing.

### 2. Cursor

Each time the finger moves, odial asks Windows for the active window and puts the cursor at the place with an absolute event for all screens. That takes some microseconds, so nothing has to be followed, and it is right also if the window moves. The middle is that of the window without its frame, because games draw there.

`reach` is for a screen with a scale of 100 %. At 250 %, as on this laptop, 150 pixels would be close to the middle of the menu. odial does not tell Windows that it knows about scales, and then gets made-up sizes. So the thread says so while it asks (`SetThreadDpiAwarenessContext`). The manifest stays as it is, because it is also that of the two programs with windows.

The first place of a touch is sent with one pixel beside it before, as on Linux. Otherwise the cursor would not move at all if it is there from the last time, and a game that waits for a movement would pick nothing.

### 3. Mouse: two ways

An accelerated movement ends somewhere else each time, and the acceleration can only be switched off for all mice, which would also stay so if odial dies. But only the visible cursor is accelerated. So odial looks at the first movement of a touch whether the active program shows the cursor (`GetCursorInfo`):

- **It is there:** the menu is at the cursor. odial puts it at exact places around where it was. `reach` grows with the scale. Going back is exact too, also from the edge of the screen.
- **It is hidden:** a game reads the movements themselves. odial sends these, and they arrive as they are.

Both use the steps of Linux, 8 ms apart. Windows only looks at the clock every 16 ms, which would double the time, measured with 0.3 s to the other side. So a step is as long as the time since the last one says. Programs hide the cursor by counting it down or by setting none, so both count as hidden. A cursor that Windows hides because of a touch screen counts as there.

Not chosen: a setting for it, because nobody could know the answer; and correcting the way by looking where the cursor is, because games put it back to the middle themselves.

### 4. Letting go

Windows drops what odial sends, without an error, while a program with more rights is in front. Its token says so, and every program of the same user may read that. Programs of Windows itself and of other users refuse, and while the screen is dark for a prompt, there is no window to ask. So the answer is yes, no or unknown:

| In front at the lift | What odial does |
|---|---|
| Takes input | Releases the button once |
| Takes none, or `SendInput` fails | Releases it every 250 ms until it was taken |
| Unknown | Releases it once. As soon as the answer is known, it asks Windows whether the button is down, and only then releases it again |

The last row matters for a game with protection, which probably got the release: another one later could open a menu of the next program, such as with the right mouse button.

Another program can have another keyboard layout, in which the same key has another name. So odial asks for the names in all layouts of the user.

At the end, also after a panic, `Grips` releases what is held. If odial is killed, `odial --session` starts it again after 3 s. Then, and at every start, `offer` releases each button of a wheel in the configuration that is down. It could be held by the user at just that moment. They would have to press it again, which is better than a button that stays down.

A wheel also closes when another program comes to the front whose functions are the same. The button was for the program before. A new title does not count, because games show news there. This is in `daemon`, so Linux gets it too.

### 5. What does nothing

A wheel with a button or a stick of a controller while ViGEmBus is not installed, and one with a key that Windows cannot hold: those for the brightness are no keys there. `offer` names them once. `Grips` ignores them completely, because pressing the button without pointing would pick something by chance. The same holds while the controller is still being added.

### 6. Controller: a driver that the user installs

What there is in January 2027:

| Way | Why not, or why |
|---|---|
| `InputInjector` of Windows | No game sees it, see above |
| A driver of odial | Microsoft has to sign it, and it runs in the kernel |
| ViGEmBus | **Chosen.** Free and signed, and games take its controller for a real Xbox 360 one. Its author has ended the project in 2023, so there will be no fixes. Version 1.22.0 is the last one |
| Virtual HID Driver of LizardByte | Costs money for controllers |
| usbip-win2 with a controller made by odial, as VIIPER does | Maintained, but needs a driver as well, and odial would have to speak USB |

odial does not bring ViGEmBus, does not install it and does not ask for it unless a wheel needs a controller. Whoever wants none of it uses a key and the cursor.

`src/windows/gamepad.rs` finds the driver by its interface and talks to it with `DeviceIoControl`, as its public headers describe (MIT license; no code is taken from there). So no crate is needed. Adding a controller can take a while, so a thread of its own does all of it, and gets the state of the controller for each change. It is told to remove the controller by the end of the channel. If odial is killed, Windows closes its handle, and the driver removes the controller with it.

The driver takes a change only if Windows has asked for the next one, and drops it otherwise. So each change is sent again until it was taken, in order, because a game has to see a button go up before the stick goes back. The driver waits only one second for a new controller, and the first one can take longer, so odial asks again. After 30 s it gives up, removes the controller and writes that into the log. The next configuration, or the return of the user, tries it again.

`Grips` keeps the state of buttons, triggers and sticks, and `Desk` passes it on. The stick goes back 60 ms after the button, as on Linux.

odial looks for the driver whenever it takes a configuration or its user comes to the screen. A notice from Windows about a new driver would be one more thing to follow for something that happens once.

### 7. Settings window

`HAS_WHEELS` goes, and both systems offer the same. On Windows, a note says that a controller needs the driver, as long as one is chosen. It does not say whether it is installed, because that would change what the same page says from computer to computer, and the README explains it. The mouse buttons 6 to 8 are left out there, unless the function has one already: Windows has five.

## Risks / Trade-offs

- [In games with raw input, the movement of the finger itself also reaches the game, because the hook does not stop it] → It is small beside `reach` and ends where it began when the finger goes around. To be tried in a game; if it disturbs, `cursor` or a shorter way on the ring help.
- [A game hides the cursor but reads its place instead of raw input] → It gets accelerated movements. The direction is right, the distance is not. Most games have a switch for raw input.
- [A game shows a transparent cursor instead of hiding it] → It counts as visible, and the game gets exact places. Raw input then has large numbers, which most games ignore. To be tried if one behaves strangely.
- [odial is killed while it holds the button of a radial menu that was only tried in the settings and not saved] → The configuration file does not have it, so the button stays down until the user presses it.
- [Setup ends odial while a release is still waiting, and then removes it] → The same. Waiting would not help, because Setup itself is in front.
- [Protection against cheating sees that events come from a program] → As on Linux, the README says that it is for playing alone.
- [Nobody maintains ViGEmBus, and a later Windows can refuse it] → Only controllers depend on it. The part that knows it is one file, so another driver can take its place.
- [The controller was not tried with the real driver, which needs an administrator to install] → What odial sends is checked against the headers byte by byte. The owner tries it, see the tasks.
- [Alt or Win alone as the button opens a menu of Windows when it is released] → The same happens with the real key.

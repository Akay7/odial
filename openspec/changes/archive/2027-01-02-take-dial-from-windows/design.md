# Design

## Context

Seen on the PX13 (Windows 11 26H2, build 26300, ordinary user, 2027-01-02), with the owner's finger, a program that reads raw input, and the log of odial:

| Question | Answer |
|---|---|
| Who scrolls? | Windows. The scroll events are not marked as injected and have no device, and odial's log has no step at these times |
| Where does Windows get it from? | `HID\ASUS2020&COL01`, page 0x01, usage 0x0E: a "system multi-axis controller", as the Surface Dial is one. It reports about one turn of ±32 for 10 degrees, and a press |
| When does it report? | While a finger turns on the dial, and for a press as long as the centre is held. A tap comes 1 to 5 ms **after** the finger has left |
| What does Windows do? | Turning scrolls the window under the pointer. Holding opens a menu with Volume, Scroll and Undo |
| Is there a switch in the driver of ASUS? | None that its setup file names |
| Can a program without rights take it while another one is active? | Yes, with `RadialController`: 34 turns and a hold came to the trial, and Windows did nothing |
| Are touches beside the ring reported too? | Yes, if they begin just outside of it. odial ignores those. Windows scrolled 139 times with 113 such turns, and its menu came |
| For how long? | Until another window comes to the front. Sometimes `ControlLost` tells, 40 to 50 ms later, sometimes nothing does |
| And then? | Asking again with the same object worked twice and failed in 6 of 8 tries. A **new object** each time worked in all 8, after 14 to 38 ms |

Why nobody saw this before is not certain. As long as the programs of ASUS ran, they probably had the dial. Setup ends them.

## Goals / Non-Goals

**Goals:** one reaction to each touch, without an administrator and without a setting that stays.

**Non-Goals:** using these reports in odial, which reads the fingers itself. Switching the device off. Leaving the dial to Windows in some apps, which could come later as a setting.

## Decisions

### 1. `RadialController`, a new one each time

`windows::radial` has a thread with a window (`MessageThread`, top level) and COM for one thread. Each time it makes a `RadialController` for that window, makes it the one for the whole program (`SetAppController`, `SetIsAppControllerEnabled`), and has the menu suppressed with it as the active one. That is what worked in the trial; the documentation does not say what of it counts in the background. Dropping it undoes all of it. The old one goes before the new one comes, because giving back is for the whole program.

Alternatives: switching the device `ASUS2020` off needs an administrator, would belong into Setup, and an update could undo it. Stopping the scroll events in the mouse hook would not stop the menu, and would also stop other mice.

### 2. When: as long as odial's dial is on

`Effect::Switch` says that. It is also given when odial pauses, for example because the screen is locked or the program of ASUS runs, so that one gets the dial then. `main` passes it on to `Desktop::dial`, which nobody on Linux listens to.

The first version only took the dial during a touch on odial's dial and for half a second after it. That worked for these touches. But the driver also reports touches that begin just beside the ring, where odial does nothing, so Windows scrolled and showed its menu. Moving the pointer there is enough for that.

- **The dial goes on:** take it. **It goes off:** give it back at once.
- **Another window comes to the front:** take it again after 100 ms (`SETTLE`), because Windows decides 40 to 50 ms after the change. Further changes do not put that off, and the dial is taken once more 100 ms after the last one, which Windows may decide about after the first time.
- **New titles do not count.** Some programs have many per second, and each time the dial is taken, Windows has it for 10 to 40 ms. So the news do not come from `window::follow`, which also joins windows that look the same, but from a `Computer` of its own. That tells of each window that comes to the front, and of the lock screen.
- **A finger lands on odial's dial:** take it again, in case Windows has given it away without any news. The first turn came 100 to 300 ms after that, so this is soon enough.
- **Each time, `presence::standing` is asked first.** The window that comes to the front can be the lock screen, before odial knows. If odial may not act, it gives the dial back instead, and asks again after a second as long as its own dial is on.
- **The computer wakes up:** the same as with another window, because nobody has tried who has the dial then. Windows tells the window of the thread. Usually the lock picture comes, and the dial goes off and on, but not always: on 2026-12-27 it did not after three minutes of sleep.
- **Only while `asus::switch` has a value**, so while that driver switches the dial. It can come and go while the dial stays on.

What to do when is decided by a pure `Plan`, which gets the time.

### 3. Errors

If Windows refuses, the log says so once for the same reason and not with each touch. That giving back fails is told once. The dial works all the same.

## Risks / Trade-offs

- [A real Surface Dial is probably silent too while odial's dial is on] → The README says so. Who has both can swipe odial's dial off. A setting can come if somebody needs it.
- [After odial has given the dial back, Windows may not react to it before another window comes to the front] → Seen twice, with 29 and 55 turns that did nothing. It only matters for a real Surface Dial.
- [After another window has come to the front, Windows has the dial for up to about 150 ms] → Only a finger that turns just then makes it scroll. Taking it earlier is of no use, because Windows then decides anew. At one turn per second, that is five reports at most.
- [The settings window comes to the front while the finger still holds the centre] → The same, with a dial that is pressed. Tried: the menu of Windows does not open.
- [Taking the dial fails once] → Windows has it until the next touch or window. It never failed so far, and the log would say so.
- [A tap that is shorter than about 40 ms] → Windows can get it, because each touch takes the dial anew. Of 125 recorded touches, the shortest took 40 ms and the next one 62 ms.
- [A program that runs as administrator is in front] → odial gets no touches there. To be tried whether Windows still reacts to the dial.
- [odial hangs during a touch] → Windows gets the dial back when odial ends. Unlike the pointer, nobody depends on it meanwhile, so there is no time limit.
- [An app with support for the Surface Dial is in front] → It should not notice the dial of the touchpad. Not tried, for lack of one.
- [Windows changes what programs in the background may do] → The dial still works, and then the switch in Setup remains.
- [The tests cannot show that Windows gives the dial] → They use a pretend one. The real one is tried by hand, and taking it from whoever runs the tests would not be harmless.

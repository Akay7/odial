# Design

## Context

`only::show_new` gets the new window when `iced` says that it is open. That is after it was shown: on GitHub, 90 to 250 ms after it had come to the front. Until now it only asked whether the window is in front at that moment.

## Decision: ask Windows whether it has been in front

A thread follows `EVENT_SYSTEM_FOREGROUND` from before the window opens. After each one, it looks for about 100 ms which window is in front, and notes if that one belongs to this program. `show_new` stops as soon as that has happened. The thread has nothing else to do, so it knows long before the window is drawn.

The look is needed. Windows also sends this event for a window that it keeps behind, at once, while the other window stays in front all the time. A first version went by the event alone, and left the settings behind the other window in the second test below. A touch on the dial would have had the same effect. One look is not enough: while the user changes windows, there is none in front for a moment.

Not chosen:

- **The message `Focused` of `iced`.** It came before the window was reported as open in 223 of 224 cases, so not always.
- **Comparing with the window that was in front before.** It cannot tell a window that never came to the front from one that the user has left again for the window before.
- **Only waiting longer in the test.** It would hide the fault.

If Windows does not tell about its windows, the log says so, and the window raises itself as before.

## Tests

They need the focus, so they run on GitHub, see AGENTS.md.

- The test that failed now waits until the second window is in front, raises the first one, and looks for 1.5 seconds whether that one stays in front. A new window tries to come to the front for at most a second, so the fault shows every time and not only if the computer is slow.
- A new one is for the opposite: a window of the test is in front, and `LockSetForegroundWindow` makes Windows refuse all others, as after a touch on the dial. The settings have to come to the front nevertheless.

The other tests were found by the review, and by repeating all tests on GitHub's computers while these had other work to do. Where possible, they do not measure time any more, but wait for what has to happen. Where the time itself is tested, a slow computer can only make it longer, the test tries again, or there is at least one second left.

How often the display gets a message is measured with a clock that Tokio only moves on when nobody has anything to do. A first version measured it with the real one and tried several times. With twice as many busy programs as processors that failed every time, because each pause takes three times as long there. The simulated clock does not notice when odial itself is slow, so another test looks with the real one whether a value of Windows is shown quickly at least now and then.

odial gives a command half a second to print its value. On such a computer, that is not always enough for `cmd` to start. The limit is right for the dial, which waits for the value. So `display::feed_within` lets the tests set another one, and one test uses the usual one.

The tests were seen failing with code that was broken on purpose, with these exceptions: the step in `program.rs` that starts the program while the window closes, those in `asus.rs` and `pipe.rs`, which only leave more time now, and the one for Linux in `display.rs`.

One test looks at the dial on the real screen. It is skipped if everything there stays black, because Windows switches the screen off after a while without locking it.

On GitHub's computers, the first window took between 4 and 18 seconds with twice as many busy programs as processors, and later ones about 2. What the threads did meanwhile showed why: `iced` reads all fonts before the first text, and they were not in memory yet. So whatever waits for a program or a window now does so for up to a minute.

What needs several tries can miss a fault that only shows now and then. That is the price for not failing by chance.

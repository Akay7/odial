# Design

## Context

`window::follow` has a thread that looks at the active window when Windows tells of a change. The thread of `TouchReader` passes touches to the daemon, which gets the active window from a `watch` channel.

## Decisions

### 1. Look when a finger lands

Only then does the menu matter: until the finger lifts, the user looks at the touchpad and not for another window. Looking all the time, with a timer, would wake a laptop that nobody uses, and would still be late by up to its period.

### 2. Before the touch is passed on

The start of a touch can already open a wheel or use a button. So a look that only begins with it would be too late. The thread of the touchpad posts the message `LOOK` to the other one, and passes the touch on when that says that it has looked.

It waits at most 50 ms, so that a slow Windows or program cannot stop the dial. A menu that only comes after that ends the touch, as every change of the menu during a touch did before, and the next touch has it. In the usual case the window is the same, and the answer takes less than a millisecond, because nothing is asked but which window it is.

Sending the message instead would be simpler, but does not work: while the other thread finds out about a window, Windows can let a message through. The thread then answers at once and looks later, so the touch would overtake it. Asking again and again until it has time only makes its queue longer. So it counts what it has done, and the thread of the touchpad waits for its number.

### 3. The news comes before the touch

The daemon waits for touches and for windows at the same time, and takes one of them by chance if both are there. So it uses what is known about the window before it handles touches. That is a rule for both systems, and needs no new trait.

### 4. How the two threads find each other

`devices.start` gets the `Desktop`, as `output.follow` does already. Linux does not use it: KWin has not been seen to leave anything out. `cargo test` covers both ends, but not that `devices.start` connects them, because that needs a touchpad. The test of the programs in `tests/windows-touchpad` does, which fails without it.

## Risks / Trade-offs

- The dial on the screen can show the old menu until the next touch, if it is open while Windows leaves something out. The touch then corrects it.
- The cause inside Windows is not known, and whether Windows 11 on a laptop does the same has not been tried. Looking is right in any case.

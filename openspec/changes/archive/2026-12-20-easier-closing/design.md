# Design

## Context

`Dial` knows whether the dial is open on the screen (`shown`), and forgets the selection and the open function when it closes.

## Goals / Non-Goals

**Goals:** the picture goes away by itself, without losing what the user was doing.

**Non-Goals:** telling odial about the mouse on the on-screen dial. If it hides while the user drags it, the display already copes with that.

## Decisions

- **Only touches of the dial count as use.** Touches elsewhere move the pointer. If they counted, the picture would stay for as long as the user works with the touchpad, which is when it is in the way. The idle switch-off keeps counting every touch.
- **Hiding is decided in `Dial`, not in `odial-display`.** The next press of the centre depends on whether the picture is there.
- **A hidden dial keeps an open function, but not a highlight.** The user opened the function on purpose and may turn on. A forgotten highlight could start a program by surprise.
- **The first press of the centre on a hidden dial only shows it,** as with a closed one. Nothing happens that the user cannot see coming.
- **A single function with both rotation and a press action stays as it is.** Turning must work right away, so there is nothing to highlight.

## Risks / Trade-offs

- There are 5 seconds to reach the picture with the mouse, and a click or drag at the very end of them is cut off. → A touch of the dial brings it back, and the time can be changed.
- Repeating a press action needs a new touch of the ring. → Closing is the more common wish; repeated actions fit rotation better.

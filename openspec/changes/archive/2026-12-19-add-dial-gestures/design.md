# Design

## Context

`touch` supplies Down, Move, Up and Cancel. The Python loop mixes these decisions with device, desktop and socket calls; see proposal.md for what changes.

## Goals / Non-Goals

**Goals:** every decision can be tested without hardware or waiting.

**Non-Goals:** performing effects; modifier keys.

## Decisions

- **Touches and time in, a list of effects out.** The caller passes `Instant`s and asks for the next `deadline()`, so one timer in the daemon replaces polling threads. Alternative: callbacks or traits for outputs, which need mocks in every test.
- **One enum describes what the current touch is for.** Impossible combinations of the Python flags cannot be expressed.
- **Feedback carries the whole view** (selected and active function), so the display never has to reconstruct state.

## Risks / Trade-offs

- [Angles near the centre are noisy] → A movement counts only if its straight path stays clear of the centre.
- [Fingers wobble over the edge of the button] → A press tolerates 15 % beyond the edge, and a turning finger is over the button only 15 % inside it. The numbers need a try on hardware.
- [The dial holds the pointer from the first touch, before a second finger can show that it was a scroll] → Cancel releases it at once. The dial is only on when the user switched it on.

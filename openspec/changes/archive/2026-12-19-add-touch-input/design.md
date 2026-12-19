# Design

## Context

The kernel marks an overflow with `SYN_DROPPED`; the reader must then ask the device for its state.

## Goals / Non-Goals

**Goals:** a missed lift never leaves the pointer held or the dial turning.

**Non-Goals:** tracking several fingers.

## Decisions

- **Read raw events and resync here.** `evdev`'s `EventStream` hides `SYN_DROPPED` and loses the state differences when its queue is empty at that moment, so a lost lift stayed lost. The tracker reports `lost_events()` and the reader answers with `resync()`.
- **Use `ABS_X`/`ABS_Y`**, the kernel's single-finger position, instead of following slots. A new tracking id during a touch shows that another finger took over.

## Risks / Trade-offs

- [A touch is lost together with the dropped events] → Safer than guessing; the user touches again.

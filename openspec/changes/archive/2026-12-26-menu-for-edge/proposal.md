# Proposal

## Why

Microsoft Edge is on every computer with Windows 11, and it is also available for Linux. Its shortcuts are those of Chrome, but only Chrome and Chromium get a ready-made menu. The owner wants it for Edge, too.

## What Changes

- Edge gets the ready-made menu of Chrome and Chromium on both systems: Scroll, Switch tab, Zoom and Volume.
- Websites that Edge has installed as programs do not get it, as with Chrome.

Different from the Python driver on purpose: it has no menus for single programs.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settings-window`: Edge in the list of programs with a layout, which becomes a requirement of its own.

## Impact

One entry in `settings/src/layouts.rs`, the README and docs/features.md.

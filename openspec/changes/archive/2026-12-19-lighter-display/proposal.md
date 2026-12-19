# Proposal

## Why

`odial-display` always runs and keeps about 36 MB of memory, 31 of them for a list of all fonts of the system (2595 on the owner's computer). It draws with one. At the start it even needed 490 MB for a moment. The owner wants less than 10 MB.

## What Changes

- The display asks fontconfig (`fc-match`) for the one font it needs, and for another one only when a character is missing in it. It checks that a font really has a shape for the character: some claim characters that they cannot draw.
- Only where `fc-match` is missing, it looks at all fonts as before.

The pictures stay the same, apart from the font that is chosen for other scripts.

## Capabilities

### New Capabilities

### Modified Capabilities

- `on-screen-dial`: how much memory it may use.

## Impact

New module `fonts` in `display/`. `memmap2` and `skrifa`, which were already dependencies of `resvg`, are now used directly.

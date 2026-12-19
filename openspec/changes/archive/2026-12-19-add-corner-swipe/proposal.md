# Proposal

## Why

On Windows, ASUS opens the dial with a swipe from the marked corner of the touchpad towards its centre. That is quicker than holding the corner icon for a second, and the owner expects it.

## What Changes

- A swipe that starts on the corner icon and goes towards the centre of the touchpad switches the dial on, and the same swipe switches it off. Holding the icon still works.
- It has to cover a fifth of the way to the centre within a second, at no more than 30 degrees from that direction, and clearly downwards: the centre is not far below the horizontal, and the pointer is often moved along the top. So short slips, slides along the edges and slow movements do nothing.
- The setting `swipe = false` switches the gesture off.

Different from the Python driver on purpose: it has a swipe only as a separate, experimental action in some layouts, while here it always switches the dial.

The pointer moves along during the swipe, because odial cannot know earlier that it is one.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dial-gestures`: a second way to switch the dial.
- `configuration`: the setting `swipe`.

## Impact

`dial`, `touchpad` (reports the height too) and `config`. No new dependencies.

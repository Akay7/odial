# Design

## Context

The owner showed a picture of the dial that ASUS draws on Windows, and wants something similar but not the same. What can be seen in it:

- A ring around a large centre, whose radius is about two thirds of the whole.
- Eight equal parts, the first one starting at the top. The icons are thin white outlines in the middle of their parts.
- The parts have slightly different shades of dark navy: lighter at the top, darker towards the bottom. The two empty ones at the lower left are almost black. There are no lines between them.
- The selected part, at the left, is filled with a warm beige, and its icon is brown.
- The centre looks like a raised disc: a gradient from dark navy at the top to a lighter blue at the bottom, a thin lighter rim, and a soft shadow on the ring.
- The name of the function is in the middle of the centre, large and in the same beige.
- A small beige dot at the edge of the centre points to the selected part.

## Goals / Non-Goals

**Goals:** five styles in two sizes that show the same things; a dusk style with the depth and the warmth of that picture.

**Non-Goals:** colours that the user sets one by one; animations; styles for the light on the touchpad; a preview in the settings window, because the dial itself is beside it.

## Decisions

- **Dusk takes the idea, not the picture.** It has the raised centre, the shades and one warm colour. Its own are: a slate that leans to green instead of navy, amber instead of beige, thin gaps between the parts, and a short arc along the edge of the centre instead of the dot. Nothing of ASUS is copied, neither pictures nor exact colours.
- **A style is a set of values: colours, gradients, sizes and what is drawn.** One function draws all of them. `classic` gives exactly the picture of before, which a test compares.
- **The look has the size.** `place`, the clickable circle and the buffer ask it instead of using a constant. A remembered place is the same corner of the dial as before, and is moved inside if the larger size does not fit there.
- **The size is a setting of its own, not a style.** The owner tried it as a style and did not want the two mixed. Every style can be small. Its letters are a little larger in proportion, to stay readable.
- **Reading the KDE colour scheme moves from the settings window to the shared library,** as plain numbers without `iced`. Both programs then read it in the same way. `odial` itself does not use it.
- **Minimal has a label only behind the name,** as wide as the text. The owner found outlined letters busy on white; a whole disc in the centre would be there without a name, too, and no longer minimal.
- **Shadows are drawn as gradients, not with blur filters,** which take long and much memory in this drawing library.

## Risks / Trade-offs

- The dial is painted often while it turns. → It must take less than one frame at 60 Hz (16 ms). At three pixels per point the slowest are the menu of light and an open function in dusk, with about 8 ms; the open function in classic takes 3 ms. With two pixels per point, or in the compact size, it is about half. The display must stay below its 10 MB; the existing memory test runs with every style.
- A colour scheme can have colours with little contrast. → That is the user's own choice, and the rest of their desktop looks the same.
- What looks good cannot be tested. → The owner sees pictures of all styles before the change is archived.

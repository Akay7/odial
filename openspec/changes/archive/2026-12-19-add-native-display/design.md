# Design

## A program of its own

The display reads fonts and icon files, some of them named by the configuration, with large libraries. `odial` holds the touchpad and the virtual input device, so none of that belongs into it. As a crate of its own it also keeps those libraries out of `odial`.

## Drawing

The picture is written as an SVG and rendered with `resvg`. That handles shapes, text with system fonts and SVG icons in one way, and the picture is a pure function of the message, so it can be tested without a screen. The dial changes at most 20 times per second and is 236 points wide, so speed does not matter much.

Text goes into the SVG escaped. Icons are separate SVG documents, rendered on their own and only used as a shape that is filled with one colour. An icon that cannot be read, or draws nothing, is replaced by the function's title. Icons may not refer to other files: that could read a pipe that never ends.

## On the desktop

A surface of the layer-shell protocol in the top layer `overlay`, with an empty input region and without keyboard interactivity. It exists only while the dial is on. It is drawn at the scale of its output, rounded up to a whole number. Panels keep their place: the desktop puts the dial into the area that they leave free. Tests cannot cover this part without a desktop, so it is tried by hand.

## Messages

The messages are those of the Python project, except that the selection is a number instead of a title: shortened titles can be equal. The tricks for the Python program's small buffer are gone. Every message describes the whole picture, so the display can start or restart at any time. The display binds the socket and replaces one that an earlier run left behind, unless a display is still listening on it.

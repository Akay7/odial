# Design

## A sheet that does not move

The first version moved the overlay itself. The mouse is reported relative to the surface below it, so its position changed with every step of the dial. That made the dial fall behind a fast mouse, jump at the first step, and disappear for good when the remembered place was outside the screen, because the desktop then never told on which screen it was.

Now the overlay is an invisible sheet over the whole area that panels leave free. The desktop tells its size before anything is shown. The dial is a surface on the sheet (`wl_subsurface`), so dragging only moves it there, and the mouse is always measured on the sheet. Only the circle of the dial takes the mouse, so everything else reaches the windows below.

The sheet is one transparent pixel, stretched by the desktop (`wp_viewporter`), so it costs no memory.

## Places

They count from the corner of the sheet. The remembered place is limited to the sheet each time the dial appears, but not changed: after a larger screen is connected again, the dial is back where it was.

## Staying away from the settings window

The settings window becomes the active window, so odial may change to another menu and tell the display. That must not bring the dial back on top of the window. Messages therefore carry how often the dial has been touched. After a click the dial stays hidden until that number changes.

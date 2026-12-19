# Design

The input region of the surface is the circle of the dial, made of horizontal strips, because Wayland only knows rectangles.

`odial-settings` is started from the folder of `odial-display`, where both are installed, and otherwise looked up in `PATH`. Every settings window holds a lock on a file in the runtime directory. The display looks at it before it starts another one, because it does not remember the window after its own restart.

Saving in the settings restarts `odial-display`. By default systemd would then end everything that this service has started, also the settings window in which the user has just saved. `KillMode=process` limits that to the display itself, as `odial.service` does for commands.

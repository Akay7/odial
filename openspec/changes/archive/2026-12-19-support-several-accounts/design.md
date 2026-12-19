# Design

## Who is at the screen

logind's `seat0` has the property `ActiveSession` and announces changes; that session's `User` is compared with the user odial runs as. All sessions of that user count, so a session that is started by hand or over ssh still works for the user at the screen.

The connection goes to the fixed address `/run/dbus/system_bus_socket`. `zbus` would otherwise take the address from an environment variable, and any user could then answer in logind's place.

## Why inside odial

The kernel cannot take an open input device back from odial, and a check before opening would not notice a later switch of users. odial itself is trusted: it belongs to root, and other programs cannot change it or reach into it.

## Asking before acting

logind's announcement can come too late. A user may stop their own odial with a signal, wait until someone else sits at the screen, and let it go on: the touchpad then has touches ready before the announcement is read. So odial asks logind each time it is about to do something. The dial only does something a few times per second, so this costs little.

Touches carry the time at which they were made. Those older than a second were made while odial did not run, and are discarded as if the kernel had dropped them. The touchpad's present state is read instead.

One gap remains: odial can be stopped in the few microseconds between the answer and the key press. It would then press one key, caused by its own user's earlier touch, in the other user's session.

## Pausing

A connection that is lost, or an answer that does not come within two seconds, ends odial. systemd starts it again.

The dial shuts down as if odial stopped: the light goes off, the pointer is free. odial keeps reading the touchpad and drops what it reads, unlogged, so that nothing is left to be handled later.

The virtual input device is created when the user is at the screen for the first time, because it also shows up in the session of whoever sits there.

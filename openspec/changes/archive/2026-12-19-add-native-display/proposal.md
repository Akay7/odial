# Proposal

## Why

Without a picture the dial's menu cannot be used: turning only picks a function, and the user does not see it. The picture came from `dialpad_ui.py` of the Python project, which needs its own Python environment, has to be started by hand, loses its socket when `dialpad.py` ends, and can only serve one account on the computer.

## What Changes

- A new program, `odial-display`, draws the dial on the screen. It looks like `dialpad_ui.py`.
- It is an overlay: above other windows, without taking the focus or the mouse.
- It runs without any extra rights, as its own service that starts at login for every account.
- Its position on the screen can be configured.
- The socket moves to the user's runtime directory, so every account has its own.

Different from `dialpad_ui.py` on purpose:

- It is not a window, so it cannot be dragged. The position comes from the configuration.
- The progress ring starts at the top instead of on the right, and shows the dark ring behind it.
- Breaking: odial no longer sends to `/tmp/dialpad.sock`, so `dialpad_ui.py` does not work with it any more.

## Capabilities

### New Capabilities

- `on-screen-dial`: what the display shows, and how it behaves on the desktop.

### Modified Capabilities

- `display-feed`: the address of the socket.
- `configuration`: the position of the display.
- `installation`: the second program and its service.

## Impact

New crate `display/` in a workspace, with `smithay-client-toolkit` (Wayland) and `resvg` (drawing). The program `odial` gets no new dependencies. Needs a desktop with the layer-shell protocol, which KWin has. Without `XDG_RUNTIME_DIR`, odial now keeps its KWin script in `/run/user/<id>` instead of the directory for temporary files.

# Design

## Context

`radial-menu-on-windows`, decision 6, chose ViGEmBus for controllers and left it to the user to install it. That was never tried with the real driver.

## Decisions

### 1. No controller instead of another driver

| Way | Why not |
|---|---|
| ViGEmBus | Nobody maintains it, and the owner does not want it |
| VIIPER | Maintained, but works through USBIP, which needs the driver usbip-win2 on Windows. So two more things instead of one |
| Virtual HID Driver of LizardByte | Costs money for controllers |
| `InputInjector` of Windows | Needs no driver, but games do not see its controller |
| A driver of odial | Needs a signature of Microsoft and an administrator, and can crash the computer |

Most games with a radial menu also take a key and the cursor or the mouse.

### 2. The configuration stays the same

A wheel with a controller is still valid on Windows. Otherwise a file from Linux would be refused as a whole there. `wheel::does_nothing` says why it is not used, and `offer` names it once, as for keys that Windows cannot hold. Such a wheel is ignored completely: pressing its key without pointing would pick something by accident.

At the start, odial releases the buttons of wheels that are still down from a killed run. It leaves out the ones that do nothing, because it never held them, so they belong to the user.

### 3. The settings window only offers what works

`words::HAS_CONTROLLER` says whether there is one. Without it, the list leaves out the buttons of a controller, and the page the sticks, unless the wheel has one: the same rule as for the mouse buttons 6 to 8. Then the page and the list say that this only works on Linux. Hiding it would make a wheel look as if it worked.

## Risks

- [A game that only has a radial menu for controllers cannot be used on Windows] → Accepted by the owner. The part can come back from the history if Windows gets a way of its own.

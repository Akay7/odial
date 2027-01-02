# Design

## Context

odial reads the reports of the touchpad itself, and finds it by its name and its description. Windows only offers to simulate touch and pen, which odial does not see. So the tests need a device.

## Decisions

### 1. A driver of our own, in user mode

It sits below `MsHidUmdf.sys` of Windows, as Microsoft provides for such devices. It uses the same description as the tests on Linux, `tests/vm/inside/touchpad.hex`, and a test sends its reports through a pipe.

HIDMaestro can also make touchpads, but not with the name `ASCF1A03`, which odial looks for. The sample of Microsoft has a licence that does not fit GPL-2.0-or-later, so no code is copied from it. The 256 bytes in `certification.h` are data that Microsoft publishes for makers of touchpads to test with, and that Windows asks each touchpad for.

### 2. GitHub's computers instead of a virtual machine

They are virtual machines that are used once, and Windows is in test mode there, which GitHub checks for each new version. A certificate that is made for the run signs the driver. `install.ps1` refuses to run anywhere else, and if Windows is not in test mode.

They have Windows Server 2025, which has the same build as Windows 11 24H2. What only Windows 11 has cannot be tried there.

### 3. A workflow of its own

`release.yml` waits for `ci.yml`. A check that sometimes fails without a reason would stop releases, so this one stays outside until it has run for two weeks without a false alarm.

### 4. Another mouse comes from the touchpad

odial lets everything pass that a program simulates. So the tests use the mouse that the touchpad also has, which Windows treats like any other.

## Risks

- GitHub can change Windows or its settings. Then `install.ps1` or the first touch says so, and no test is reported as passed.

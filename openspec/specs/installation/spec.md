# installation Specification

## Purpose

Lets odial start with the desktop as an ordinary user, with access to exactly the devices it needs.

## Requirements

### Requirement: Device access
The udev rules SHALL give the user of the active local session access to the input and `hidraw` devices of every supported touchpad and to `/dev/uinput`. They SHALL NOT open other input devices, such as keyboards.

#### Scenario: Supported touchpad
- **WHEN** odial has a layout for a touchpad
- **THEN** the rules cover that touchpad's input and `hidraw` devices

#### Scenario: Keyboard
- **WHEN** a keyboard is connected
- **THEN** the rules do not match it

### Requirement: Service
The service SHALL start with the graphical session, SHALL stop odial before KWin, SHALL start odial again after a failure but not after one that only the user can fix, and SHALL leave applications that the dial started running.

#### Scenario: Configuration error
- **WHEN** odial ends with status 2
- **THEN** it is not started again

#### Scenario: Logout
- **WHEN** the user logs out during a dial touch
- **THEN** odial stops while KWin still runs, so that it can switch the touchpad on

#### Scenario: Touchpad lost
- **WHEN** odial ends because it lost a device
- **THEN** it is started again after a short delay

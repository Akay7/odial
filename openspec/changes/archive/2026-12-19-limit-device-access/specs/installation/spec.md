# Spec Delta

## MODIFIED Requirements

### Requirement: Device access
The udev rules SHALL give access to the input and `hidraw` devices of every supported touchpad and to `/dev/uinput` to the group `odial` only, and not to the user. They SHALL NOT open other input devices, such as keyboards. The installed program SHALL belong to root, SHALL NOT be writable by the user and SHALL be the only one that gets the group. Other accounts SHALL NOT be able to start it.

#### Scenario: Supported touchpad
- **WHEN** odial has a layout for a touchpad
- **THEN** the rules cover that touchpad's input and `hidraw` devices

#### Scenario: Another program of the user
- **WHEN** a program other than odial opens the touchpad or its `hidraw` device
- **THEN** the system denies it

#### Scenario: Keyboard
- **WHEN** a keyboard is connected
- **THEN** the rules do not match it

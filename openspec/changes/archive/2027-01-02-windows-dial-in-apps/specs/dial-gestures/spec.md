# dial-gestures Specification Delta

## ADDED Requirements

### Requirement: App with the dial of Windows
While the active app has `windows_dial = true` and the touchpad driver switches the dial, a touch of the dial SHALL only hold the pointer. It SHALL NOT select, run or press anything, use a held key or a radial menu, or open the settings, and the dial SHALL NOT be on the screen. If the driver does not switch the dial, the setting SHALL change nothing.

#### Scenario: Turning and pressing
- **WHEN** the user turns the ring and presses the centre in such an app
- **THEN** odial only keeps the pointer still

#### Scenario: Holding the centre
- **WHEN** the user holds the centre for a second in such an app
- **THEN** the settings of odial do not open

#### Scenario: Going there and back
- **WHEN** the dial is on the screen, the user goes to such an app and then to another one
- **THEN** the dial leaves the screen, and is there again with the menu of the other app

#### Scenario: During a touch
- **WHEN** such an app comes to the front while a finger turns, presses the centre or holds a radial menu open
- **THEN** that ends, the button of the radial menu is released, and the rest of the touch does nothing

#### Scenario: Without the driver of ASUS
- **WHEN** nobody but odial switches the dial, as on Linux
- **THEN** the dial uses the functions of the app

## MODIFIED Requirements

### Requirement: Holding the centre
While the dial is on and not left to Windows, a touch that started on the centre button and has stayed on it for a second SHALL open the settings, without waiting for the lift. It SHALL NOT be a press, and SHALL leave the dial, its selection and an open function as they are. The rest of that touch SHALL do nothing, and the pointer SHALL be held until it ends.

#### Scenario: Hold
- **WHEN** a finger rests on the centre for a second without any further touchpad event
- **THEN** the settings open once, and nothing happens when the finger lifts

#### Scenario: Function selected
- **WHEN** a function with a press action is selected in the menu, and the finger holds the centre
- **THEN** the settings open, the action does not run, and the function is still selected

#### Scenario: Closed dial
- **WHEN** the dial is on but closed, and the finger holds the centre
- **THEN** the settings open, and the dial stays closed

#### Scenario: Not a hold
- **WHEN** the finger clearly leaves the centre within the second, slides onto it from the ring, or is joined by another finger
- **THEN** the settings do not open

#### Scenario: Dial off
- **WHEN** the dial is off and a finger holds the place of the centre
- **THEN** nothing happens

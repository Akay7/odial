# asus-dial Specification Delta

## ADDED Requirements

### Requirement: Dial of Windows
The touchpad driver of ASUS also reports its dial to Windows, which scrolls with it and opens a menu of its own. While that driver switches the dial and odial's dial is on, odial SHALL take these reports, so that Windows does nothing with them. It SHALL give them back when the dial goes off, when it may not act, and when it ends. It SHALL NOT change a setting for that. If Windows refuses, odial SHALL go on and say so in the log.

#### Scenario: Turning
- **WHEN** a finger turns in the menu of odial's dial while a window that can scroll is active
- **THEN** the dial highlights the functions, and the window does not scroll

#### Scenario: Holding the centre
- **WHEN** a finger holds the centre of the dial for a second
- **THEN** the settings of odial open, and the menu of Windows with Volume, Scroll and Undo does not

#### Scenario: Tap on the centre
- **WHEN** a finger taps the centre of the dial, and the driver reports that only after the finger has left
- **THEN** only odial reacts

#### Scenario: Beside the ring
- **WHEN** a touch begins just beside the ring, which odial ignores, and turns around the dial
- **THEN** Windows does not scroll and shows no menu

#### Scenario: Another window before the touch
- **WHEN** another window has come to the front since the last touch, and a finger turns the dial
- **THEN** only odial reacts

#### Scenario: Another window during the touch
- **WHEN** the dial brings another window to the front, also one with the same title or several in a row, and the finger goes on turning
- **THEN** a quarter of a second after the last of them, only odial reacts

#### Scenario: New titles
- **WHEN** the active window gets new titles while a finger turns the dial
- **THEN** only odial reacts

#### Scenario: Dial off
- **WHEN** the dial is switched off, or odial pauses or has ended
- **THEN** odial does not keep the reports of any such dial from Windows and other programs

#### Scenario: Locked
- **WHEN** the screen is locked while the dial is on
- **THEN** odial gives the reports back within a few seconds, and takes them again when its user is back

#### Scenario: Waking up
- **WHEN** the computer wakes up while the dial is on, and its user is at the screen
- **THEN** Windows does not react to the dial

#### Scenario: Driver of Windows
- **WHEN** the touchpad uses the driver of Windows instead of that of ASUS
- **THEN** odial takes nothing from Windows

#### Scenario: Refused
- **WHEN** Windows does not let odial take the reports
- **THEN** the dial works, and the log says why Windows reacts too, but not again with each touch for the same reason

# Spec Delta

## REMOVED Requirements

### Requirement: Switching by the corner icon
**Reason**: The driver of ASUS only knows the swipe, and both systems should work the same.
**Migration**: Swipe from the icon towards the centre of the touchpad.

## ADDED Requirements

### Requirement: Appearing with the swipe
A swipe that switches the dial on SHALL also open it, with nothing selected. A second finger that joins the rest of that touch SHALL NOT close it.

#### Scenario: Switched on by a swipe
- **WHEN** a swipe has switched the dial on
- **THEN** the dial is open and shows its functions, and hides if nobody touches it for the configured time

#### Scenario: Second finger
- **WHEN** another finger touches while the finger of the swipe is still down
- **THEN** the dial stays open

## MODIFIED Requirements

### Requirement: Switching by a swipe
Unless the touchpad driver of ASUS switches the dial, as `asus-dial` describes, the system SHALL switch the dial on or off when a touch that started on the corner icon covers a fifth of the way to the centre of the touchpad within one second, at no more than 30 degrees from that direction and at least 12 degrees below the horizontal. The rest of that touch SHALL do nothing. No other gesture SHALL switch the dial.

#### Scenario: Swipe to the centre
- **WHEN** a finger goes quickly from the icon to the centre of the touchpad
- **THEN** the dial switches on, and the same swipe later switches it off

#### Scenario: Swipe on to the dial
- **WHEN** the swipe goes on until it reaches the dial
- **THEN** the dial has switched once, and nothing is selected

#### Scenario: Other movements
- **WHEN** a finger leaves the icon along the top or the right edge, turns back early, takes longer than a second, is joined by another finger, or comes from elsewhere
- **THEN** nothing is switched

#### Scenario: Finger resting on the icon
- **WHEN** a finger stays on the icon, however long, and lifts
- **THEN** nothing is switched

### Requirement: Opening and closing the dial
Switching on SHALL leave the dial closed, unless a swipe has done it. A closed dial SHALL open when the centre is pressed, without a selection, or when a finger touches the ring or reaches it from the centre; such a touch of the ring SHALL already select or turn. If a second finger joins the touch that opened the dial, it SHALL close again. Closing SHALL forget the selection and the open function, and SHALL leave the dial switched on.

#### Scenario: Only switched on
- **WHEN** the dial is on because that of the touchpad driver was when odial started or the screen was unlocked, and no finger has touched it yet
- **THEN** it is closed

#### Scenario: Opened with the centre
- **WHEN** the centre of a closed dial is pressed
- **THEN** the dial opens and shows its functions, with nothing selected and nothing run

#### Scenario: First touch
- **WHEN** a finger touches the second slice of a closed dial
- **THEN** the dial opens with the second function selected

#### Scenario: Single function
- **WHEN** there is one function, which can be turned, and a finger turns on the closed dial
- **THEN** the dial opens and the function's actions run

#### Scenario: Two-finger scrolling
- **WHEN** one finger lands on the ring of a closed dial and a second one follows
- **THEN** the dial is closed again

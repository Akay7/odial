# Spec Delta

## MODIFIED Requirements

### Requirement: Switching by the corner icon
Unless the touchpad driver of ASUS switches the dial, as `asus-dial` describes, the system SHALL switch the dial on or off when a touch that started on the corner icon has stayed on it for the activation time. One touch SHALL switch at most once, and leaving the icon SHALL cancel it.

#### Scenario: Hold
- **WHEN** a finger rests on the icon for the activation time without any further touchpad event
- **THEN** the dial switches on, and the same gesture later switches it off

#### Scenario: Short touch or slide
- **WHEN** the finger lifts early, leaves the icon other than by a swipe to the centre, or slides onto it from elsewhere
- **THEN** nothing is switched

#### Scenario: Kept on the icon
- **WHEN** the finger stays on the icon long after the dial switched
- **THEN** the dial does not switch again

### Requirement: Idle switch-off
Unless the touchpad driver of ASUS switches the dial, as `asus-dial` describes, the system SHALL switch the dial off when no finger has touched for the idle timeout, if one is configured and no settings window keeps the dial. A touch in progress SHALL prevent it.

#### Scenario: Idle
- **WHEN** the idle timeout passes after the last finger lifted
- **THEN** the dial switches off

#### Scenario: Finger resting
- **WHEN** a finger stays on the touchpad longer than the idle timeout
- **THEN** the dial stays on

### Requirement: Switching by a swipe
Unless it is switched off in the configuration, or the touchpad driver of ASUS switches the dial as `asus-dial` describes, the system SHALL switch the dial on or off when a touch that started on the corner icon covers a fifth of the way to the centre of the touchpad within one second, at no more than 30 degrees from that direction and at least 12 degrees below the horizontal. The rest of that touch SHALL do nothing.

#### Scenario: Swipe to the centre
- **WHEN** a finger goes quickly from the icon to the centre of the touchpad
- **THEN** the dial switches on, and the same swipe later switches it off

#### Scenario: Swipe on to the dial
- **WHEN** the swipe goes on until it reaches the dial
- **THEN** the dial has switched once, and nothing is selected

#### Scenario: Other movements
- **WHEN** a finger leaves the icon along the top or the right edge, turns back early, takes longer than a second, is joined by another finger, or comes from elsewhere
- **THEN** nothing is switched

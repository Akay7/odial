# Spec Delta

## ADDED Requirements

### Requirement: Dragging
The user SHALL be able to drag the dial with the left mouse button. It SHALL stay completely in the area of its screen that panels leave free, and SHALL appear at the same place from then on. A press without a movement SHALL be a click.

#### Scenario: Drag
- **WHEN** the user presses the left button on the dial, moves the mouse and releases the button
- **THEN** the dial follows the mouse and stays there, and the settings do not open

#### Scenario: Later
- **WHEN** the dial has been dragged and the computer is restarted
- **THEN** the dial appears where it was dragged to

#### Scenario: Edge
- **WHEN** the user drags the dial beyond the edge of the screen
- **THEN** it stops at the edge

#### Scenario: Dial goes off during a drag
- **WHEN** the dial is switched off or closed while the user drags it, and then appears again
- **THEN** it is where it was last, and does not follow the mouse

#### Scenario: Settings on top
- **WHEN** a click opens the settings and the dial changes to the menu of another app because of that
- **THEN** the dial does not appear until it is touched

#### Scenario: Smaller screen
- **WHEN** the remembered place is outside the screen
- **THEN** the dial appears at the nearest place inside

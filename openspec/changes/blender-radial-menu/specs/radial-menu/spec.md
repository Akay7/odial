# radial-menu Specification Delta

## ADDED Requirements

### Requirement: Blender at the edge of its window
Close to an edge, Blender moves its View menu into its window. With `mouse` on Windows, the system SHALL then point from the middle of that menu, and the mouse SHALL NOT leave the window. The button SHALL go down while the cursor is still at its place, because that decides which part of Blender opens its menu.

#### Scenario: In a corner
- **WHEN** the cursor is in any corner of the 3D view of Blender in full screen, the user opens View, touches the ring at the top, slides to any entry and lifts
- **THEN** Blender takes the entry in the direction of the finger, and the cursor is back in the corner

#### Scenario: Short touch at the edge
- **WHEN** the finger lifts while the mouse is still on its way
- **THEN** Blender takes the entry in the direction of the finger, or none after a very short touch

#### Scenario: Partly off the screen
- **WHEN** a part of Blender's window is beyond the edge of the screen, the cursor is close to that edge, and the middle of the menu is on the screen
- **THEN** Blender takes the entry in the direction of the finger, or none if the mouse cannot go far enough

#### Scenario: Long way
- **WHEN** `reach` is larger than the room that Blender's window has in the direction of the finger
- **THEN** the mouse goes less far in the same direction

#### Scenario: Other app
- **WHEN** another app is in front, and the cursor is close to an edge of its window
- **THEN** the mouse goes around the place where the cursor was

## MODIFIED Requirements

### Requirement: Pointing with the mouse
With `mouse`, the system SHALL move the mouse by `reach` in the direction of the finger, and for another direction by the difference, each within 0.2 s. It SHALL go less far only at the edge of Blender on Windows. Neither a visible cursor nor the movements that a game reads SHALL be accelerated, and other mice SHALL keep their settings. On Windows, `reach` SHALL grow with the scale for a visible cursor. If KDE Plasma cannot switch acceleration off, the log SHALL say so and the wheel SHALL work.

#### Scenario: Back to the same direction
- **WHEN** the finger goes around the ring several times at different speeds and returns to where it began
- **THEN** all movements together are as if it had stayed there

#### Scenario: Game that hides the cursor on Windows
- **WHEN** a game hides the cursor and reads the movements of the mouse, `reach` is 150, and the finger points to the right
- **THEN** the movements that it reads are 150 to the right together, whatever the scale and the acceleration are

# settings-window Specification Delta

## ADDED Requirements

### Requirement: Radial menus in layouts
A layout SHALL only have a radial menu that its program has by default, and that stays open while its button is held and takes the entry when the button is released. The button SHALL work on Linux and on Windows. The user SHALL be able to change, delete and reset the function like any other.

#### Scenario: Changed and reset
- **WHEN** the user has chosen another button for View in the menu for Blender, and resets that function
- **THEN** it has the button, the way to point and the other settings of the layout again

#### Scenario: Same on both systems
- **WHEN** a file with the layout for Blender from Linux is used on Windows
- **THEN** View works there too, and the log names no function that does nothing

### Requirement: View menu of Blender
The layout for Blender SHALL end with the function View. It SHALL hold the key left of the 1 on a US keyboard, which opens Blender's View menu at the cursor, point with the mouse and bring the cursor back afterwards. The dial SHALL NOT be on the screen while View is used.

#### Scenario: Adding Blender
- **WHEN** the user adds Blender
- **THEN** its menu has Frame by frame, Keyframes, Zoom, Undo and redo, Brush size and View, and nothing is written before saving

#### Scenario: Choosing a view
- **WHEN** the cursor is over the 3D view of Blender, and on Linux away from the edges of its window, the user opens View in the menu of the dial, touches the ring, slides to an entry of Blender's menu and lifts
- **THEN** Blender shows that view, and the cursor is where it was before the touch

#### Scenario: Nothing in the way
- **WHEN** the user opens View in the menu of the dial
- **THEN** the dial leaves the screen, and a press on the centre brings the menu back

#### Scenario: Blender added before
- **WHEN** the file already has a menu for Blender without View
- **THEN** the menu stays as it is, and the button for resetting it can be used

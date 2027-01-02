## MODIFIED Requirements

### Requirement: Hidden dial
A hidden dial SHALL behave like a closed one, except that it keeps an open function and shows it again when it opens. The centre SHALL lead back from a function with `show = false` at once, because showing it again would change nothing on the screen. If a second finger joins the touch that brought it back, it SHALL hide again and still keep that function.

#### Scenario: Menu
- **WHEN** a function is selected in the menu and the dial hides
- **THEN** pressing the centre shows the menu with nothing selected

#### Scenario: Open function
- **WHEN** the dial hides while a function is open, and a finger then turns on the ring
- **THEN** the dial appears with that function, and its actions run

#### Scenario: Centre of a hidden function
- **WHEN** the dial hides while a function is open, and the centre is pressed
- **THEN** the dial shows that function, and nothing else happens

#### Scenario: Centre of a hidden function without the picture
- **WHEN** the dial hides while a function with `show = false` is open, and the centre is pressed
- **THEN** the dial shows the menu

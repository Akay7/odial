# Spec Delta

## ADDED Requirements

### Requirement: Explaining the keys
Below the keys of a function, the window SHALL say what holding the chosen key does, with the names of the key and the function, or, if none is chosen, what a key is for. Below a menu with functions that can be turned, but none with a key, also not in its groups, the window SHALL say that functions can have one and where it is chosen. Nothing above the tip SHALL move because of it.

#### Scenario: Chosen key
- **WHEN** the user chooses Shift for Volume
- **THEN** the window says that holding Shift and turning uses Volume, and that letting Shift go brings back what was open, and on Linux which version of KDE Plasma this needs

#### Scenario: Other title
- **WHEN** the user then changes the title to Music
- **THEN** the sentence names Music, and with an empty title it says "this function"

#### Scenario: Menu without keys
- **WHEN** the user opens a menu in which no function has a key
- **THEN** there is a tip below its buttons, and it is gone as soon as a function has a key

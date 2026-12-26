# Spec Delta

## ADDED Requirements

### Requirement: Finishing a page
The page for a function and the page for the name of a group SHALL end with a button that puts what was entered into the menu, and one that drops it. The first SHALL say "Add to menu" for something new and "Keep changes" otherwise. Below them, the window SHALL say that the dial uses the changes as long as the window is open, and that saving makes them permanent.

#### Scenario: Existing function
- **WHEN** the user opens Volume to change it
- **THEN** the page ends with "Keep changes" and "Cancel"

#### Scenario: New function
- **WHEN** the user adds an own function
- **THEN** the page ends with "Add to menu" and "Cancel"

#### Scenario: Something else is chosen first
- **WHEN** the user has changed something on the page and chooses another app
- **THEN** the page stays, and the window names the two buttons of this page

### Requirement: Choices and buttons differ
On the page for a function, what is chosen SHALL look different from the buttons that do something. The keys SHALL look like the choice between turning and pressing.

#### Scenario: Key and button
- **WHEN** Volume has the key Ctrl and its page is open
- **THEN** Ctrl has a filled circle, and only "Keep changes" is a button in the colour for the main thing to do

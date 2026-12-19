# Spec Delta

## ADDED Requirements

### Requirement: Display position
The configuration SHALL accept a `[display]` section with the position of the on-screen dial: `center`, an edge, or a corner, and its distance, at most 1000 points, from the edges of the area that panels leave free. Without it the dial SHALL be in the centre.

#### Scenario: Corner
- **WHEN** the position is `bottom-right` and the margin 40
- **THEN** the dial appears 40 points from the right edge, and 40 points above the panel at the bottom, or above the edge if there is none

#### Scenario: Unknown position
- **WHEN** the position is none of the known ones
- **THEN** the configuration is rejected with a message that names the setting

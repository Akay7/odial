## ADDED Requirements

### Requirement: Choosing a style and a size
The page for the dial on the screen SHALL let the user choose one of the styles by its name and, separately, one of the sizes. It SHALL show those that are set.

#### Scenario: Choose
- **WHEN** the user chooses Dusk while the dial is on the screen
- **THEN** the file has `style = "dusk"`, the rest of it is unchanged, and the dial has the new look without being touched

#### Scenario: Picture off
- **WHEN** the dial on the screen is switched off
- **THEN** the style and the size cannot be changed, but keep their values

#### Scenario: Small dial in any style
- **WHEN** the user chooses Dusk and then Compact
- **THEN** the dial is small and still looks like Dusk

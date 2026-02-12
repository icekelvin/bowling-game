# Capability: Game Roll Controls

## Context
The roll controls allow players to execute bowling rolls. This capability is being enhanced from simple button input to physics-based simulation controls.

## ADDED Requirements

#### Requirement: Power Control Input
Players must be able to adjust roll power before rolling.

##### Scenario: Power Slider Default State
Given the roll controls are displayed
When the player is aiming for a roll
Then the power slider defaults to 50%

##### Scenario: Power Slider Adjustment
Given the roll controls are displayed
When the player adjusts the power slider
Then the power value updates between 0% and 100%
And the power value is displayed numerically

##### Scenario: Power Affects Ball Velocity
Given the player has set power to 100%
When the roll animation starts
Then the ball initial velocity is maximum (15 px/frame)

##### Scenario: Low Power Roll
Given the player has set power to 25%
When the roll animation starts
Then the ball initial velocity is 25% of maximum (3.75 px/frame)

#### Requirement: Angle Control Input
Players must be able to adjust roll angle before rolling.

##### Scenario: Angle Slider Default State
Given the roll controls are displayed
When the player is aiming for a roll
Then the angle slider defaults to 0° (straight)

##### Scenario: Angle Slider Range
Given the roll controls are displayed
When the player adjusts the angle slider
Then the angle updates between -15° and +15°
And the angle value is displayed in degrees

##### Scenario: Angle Affects Ball Trajectory
Given the player has set angle to -10°
When the roll animation starts
Then the ball trajectory curves to the left

##### Scenario: Maximum Angle Roll
Given the player has set angle to +15°
When the roll animation starts
Then the ball trajectory curves to the right at maximum offset

#### Requirement: Roll Trigger
Players must be able to trigger the roll after setting parameters.

##### Scenario: Roll Button Enabled
Given power and angle are set
When the player is in AIMING state
Then the Roll button is enabled and clickable

##### Scenario: Roll Button Disabled During Animation
Given a roll is in progress
When the ball is moving down the lane
Then the Roll button is disabled
And the power and angle sliders are disabled

##### Scenario: Roll Initiates Simulation
Given the player clicks the Roll button
When the ball starts moving
Then the state transitions from AIMING to ROLLING
And the physics simulation begins

## MODIFIED Requirements

#### Requirement: Roll Input Method
*Modified from: Button-based pin count selection*

##### Scenario: Physics Simulation Instead of Button Input
Given it is the player's turn to roll
When the roll input is displayed
Then a physics simulation is shown instead of pin count buttons
And the player controls power and angle to determine outcome

## REMOVED Requirements
None - button input is replaced, not kept as alternative.

# Capability: Game Physics

## Context
The physics system simulates bowling ball movement and pin collisions. This is a new capability introduced for the physics-based roll feature.

## ADDED Requirements

#### Requirement: Ball Movement Physics
The ball must move according to physics with velocity and friction.

##### Scenario: Ball Velocity From Power
Given the player sets power to P (0-100)
When the roll starts
Then initial velocity y = P/100 * MAX_VELOCITY (15 px/frame)
And initial velocity x = y * tan(angle in radians)

##### Scenario: Friction Slows Ball
Given the ball is rolling
When each frame updates
Then velocity = velocity * FRICTION (0.98)
And ball slows down over time

##### Scenario: Ball Stops
Given the ball velocity is below STOP_THRESHOLD (0.1 px/frame)
When the physics update runs
Then the ball is considered stopped
And the roll ends

#### Requirement: Ball-Pin Collision
The ball must collide with pins and transfer momentum.

##### Scenario: Collision Detection
Given a ball at position (bx, by) with radius 10
And a pin at position (px, py) with radius 8
When distance between centers < 18
Then a collision is detected

##### Scenario: Pin Knock on Collision
Given a collision is detected
When the collision is resolved
Then the pin is marked as "knocked"
And the pin receives velocity based on collision angle
And momentum is transferred from ball to pin

##### Scenario: Ball Deflection
Given a ball hits a pin
When the collision is resolved
Then the ball trajectory changes based on impact angle
And ball velocity decreases slightly

#### Requirement: Pin-Pin Collision
Knocked pins must be able to knock other pins.

##### Scenario: Chain Reaction Detection
Given a knocked pin is moving
When it collides with a standing pin
Then the standing pin is knocked
And both pins receive updated velocities

##### Scenario: Pin Bounce Off Walls
Given a knocked pin reaches lane edge
When it contacts the gutter or side
Then it bounces with reduced velocity
And eventually stops due to friction

#### Requirement: Pin Scoring Calculation
The physics system must calculate final pin count.

##### Scenario: Count Knocked Pins
Given the simulation is complete
When all pins have settled
Then the number of knocked pins is calculated
And pins marked "knocked" are counted

##### Scenario: Minimum Pins Knocked
Given a ball with very low power
When the ball stops without hitting pins
Then 0 pins are knocked
And the roll is valid (gutter ball)

##### Scenario: Maximum Pins Knocked
Given a perfect strike trajectory
When the ball hits the 1-3 pocket
Then all 10 pins are knocked
And a strike is recorded

#### Requirement: Physics Performance
The physics simulation must run efficiently.

##### Scenario: Frame Rate Target
Given the physics is running
When measured over 60 frames
Then the simulation maintains 60 FPS
And each physics update completes within 16ms

##### Scenario: Timeout Limit
Given a roll is in progress
When 3 seconds have elapsed
Then the simulation terminates
And current knocked pins are counted

##### Scenario: Early Termination
Given the ball has stopped
When velocity reaches zero
Then the simulation ends immediately
Without waiting for timeout

#### Requirement: Physics Determinism
Given same inputs, physics should produce consistent results.

##### Scenario: Same Power and Angle
Given power = 75 and angle = 5°
When the roll is executed multiple times
Then the same pins are knocked each time
And results are reproducible

## MODIFIED Requirements
None - this is a new capability.

## REMOVED Requirements
None.

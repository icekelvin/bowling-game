# Spec: Frontend Game UI

## Capability Overview
`frontend-game-ui` provides the React-based user interface for playing bowling games, including pin visualization, score sheet display, and game controls.

## ADDED Requirements

### Requirement: Game Board Component
The system must provide a main game board component that displays the current game state.

#### Scenario: Game board displays on page load
- Given the application is loaded
- When the user navigates to the game page
- Then a game board is displayed
- And it shows options to start a new game

#### Scenario: Game board shows current frame
- Given a game is in progress on frame 5
- When the game board is rendered
- Then the current frame (5) is highlighted
- And previous frames (1-4) show their scores
- And future frames (6-10) are empty

#### Scenario: Game board shows game completion
- Given a game is completed
- When the game board is rendered
- Then the final score is prominently displayed
- And a "New Game" button is shown

### Requirement: Pin Display Component
The system must provide a visual representation of bowling pins.

#### Scenario: Display all 10 pins initially
- Given a new frame starts
- When the pin display is rendered
- Then all 10 pins are shown standing
- And pins are arranged in a triangle formation (4-3-2-1)

#### Scenario: Display knocked pins visually
- Given a roll knocks down 7 pins
- When the pin display updates
- Then 7 pins are shown as knocked down
- And 3 pins remain standing
- And knocked pins have a different visual style (e.g., faded or marked)

#### Scenario: Pin display clears for new frame
- Given a frame is completed
- When a new frame starts
- Then all 10 pins are shown standing again
- And the display is reset

### Requirement: Score Sheet Component
The system must display a traditional bowling score sheet.

#### Scenario: Score sheet shows all 10 frames
- Given the game page is displayed
- When the score sheet is rendered
- Then 10 frame boxes are displayed in a row
- And each frame shows: frame number, roll boxes, and score box

#### Scenario: Score sheet displays strikes
- Given a strike is rolled in frame 3
- When the score sheet updates
- Then frame 3 shows an "X" or similar strike symbol
- And subsequent frame scores include the strike bonus

#### Scenario: Score sheet displays spares
- Given a spare is rolled in frame 5
- When the score sheet updates
- Then frame 5 shows a "/" symbol for the second roll
- And subsequent frame scores include the spare bonus

#### Scenario: Tenth frame shows bonus rolls
- Given the game is in frame 10
- When the score sheet is rendered
- Then frame 10 has 3 roll boxes
- And bonus rolls are displayed when strike or spare occurs

#### Scenario: Running total is displayed
- Given frames 1-3 are completed with scores 20, 15, 25
- When the score sheet is rendered
- Then frame 1 shows cumulative score 20
- And frame 2 shows cumulative score 35 (20+15)
- And frame 3 shows cumulative score 60 (35+25)

### Requirement: Roll Controls Component
The system must provide controls for recording rolls.

#### Scenario: Display pin count buttons
- Given a game is in progress
- When the roll controls are displayed
- Then buttons for 0-10 pins are shown
- And buttons are arranged in a logical order

#### Scenario: Disable invalid pin options
- Given 7 pins are knocked on the first roll of a frame
- When the roll controls update
- Then buttons for 8-10 pins are disabled
- And only buttons for 0-3 pins are clickable

#### Scenario: Submit roll updates game state
- Given the game is in frame 2
- And the user clicks the "5" button
- When the roll is submitted
- Then the API is called with pins=5
- And the game state updates
- And the pin display reflects 5 pins knocked down

#### Scenario: Roll button shows loading state
- Given a roll button is clicked
- When the API call is in progress
- Then the button shows a loading indicator
- And all roll buttons are disabled during the request

### Requirement: Game Status Display
The system must display current game status information.

#### Scenario: Show current frame and roll
- Given the game is in frame 4, roll 1
- When the status display is rendered
- Then it shows "Frame 4, Roll 1" or similar

#### Scenario: Show total pins for frame
- Given frame 3 has rolls of 4 and 5
- When the status display is rendered
- Then it shows "9 pins" for that frame

#### Scenario: Show incomplete score indicator
- Given a frame has a strike with pending bonus
- When the score sheet is rendered
- Then the frame score shows a dash or pending indicator
- And the score updates when bonuses are available

### Requirement: New Game Functionality
The system must allow starting a new game.

#### Scenario: Start new game button
- Given the game page is displayed
- When no game is in progress
- Then a "New Game" button is displayed
- And clicking it creates a new game via the API

#### Scenario: Confirm abandon current game
- Given a game is in progress
- And the user clicks "New Game"
- Then a confirmation dialog is shown
- And the dialog asks to confirm abandoning the current game

#### Scenario: Start new game resets display
- Given a new game is started
- When the game loads
- Then the score sheet is cleared
- And all pins are shown standing
- And the current frame is set to 1

### Requirement: Error Handling
The system must display user-friendly error messages.

#### Scenario: Invalid roll displays error
- Given the API returns an error for a roll
- When the error is received
- Then an error message is displayed to the user
- And the message explains what went wrong (e.g., "Cannot knock down 8 pins, only 3 remaining")

#### Scenario: Network error shows retry option
- Given a network error occurs during a roll
- When the error is detected
- Then an error message is displayed
- And the message suggests checking the connection
- And the user can retry the action

#### Scenario: Error notification dismissible
- Given an error is displayed
- When the user clicks a close button
- Then the error message is dismissed
- And the game state remains consistent

### Requirement: Responsive Design
The system must be usable on different screen sizes.

#### Scenario: Desktop layout
- Given the screen width is 1920px
- When the game page is displayed
- Then the score sheet and pin display fit comfortably
- And all controls are easily clickable

#### Scenario: Tablet layout
- Given the screen width is 768px
- When the game page is displayed
- Then the layout adjusts to fit the screen
- And controls remain accessible

#### Scenario: Mobile layout
- Given the screen width is 375px
- When the game page is displayed
- Then the score sheet may scroll horizontally
- And controls stack vertically for touch access

### Requirement: Game History Quick View
The system must show recent games from the game page.

#### Scenario: Show last 5 games
- Given the user is on the game page
- When the page loads
- Then a sidebar or section shows the last 5 completed games
- And each game shows: date and final score

#### Scenario: Click to view game details
- Given the game history shows a game
- When the user clicks on a game
- Then the full game details are displayed
- And all rolls and scores for that game are shown

### Requirement: Keyboard Shortcuts
The system should support keyboard controls for efficiency.

#### Scenario: Number keys record rolls
- Given a game is in progress
- When the user presses "5" on the keyboard
- Then a roll of 5 pins is recorded (if valid)
- And the visual feedback matches clicking the button

#### Scenario: Enter confirms action
- Given a confirmation dialog is displayed
- When the user presses Enter
- Then the action is confirmed

## Cross-References
- Uses: `api-layer` for all game operations
- Uses: `game-core` concepts for display logic
- Related to: `frontend-analytics-ui` for navigation

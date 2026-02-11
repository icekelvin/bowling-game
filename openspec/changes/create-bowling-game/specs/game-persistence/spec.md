# Spec: Game Persistence

## Capability Overview
`game-persistence` provides storage and retrieval of bowling games using SQLite database, including games, rolls, and metadata.

## ADDED Requirements

### Requirement: Game Creation
The system must persist a new game when created.

#### Scenario: Create game generates unique ID
- Given a request to create a new game
- When the game is created
- Then a unique ID is generated
- And the game is persisted with a started_at timestamp
- And the game is marked as not complete

#### Scenario: Created game has initial state
- Given a new game is created
- When the game is retrieved
- Then the game has zero frames
- And the current frame is set to 1
- And is_complete is false

### Requirement: Roll Persistence
The system must persist each roll with its associated game and frame information.

#### Scenario: Roll is stored with game reference
- Given a game exists with ID "game-123"
- When a roll of 7 pins is recorded in frame 3, roll 1
- Then a roll record is created
- And the roll is linked to game "game-123"
- And the frame_number is 3
- And the roll_number is 1
- And pins_knocked is 7
- And a created_at timestamp is recorded

#### Scenario: Multiple rolls stored in sequence
- Given a game is in progress
- When multiple rolls are recorded
- Then each roll is stored with an incrementing roll number within its frame
- And all rolls are retrievable in order

### Requirement: Game Retrieval
The system must retrieve games by ID with all associated rolls.

#### Scenario: Retrieve game includes all rolls
- Given a game exists with 15 recorded rolls
- When the game is retrieved by ID
- Then the game metadata is returned
- And all 15 rolls are included
- And rolls are ordered by frame_number and roll_number

#### Scenario: Retrieve non-existent game returns error
- Given no game exists with ID "nonexistent"
- When attempting to retrieve the game
- Then a "game not found" error is returned
- And HTTP status code is 404

### Requirement: Game Completion
The system must update game metadata when a game is completed.

#### Scenario: Complete game updates metadata
- Given an in-progress game with final score of 145
- When the game is marked complete
- Then completed_at timestamp is set
- And final_score is set to 145
- And is_complete is set to true

#### Scenario: Completed game cannot accept new rolls
- Given a game is marked as complete
- When a roll is attempted
- Then the roll is rejected
- And an error is returned indicating the game is complete

### Requirement: Game Listing
The system must provide a list of all games with filtering options.

#### Scenario: List all games returns ordered results
- Given multiple games exist with different completion times
- When requesting a list of all games
- Then games are returned ordered by completed_at (most recent first)
- And incomplete games appear last

#### Scenario: Filter games by completion status
- Given a mix of complete and incomplete games exist
- When requesting only completed games
- Then only games with is_complete=true are returned
- And the count matches the number of completed games

#### Scenario: Paginated game list
- Given 25 completed games exist
- When requesting page 1 with limit 10
- Then exactly 10 games are returned
- And pagination metadata indicates total count of 25

### Requirement: Data Integrity
The system must ensure referential integrity between games and rolls.

#### Scenario: Deleting game cascades to rolls
- Given a game exists with 20 associated rolls
- When the game is deleted
- Then all associated rolls are also deleted
- And no orphaned rolls remain in the database

#### Scenario: Roll must reference valid game
- Given no game exists with ID "invalid-game"
- When attempting to insert a roll with game_id "invalid-game"
- Then the insert fails
- And a foreign key constraint error is returned

### Requirement: Database Schema
The system must maintain the correct database schema.

#### Scenario: Games table has required columns
- Given the database is initialized
- When the games table schema is inspected
- Then it contains columns: id, started_at, completed_at, final_score, is_complete
- And id is the primary key
- And id is of type TEXT (UUID)

#### Scenario: Rolls table has required columns
- Given the database is initialized
- When the rolls table schema is inspected
- Then it contains columns: id, game_id, frame_number, roll_number, pins_knocked, created_at
- And id is the primary key
- And game_id is a foreign key to games(id)
- And pins_knocked is constrained to values 0-10

### Requirement: Database Initialization
The system must initialize the database with proper schema on first run.

#### Scenario: Database created on startup
- Given the application starts and no database file exists
- When the backend initializes
- Then a new database file is created
- And the games and rolls tables are created
- And indexes are created for performance

#### Scenario: Existing database is reused
- Given a database file exists with data
- When the application restarts
- Then the existing database is opened
- And no data is lost
- And the schema is validated

## Cross-References
- Enables: `game-core` to store game state
- Enables: `game-analytics` to query historical data
- Used by: `api-layer` for persistence operations

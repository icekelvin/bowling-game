# Spec: API Layer

## Capability Overview
`api-layer` provides a RESTful API interface between the React frontend and Rust backend, handling all game and analytics operations.

## ADDED Requirements

### Requirement: POST /api/games - Create New Game
The system must provide an endpoint to create a new bowling game.

#### Scenario: Successful game creation
- Given the API server is running
- When a POST request is made to /api/games
- Then the response status is 201 Created
- And the response body contains a Game object
- And the Game has a unique id
- And the Game has started_at timestamp
- And the Game has is_complete set to false

#### Scenario: Created game has empty frames
- Given a new game is created via the API
- When the Game object is examined
- Then the frames array is empty
- And current_frame is 1
- And final_score is null

### Requirement: GET /api/games/:id - Retrieve Game
The system must provide an endpoint to retrieve a game by its ID.

#### Scenario: Retrieve existing game
- Given a game exists with ID "game-123"
- When a GET request is made to /api/games/game-123
- Then the response status is 200 OK
- And the response body contains the Game object
- And all frames and rolls are included

#### Scenario: Retrieve non-existent game
- Given no game exists with ID "invalid-id"
- When a GET request is made to /api/games/invalid-id
- Then the response status is 404 Not Found
- And the response body contains an error message

#### Scenario: Game includes calculated scores
- Given a game with completed frames exists
- When the game is retrieved
- Then each frame has a score if bonuses are resolved
- And frames with pending bonuses have score as null

### Requirement: POST /api/games/:id/roll - Record Roll
The system must provide an endpoint to record a bowling roll.

#### Scenario: Valid roll is accepted
- Given a game exists with ID "game-123" in frame 1
- When a POST request is made to /api/games/game-123/roll with body { "pins": 7 }
- Then the response status is 200 OK
- And the roll is recorded in the game
- And the response contains the updated Game state

#### Scenario: Roll exceeds available pins is rejected
- Given a game where 6 pins were knocked on the first roll
- When a POST request is made with body { "pins": 5 }
- Then the response status is 400 Bad Request
- And the error message indicates the roll exceeds available pins

#### Scenario: Invalid pin count is rejected
- Given a game is in progress
- When a POST request is made with body { "pins": -1 }
- Then the response status is 400 Bad Request
- And the error message indicates an invalid pin count

#### Scenario: Roll after game completion is rejected
- Given a game is marked as complete
- When a POST request is made to /api/games/game-id/roll
- Then the response status is 400 Bad Request
- And the error message indicates the game is complete

#### Scenario: Strike advances to next frame
- Given a game is in frame 1
- When a POST request is made with body { "pins": 10 }
- Then the response shows current_frame is 2
- And frame 1 is marked as a strike

### Requirement: GET /api/games - List Games
The system must provide an endpoint to list all games.

#### Scenario: List returns all games
- Given 5 games exist in the database
- When a GET request is made to /api/games
- Then the response status is 200 OK
- And the response contains an array of 5 Game objects
- And games are ordered by completion time (most recent first)

#### Scenario: List with complete filter
- Given 3 completed and 2 incomplete games exist
- When a GET request is made to /api/games?complete=true
- Then only the 3 completed games are returned

#### Scenario: List with pagination
- Given 25 games exist
- When a GET request is made to /api/games?limit=10&offset=0
- Then exactly 10 games are returned
- And pagination metadata includes total count

### Requirement: GET /api/analytics - Get Statistics
The system must provide an endpoint to retrieve player analytics.

#### Scenario: Analytics returns complete statistics
- Given 10 completed games exist
- When a GET request is made to /api/analytics
- Then the response status is 200 OK
- And the response includes: total_games, average_score, high_score, low_score, strike_rate, spare_rate
- And scores_over_time array contains all game scores with dates

#### Scenario: Analytics with no games
- Given no completed games exist
- When a GET request is made to /api/analytics
- Then the response status is 200 OK
- And total_games is 0
- And average_score is null or 0
- And scores_over_time is an empty array

#### Scenario: Analytics filtered by date range
- Given games exist across multiple months
- When a GET request is made to /api/analytics?from=2025-01-01&to=2025-01-31
- Then only games from January are included in statistics

### Requirement: Request Validation
The system must validate all incoming requests.

#### Scenario: Invalid JSON is rejected
- Given a POST request is made with malformed JSON
- When the request is processed
- Then the response status is 400 Bad Request
- And the error indicates invalid JSON

#### Scenario: Missing required fields are rejected
- Given a POST request to /api/games/:id/roll with empty body
- When the request is processed
- Then the response status is 400 Bad Request
- And the error indicates the "pins" field is required

#### Scenario: Invalid UUID in path is rejected
- Given a GET request to /api/games/not-a-uuid
- When the request is processed
- Then the response status is 400 Bad Request
- And the error indicates an invalid game ID format

### Requirement: Response Format
The system must return consistent JSON responses.

#### Scenario: Success responses use consistent structure
- Given any successful API request
- When the response is received
- Then Content-Type is application/json
- And the response body is valid JSON

#### Scenario: Error responses use consistent structure
- Given any API request that results in an error
- When the response is received
- Then Content-Type is application/json
- And the response includes an "error" field with a message
- And the response includes a "code" field for error categorization

### Requirement: CORS Support
The system must support Cross-Origin Resource Sharing for frontend development.

#### Scenario: Preflight request is handled
- Given an OPTIONS request is made from the frontend
- When the request is processed
- Then the response includes appropriate CORS headers
- And Access-Control-Allow-Origin includes the frontend origin

### Requirement: Error Response Codes
The system must return appropriate HTTP status codes.

#### Scenario: 400 for client errors
- Given a request with invalid data
- When the request is processed
- Then the status code is 400 Bad Request

#### Scenario: 404 for not found
- Given a request for a non-existent resource
- When the request is processed
- Then the status code is 404 Not Found

#### Scenario: 500 for server errors
- Given an unexpected error occurs during processing
- When the request is processed
- Then the status code is 500 Internal Server Error
- And the error is logged for debugging

### Requirement: Response Performance
The system must respond within acceptable time limits.

#### Scenario: Game retrieval responds quickly
- Given a game with 100 rolls exists
- When a GET request is made to /api/games/:id
- Then the response is returned within 100ms

#### Scenario: Analytics calculation responds within limits
- Given 1000 completed games exist
- When a GET request is made to /api/analytics
- Then the response is returned within 500ms

### Requirement: API Versioning
The system should support API versioning for future compatibility.

#### Scenario: API version in URL
- Given the API is accessed
- When requests are made to /api/v1/ endpoints
- Then the requests are processed correctly
- And future versions can coexist with v1

## Cross-References
- Uses: `game-core` for game logic and scoring
- Uses: `game-persistence` for data storage
- Uses: `game-analytics` for statistics
- Used by: `frontend-game-ui` for game operations
- Used by: `frontend-analytics-ui` for analytics display

# Spec: Game Analytics

## Capability Overview
`game-analytics` provides statistical analysis and insights from bowling game history, including averages, strike/spare rates, and trends over time.

## ADDED Requirements

### Requirement: Basic Statistics
The system must calculate and provide basic performance statistics.

#### Scenario: Calculate average score
- Given a player has completed games with scores: 120, 145, 130, 150
- When analytics are requested
- Then the average_score is 136.25
- And the result is rounded to 2 decimal places

#### Scenario: Identify high score
- Given a player has completed games with scores: 120, 145, 130, 150
- When analytics are requested
- Then the high_score is 150

#### Scenario: Identify low score
- Given a player has completed games with scores: 120, 145, 130, 150
- When analytics are requested
- Then the low_score is 120

#### Scenario: Count total games played
- Given 23 completed games exist in the database
- When analytics are requested
- Then the total_games equals 23

#### Scenario: Handle no games played
- Given no completed games exist
- When analytics are requested
- Then total_games is 0
- And average_score is null or 0
- And high_score is null or 0
- And low_score is null or 0

### Requirement: Strike Rate Calculation
The system must calculate the percentage of frames that result in strikes.

#### Scenario: Calculate strike rate across all games
- Given a player has completed 3 games (30 frames total)
- And 6 frames resulted in strikes
- When analytics are requested
- Then the strike_rate is 20.0 (6/30 * 100)

#### Scenario: Strike rate with zero strikes
- Given a player has completed games with zero strikes
- When analytics are requested
- Then the strike_rate is 0.0

#### Scenario: Strike rate with all strikes (perfect game)
- Given a player has completed a perfect game (12 strikes)
- When analytics for that game are requested
- Then the strike_rate for frames 1-10 is 100.0

### Requirement: Spare Rate Calculation
The system must calculate the percentage of frames that result in spares (excluding strikes).

#### Scenario: Calculate spare rate across all games
- Given a player has completed 3 games (30 frames total)
- And 5 frames resulted in strikes
- And 10 frames resulted in spares
- When analytics are requested
- Then the spare_rate is 38.46 (10/26 * 100, excluding strikes)

#### Scenario: Spare rate calculation excludes strikes
- Given a player has 50 total frames
- And 10 frames are strikes
- And 15 frames are spares
- When analytics are requested
- Then the spare_rate is 37.5 (15/40 * 100)
- And the denominator excludes the 10 strike frames

### Requirement: Score Trends
The system must provide score history for trend analysis.

#### Scenario: Scores returned in chronological order
- Given games were completed on dates in this order: Jan 1, Jan 3, Jan 2
- When score trends are requested
- Then scores are ordered by completion date ascending
- And the order is Jan 1, Jan 2, Jan 3

#### Scenario: Score trend includes game metadata
- Given games exist with various scores
- When score trends are requested
- Then each entry includes: game_id, date, and score
- And the date is formatted as ISO 8601

#### Scenario: Limit trend data for performance
- Given 100 completed games exist
- When score trends are requested with a limit of 50
- Then only the 50 most recent games are returned
- And the total count reflects all 100 games

### Requirement: Moving Averages
The system must calculate moving averages to show performance trends.

#### Scenario: Calculate 5-game moving average
- Given the last 10 game scores are: 100, 110, 120, 130, 140, 150, 160, 170, 180, 190
- When a 5-game moving average is requested
- Then the averages are: 120, 130, 140, 150, 160, 170
- And each average is based on the previous 5 games

#### Scenario: Moving average handles insufficient data
- Given only 3 games have been played
- When a 5-game moving average is requested
- Then the moving average is calculated from all available games (3)

### Requirement: Frame-Level Statistics
The system must provide statistics broken down by specific frames.

#### Scenario: Calculate performance by frame number
- Given 20 completed games exist
- When frame-level analytics are requested
- Then the average score for each frame (1-10) is calculated
- And the strike count for each frame is provided
- And the spare count for each frame is provided

#### Scenario: Identify best and worst frames
- Given frame-level statistics exist
- When analytics are requested
- Then the best_scoring_frame is identified (highest average)
- And the worst_scoring_frame is identified (lowest average)

### Requirement: Recent Performance
The system must highlight recent game performance.

#### Scenario: Retrieve last N games
- Given 30 completed games exist
- When the last 10 games are requested
- Then the 10 most recently completed games are returned
- And they include full game details

#### Scenario: Calculate recent average
- Given the last 5 games have scores: 140, 150, 145, 155, 160
- When recent average is requested for last 5 games
- Then the recent_average is 150.0

### Requirement: Performance Insights
The system must provide qualitative insights about performance.

#### Scenario: Detect improving trend
- Given the last 10 games show increasing scores
- When performance insights are generated
- Then an "improving" trend is indicated
- And the percent improvement is calculated

#### Scenario: Detect declining trend
- Given the last 10 games show decreasing scores
- When performance insights are generated
- Then a "declining" trend is indicated
- And the percent decline is calculated

#### Scenario: Detect stable performance
- Given the last 10 games have similar scores (within 10% variance)
- When performance insights are generated
- Then a "stable" trend is indicated

### Requirement: Analytics Filtering
The system must support filtering analytics by date range.

#### Scenario: Filter games by date range
- Given games exist from January through March
- When analytics are requested for February only
- Then only games completed in February are included
- And statistics are calculated from that subset

#### Scenario: Filter by last N days
- Given games exist from the past 90 days
- When analytics are requested for the last 30 days
- Then only games completed in the last 30 days are included

## Cross-References
- Depends on: `game-persistence` for game data
- Depends on: `game-core` for frame classification (strike/spare detection)
- Used by: `api-layer` for analytics endpoints
- Used by: `frontend-analytics-ui` for display

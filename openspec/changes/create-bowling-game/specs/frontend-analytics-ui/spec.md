# Spec: Frontend Analytics UI

## Capability Overview
`frontend-analytics-ui` provides the React-based user interface for displaying bowling game statistics, trends, and performance insights.

## ADDED Requirements

### Requirement: Analytics Dashboard
The system must provide a main dashboard for viewing player statistics.

#### Scenario: Dashboard displays key metrics
- Given the user navigates to the analytics page
- When the dashboard loads
- Then it displays: total games, average score, high score, low score
- And each metric is clearly labeled

#### Scenario: Dashboard shows strike and spare rates
- Given the analytics page is displayed
- When the dashboard loads
- Then the strike rate is shown as a percentage
- And the spare rate is shown as a percentage
- And each rate has a visual indicator (e.g., progress bar or gauge)

#### Scenario: Metrics update with new games
- Given the analytics page is displayed
- And the user completes a new game
- When the user returns to the analytics page
- Then all metrics are recalculated to include the new game

### Requirement: Score Trend Chart
The system must provide a visual chart showing score progression over time.

#### Scenario: Line chart displays scores chronologically
- Given 10 completed games exist
- When the analytics page loads
- Then a line chart shows scores on the Y-axis
- And game dates are on the X-axis
- And data points are ordered from oldest to newest

#### Scenario: Chart highlights high and low scores
- Given the trend chart is displayed
- When the user hovers over data points
- Then the highest score point is highlighted
- And the lowest score point is highlighted
- And tooltips show exact score and date

#### Scenario: Chart is interactive
- Given the trend chart is displayed
- When the user hovers over any point
- Then a tooltip shows the game details (date, score)
- And clicking the point navigates to that game's details

#### Scenario: Empty state for no games
- Given no completed games exist
- When the analytics page loads
- Then a message indicates "No games played yet"
- And the chart area shows a placeholder or is hidden

### Requirement: Game History List
The system must display a list of all completed games.

#### Scenario: List shows all games in reverse chronological order
- Given 15 completed games exist
- When the game history loads
- Then all 15 games are displayed
- And games are ordered with most recent first

#### Scenario: Each game entry shows key information
- Given the game history is displayed
- When each game entry is rendered
- Then it shows: completion date, final score, strike count, spare count

#### Scenario: Game entry is clickable
- Given a game is displayed in the history
- When the user clicks on the game entry
- Then the game details view is displayed
- And all rolls and frame-by-frame scores are shown

#### Scenario: Pagination for large history
- Given 100 completed games exist
- When the game history loads with page size 20
- Then the first 20 games are displayed
- And pagination controls are shown
- And the user can navigate to additional pages

### Requirement: Frame-Level Statistics
The system must display performance breakdowns by frame.

#### Scenario: Frame performance table
- Given the analytics page is displayed
- When the user views frame statistics
- Then a table shows each frame (1-10) with: average score, strike count, spare count
- And frames are ordered 1-10

#### Scenario: Identify best and worst frames
- Given frame statistics are calculated
- When the frame performance is displayed
- Then the best-scoring frame is highlighted (e.g., in green)
- And the worst-scoring frame is highlighted (e.g., in red)

#### Scenario: Visual comparison of frame performance
- Given frame statistics exist
- When the frame section is displayed
- Then a bar chart shows average score per frame
- And the user can compare performance across frames

### Requirement: Moving Averages Display
The system must show moving averages to visualize performance trends.

#### Scenario: Display 5-game moving average
- Given at least 5 games have been played
- When the analytics page loads
- Then a 5-game moving average is displayed
- And it shows the trend of recent performance

#### Scenario: Compare moving average to overall average
- Given the analytics page is displayed
- When both averages are shown
- Then the overall average is displayed
- And the recent 5-game average is displayed
- And the difference is highlighted (improving or declining)

### Requirement: Performance Insights
The system must provide qualitative insights about player performance.

#### Scenario: Trend indicator shows direction
- Given the last 10 games show a pattern
- When the analytics page loads
- Then a trend indicator shows: "Improving", "Declining", or "Stable"
- And the indicator includes an icon (up arrow, down arrow, or flat line)

#### Scenario: Percent change calculation
- Given the user's recent 5-game average is 150
- And their overall average is 130
- When the analytics page loads
- Then the improvement is shown as "+15.4%"
- And the calculation is: (150-130)/130 * 100

#### Scenario: Milestone achievements
- Given the user has achieved notable milestones
- When the analytics page loads
- Then achievements are displayed (e.g., "First 150+ game", "3-game improvement streak")
- And achievements are stored and tracked over time

### Requirement: Date Range Filtering
The system must allow filtering analytics by date range.

#### Scenario: Filter by preset ranges
- Given the analytics page is displayed
- When the user selects "Last 30 days"
- Then all statistics are recalculated using only games from the last 30 days
- And the charts update to show the filtered data

#### Scenario: Filter by custom date range
- Given the analytics page is displayed
- When the user selects custom dates (2025-01-01 to 2025-01-31)
- Then only games from January 2025 are included
- And all metrics and charts update accordingly

#### Scenario: Reset filter shows all data
- Given a date filter is active
- When the user clicks "Reset" or "All time"
- Then the filter is cleared
- And statistics include all completed games

### Requirement: Game Details View
The system must provide a detailed view of individual games.

#### Scenario: Game details show all rolls
- Given a user clicks on a game from history
- When the game details view loads
- Then a full score sheet is displayed
- And all 10 frames are shown with individual rolls
- And the final score is prominently displayed

#### Scenario: Game details show metadata
- Given a game details view is displayed
- When the page renders
- Then it shows: completion date, duration, strike count, spare count, open frames

#### Scenario: Navigate between games
- Given a game details view is displayed
- When "Previous game" or "Next game" buttons are clicked
- Then the view navigates to the adjacent game in chronological order

### Requirement: Export Functionality
The system must allow exporting game data.

#### Scenario: Export game history as CSV
- Given the analytics page is displayed
- When the user clicks "Export to CSV"
- Then a CSV file is downloaded
- And the file contains: game_id, date, score, strikes, spares

#### Scenario: Export analytics summary
- Given the analytics page is displayed
- When the user clicks "Export Summary"
- Then a summary report is generated
- And it includes all key metrics and statistics
- And the format is PDF or user-friendly document

### Requirement: Responsive Design
The system must be usable on different screen sizes.

#### Scenario: Desktop analytics layout
- Given the screen width is 1920px
- When the analytics page is displayed
- Then metrics are displayed in a grid
- And the trend chart is full width
- And game history appears in a side panel or below charts

#### Scenario: Tablet analytics layout
- Given the screen width is 768px
- When the analytics page is displayed
- Then the layout adjusts to fewer columns
- And charts remain readable

#### Scenario: Mobile analytics layout
- Given the screen width is 375px
- When the analytics page is displayed
- Then metrics stack vertically
- And the chart is scrollable or scaled
- And game history appears below the fold

### Requirement: Navigation
The system must provide easy navigation between game and analytics views.

#### Scenario: Navigate to game from analytics
- Given the analytics page is displayed
- When the user clicks "Play Now" or similar
- Then the user is navigated to the game page
- And a new game can be started

#### Scenario: Navigate to analytics from game
- Given the game page is displayed
- When the user clicks "View Statistics" or similar
- Then the user is navigated to the analytics page

### Requirement: Loading and Empty States
The system must provide appropriate feedback for loading and empty states.

#### Scenario: Loading state while fetching data
- Given the analytics page is loading
- When data is being fetched
- Then loading indicators are shown
- And skeleton screens or placeholders appear

#### Scenario: Empty state for new user
- Given no games have been played
- When the analytics page is displayed
- Then a friendly message encourages playing the first game
- And a "Start Playing" button is displayed

## Cross-References
- Uses: `api-layer` for analytics data
- Uses: `game-analytics` concepts for display logic
- Related to: `frontend-game-ui` for navigation

# Tasks: Create Bowling Game Application

## Task Dependencies

```
task-01 ──┬──> task-02 ──> task-03 ──> task-04 ──> task-06 ──> task-09
          │                                              │
          ├──> task-05 ──────────────────────────────────┤
          │                                              │
          └──> task-07 ──> task-08 ──────────────────────┘

task-10 (independent seeding script)
```

## Implementation Tasks

### [x] [task-01] Initialize Project Structure

Set up the basic project structure for both frontend and backend.

**Deliverables:**
- [x] Create `backend/` directory with Cargo.toml
- [x] Create `frontend/` directory with package.json
- [x] Configure Rust dependencies (actix-web, sqlx, serde, uuid, chrono)
- [x] Configure Node.js dependencies (React, TypeScript, Vite, react-router-dom, axios)
- [x] Set up .gitignore for both projects
- [x] Create README with setup instructions

**Validation:**
- [x] Project structure created
- [x] Configuration files in place

---

### [x] [task-02] Implement Scoring Engine (Rust)

Create the core bowling score calculation logic with comprehensive tests.

**Deliverables:**
- [x] `src/services/scoring.rs` with score calculation functions
- [x] Unit tests for all scenarios: strikes, spares, open frames, 10th frame
- [x] Error types for invalid rolls

**Validation:**
- [x] All unit tests pass (including edge cases)
- [x] Perfect game (300) calculates correctly
- [x] Strike and spare bonus calculations work
- [x] 10th frame special handling verified
- [x] Invalid roll detection works

**Dependencies:** task-01

---

### [x] [task-03] Implement Database Layer (Rust)

Create SQLite database schema and repository layer.

**Deliverables:**
- [x] `migrations/schema.sql` with games and rolls tables
- [x] `src/repository/database.rs` with connection management
- [x] `src/repository/models.rs` with DbGame and DbRoll structs
- [x] CRUD operations for games and rolls
- [x] Database initialization and migration logic

**Validation:**
- [x] Database schema created
- [x] Repository layer implemented with tests

**Dependencies:** task-01

---

### [x] [task-04] Implement Game Service (Rust)

Create the service layer that orchestrates game logic and persistence.

**Deliverables:**
- [x] `src/services/game_service.rs` with game state management
- [x] GameState struct with in-memory game tracking
- [x] Roll validation (pin counts, game completion)
- [x] Integration with scoring engine
- [x] Frame progression logic

**Validation:**
- [x] Games can be created and retrieved
- [x] Rolls are validated and recorded
- [x] Game completion detection works
- [x] Frame-by-frame state is correct

**Dependencies:** task-02, task-03

---

### [x] [task-05] Implement Analytics Service (Rust)

Create the service layer for calculating statistics.

**Deliverables:**
- [x] `src/services/analytics_service.rs`
- [x] Statistics calculations (average, high/low, strike/spare rates)
- [x] Score trends data aggregation
- [x] Frame-level statistics
- [x] Date range filtering support

**Validation:**
- [x] All statistics calculate correctly
- [x] Strike/spare rates match expected values
- [x] Trends return data in correct order

**Dependencies:** task-03

---

### [x] [task-06] Implement API Layer (Rust)

Create the RESTful API endpoints.

**Deliverables:**
- [x] `src/api/routes.rs` with route definitions
- [x] `src/api/handlers/` with game and analytics endpoints
- [x] `src/api/models/` with request/response DTOs
- [x] `src/error.rs` with error types and HTTP mappings
- [x] CORS configuration

**Validation:**
- [x] All endpoints implemented
- [x] Error handling returns proper HTTP codes
- [x] Integration tests for API endpoints

**Dependencies:** task-04, task-05

---

### [x] [task-07] Set Up Frontend Project Structure

Configure the React + TypeScript project with tooling.

**Deliverables:**
- [x] Vite configuration with TypeScript
- [x] ESLint and Prettier configuration
- [x] Tailwind CSS setup
- [x] Folder structure: components/, api/, hooks/, contexts/, types/
- [x] React Router setup
- [x] API client with axios

**Validation:**
- [x] TypeScript types defined
- [x] API client configured
- [x] Routing configured

**Dependencies:** task-01

---

### [x] [task-08] Implement Game UI Components (React)

Create the game interface components.

**Deliverables:**
- [x] `GameBoard.tsx` - Main game container
- [x] `PinDisplay.tsx` - Visual pin representation
- [x] `ScoreSheet.tsx` - Traditional bowling score sheet
- [x] `RollControls.tsx` - Roll input buttons
- [x] `useGameState.ts` - Custom hook for game state
- [x] `GameContext.tsx` - Global game state context

**Validation:**
- [x] All components created
- [x] Game state management implemented
- [x] UI components render correctly

**Dependencies:** task-07

---

### [x] [task-09] Implement Analytics UI Components (React)

Create the analytics dashboard components.

**Deliverables:**
- [x] `Dashboard.tsx` - Main analytics container
- [x] `Statistics.tsx` - Key metrics cards
- [x] `TrendChart.tsx` - Score trend visualization using Recharts
- [x] `GameHistory.tsx` - List of past games
- [x] `FrameStatistics.tsx` - Frame-by-frame breakdown
- [x] `useAnalytics.ts` - Custom hook for analytics data

**Validation:**
- [x] All metrics display components created
- [x] Trend chart renders
- [x] Game history list implemented
- [x] Frame statistics display

**Dependencies:** task-07

---

### [x] [task-10] Create Demo Data Seeding Script

Add a utility script to populate the database with demo games for testing.

**Deliverables:**
- [x] Rust binary to generate realistic game data
- [x] Variety of scores (good, bad, average games)
- [x] Configurable number of demo games
- [x] Documentation for running the seeder

**Validation:**
- [x] Seeder script implemented
- [x] Documented in README

**Dependencies:** task-03

---

### [x] [task-11] Integration Testing

Test the full application end-to-end.

**Deliverables:**
- [x] API integration tests
- [x] Manual testing checklist

**Validation:**
- [x] Integration tests created
- [x] Tests cover main API endpoints

**Dependencies:** task-06, task-08, task-09

---

### [x] [task-12] Documentation and Cleanup

Finalize documentation and polish the application.

**Deliverables:**
- [x] Updated README with setup and usage instructions
- [x] API documentation
- [x] Project structure documented

**Validation:**
- [x] README is clear and complete
- [x] New user can set up and run the app
- [x] All endpoints documented

**Dependencies:** task-11

---

## Summary

All 12 tasks completed successfully. The bowling game application is now fully implemented with:

### Backend (Rust)
- Scoring engine with comprehensive tests
- SQLite database layer
- Game and analytics services
- RESTful API with CORS
- Demo data seeder

### Frontend (React + TypeScript)
- Game UI with pin display and score sheet
- Roll controls with validation
- Analytics dashboard with charts
- Game history
- Frame statistics

### Files Created
- Backend: 20+ Rust files
- Frontend: 15+ TypeScript/React files
- Configuration: Cargo.toml, package.json, vite config, etc.
- Tests: Unit and integration tests
- Documentation: Complete README

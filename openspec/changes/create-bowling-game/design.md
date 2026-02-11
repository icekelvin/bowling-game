# Design: Bowling Game Application

## Overview

This document outlines the architectural design for the bowling game application. The system is split into a ReactJS/TypeScript frontend and Rust backend, connected via a RESTful API, with SQLite for persistence.

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                         Browser                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │                    React Frontend                           │ │
│  │  ┌──────────────────┐  ┌───────────────────┐              │ │
│  │  │   Game UI        │  │   Analytics UI    │              │ │
│  │  │  - Pin display   │  │  - Statistics     │              │ │
│  │  │  - Score sheet   │  │  - Trends/charts  │              │ │
│  │  │  - Controls      │  │  - Game history   │              │ │
│  │  └────────┬─────────┘  └────────┬──────────┘              │ │
│  │           │                     │                          │ │
│  │           └──────────┬──────────┘                          │ │
│  │                      │                                     │ │
│  │              ┌───────▼────────┐                            │ │
│  │              │  API Client    │                            │ │
│  │              │  (fetch/axios) │                            │ │
│  │              └───────┬────────┘                            │ │
│  └──────────────────────┼────────────────────────────────────┘ │
└─────────────────────────┼───────────────────────────────────────┘
                          │ HTTP/JSON
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Rust Backend Server                          │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │                    API Layer (Routes)                       │ │
│  │  POST /api/games           - Start new game               │ │
│  │  GET  /api/games/:id       - Get game state               │ │
│  │  POST /api/games/:id/roll  - Record a roll                │ │
│  │  GET  /api/games           - List all games               │ │
│  │  GET  /api/analytics       - Get statistics               │ │
│  └────────────────────┬───────────────────────────────────────┘ │
│                       │                                          │
│  ┌────────────────────▼───────────────────────────────────────┐ │
│  │                    Service Layer                            │ │
│  │  ┌──────────────────┐  ┌───────────────────┐              │ │
│  │  │  GameService     │  │  AnalyticsService │              │ │
│  │  │  - Game state mgmt│  │  - Statistics    │              │ │
│  │  │  - Roll handling │  │  - Trends        │              │ │
│  │  │  - Validation    │  │  - Aggregation   │              │ │
│  │  └────────┬─────────┘  └────────┬──────────┘              │ │
│  └───────────┼──────────────────────┼────────────────────────┘ │
│              │                      │                            │
│  ┌───────────▼──────────┐  ┌───────▼──────────┐                │
│  │  Scoring Engine      │  │  Repository      │                │
│  │  - Score calculation │  │  - SQLite access │                │
│  │  - Strike/spare      │  │  - CRUD ops      │                │
│  │  - 10th frame logic  │  │  - Queries       │                │
│  └──────────────────────┘  └──────────────────┘                │
└─────────────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│                      SQLite Database                            │
│  games table              |  rolls table                        │
│  - id (PK)               |  - id (PK)                          │
│  - started_at            |  - game_id (FK)                     │
│  - completed_at          |  - frame_number                     │
│  - final_score           |  - roll_number                      │
│  - is_complete           |  - pins_knocked                     │
└─────────────────────────────────────────────────────────────────┘
```

## Component Design

### Backend (Rust)

#### Directory Structure
```
backend/
├── Cargo.toml
├── src/
│   ├── main.rs              # Server entry point
│   ├── lib.rs
│   ├── api/
│   │   ├── mod.rs
│   │   ├── routes.rs        # Route definitions
│   │   ├── handlers/        # Request handlers
│   │   │   ├── mod.rs
│   │   │   ├── games.rs
│   │   │   └── analytics.rs
│   │   └── models/          # Request/response DTOs
│   │       ├── mod.rs
│   │       ├── game.rs
│   │       └── analytics.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── game_service.rs  # Game logic & state management
│   │   ├── scoring.rs       # Score calculation engine
│   │   └── analytics_service.rs
│   ├── repository/
│   │   ├── mod.rs
│   │   ├── database.rs      # SQLite connection
│   │   └── models.rs        # Database models
│   └── error.rs             # Error types
└── migrations/
    └── schema.sql
```

#### Key Data Structures

```rust
// Game state (in-memory during play)
pub struct GameState {
    pub id: Uuid,
    pub frames: Vec<Frame>,
    pub current_frame: usize, // 0-9
    pub roll_in_frame: u8,    // 1, 2, or 3 (for 10th frame)
    pub is_complete: bool,
}

pub struct Frame {
    pub rolls: Vec<u8>,      // Pins knocked down per roll
    pub score: Option<u16>,  // Calculated score (None if pending)
}

// Database models
pub struct DbGame {
    pub id: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub final_score: Option<u16>,
    pub is_complete: bool,
}

pub struct DbRoll {
    pub id: i64,
    pub game_id: String,
    pub frame_number: u8,    // 1-10
    pub roll_number: u8,     // 1-3
    pub pins_knocked: u8,    // 0-10
}
```

#### Scoring Engine

The scoring engine handles the complexity of strikes and spares:

```rust
pub fn calculate_game_score(rolls: &[u8]) -> Result<u16, ScoringError> {
    let mut score = 0;
    let mut roll_index = 0;

    for frame in 0..10 {
        if is_strike(rolls, roll_index) {
            score += 10 + strike_bonus(rolls, roll_index);
            roll_index += 1;
        } else if is_spare(rolls, roll_index) {
            score += 10 + spare_bonus(rolls, roll_index);
            roll_index += 2;
        } else {
            score += sum_frame(rolls, roll_index);
            roll_index += 2;
        }
    }

    Ok(score)
}
```

**Key design decisions:**
- Scoring is recalculated from rolls for consistency
- Frame-by-frame scoring with lookahead for bonuses
- Validation ensures rolls are valid (0-10 pins, cannot exceed remaining pins)
- 10th frame has special handling for bonus rolls

### Frontend (React + TypeScript)

#### Directory Structure
```
frontend/
├── package.json
├── tsconfig.json
├── vite.config.ts
├── src/
│   ├── main.tsx
│   ├── App.tsx
│   ├── api/
│   │   ├── client.ts        # HTTP client wrapper
│   │   └── types.ts         # Shared TypeScript types
│   ├── components/
│   │   ├── Game/
│   │   │   ├── GameBoard.tsx        # Main game container
│   │   │   ├── PinDisplay.tsx       # Visual pin representation
│   │   │   ├── ScoreSheet.tsx       # Frame-by-frame scores
│   │   │   └── RollControls.tsx     # Buttons to record roll
│   │   └── Analytics/
│   │       ├── Dashboard.tsx        # Main analytics view
│   │       ├── Statistics.tsx       # Key metrics cards
│   │       ├── TrendChart.tsx       # Score over time chart
│   │       └── GameHistory.tsx      # List of past games
│   ├── hooks/
│   │   ├── useGameState.ts          # Game state management
│   │   └── useAnalytics.ts          # Analytics data fetching
│   ├── contexts/
│   │   └── GameContext.tsx          # Global game state
│   └── types/
│       └── game.ts                  # Type definitions
```

#### State Management

Using React Context for global state:

```typescript
interface GameContextType {
  gameState: GameState | null;
  currentGameId: string | null;
  startNewGame: () => Promise<void>;
  recordRoll: (pins: number) => Promise<void>;
  refreshGame: () => Promise<void>;
}
```

**Design considerations:**
- Optimistic UI updates for rolls (update UI immediately, rollback on error)
- Backend remains the source of truth for scoring
- Clear separation between UI state and game state

## API Design

### RESTful Endpoints

| Method | Path | Description | Request | Response |
|--------|------|-------------|---------|----------|
| POST | `/api/games` | Create new game | - | `Game` |
| GET | `/api/games/:id` | Get game state | - | `Game` |
| POST | `/api/games/:id/roll` | Record a roll | `{ pins: number }` | `Game` |
| GET | `/api/games` | List all games | Query params | `Game[]` |
| GET | `/api/analytics` | Get statistics | - | `Analytics` |

### Data Models

```typescript
// Game
interface Game {
  id: string;
  startedAt: string;  // ISO 8601
  completedAt: string | null;
  finalScore: number | null;
  isComplete: boolean;
  frames: Frame[];
  currentFrame: number;
}

interface Frame {
  frameNumber: number;  // 1-10
  rolls: number[];      // Pins knocked down
  score: number | null; // null if pending bonuses
  isStrike: boolean;
  isSpare: boolean;
}

// Analytics
interface Analytics {
  totalGames: number;
  averageScore: number;
  highScore: number;
  lowScore: number;
  strikeRate: number;      // percentage
  spareRate: number;       // percentage
  scoresOverTime: ScoreOverTime[];
}

interface ScoreOverTime {
  gameId: string;
  date: string;
  score: number;
}
```

## Database Schema

```sql
-- Games table
CREATE TABLE games (
    id TEXT PRIMARY KEY,
    started_at TEXT NOT NULL,  -- ISO 8601 timestamp
    completed_at TEXT,
    final_score INTEGER,
    is_complete BOOLEAN NOT NULL DEFAULT 0
);

-- Rolls table
CREATE TABLE rolls (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL,
    frame_number INTEGER NOT NULL,  -- 1-10
    roll_number INTEGER NOT NULL,   -- 1-3
    pins_knocked INTEGER NOT NULL,  -- 0-10
    created_at TEXT NOT NULL,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

-- Indexes for performance
CREATE INDEX idx_games_completed ON games(completed_at);
CREATE INDEX idx_rolls_game ON rolls(game_id);
CREATE INDEX idx_rolls_frame ON rolls(game_id, frame_number);
```

## Technology Choices

### Backend Framework: Actix-Web

**Rationale:**
- Well-established, high-performance async framework
- Good TypeScript-like type safety with Rust
- Built-in JSON handling with Serde
- Active community and good documentation

### Frontend: React + Vite + TypeScript

**Rationale:**
- React: Industry standard, large ecosystem
- Vite: Fast dev server, optimized builds
- TypeScript: Type safety reduces bugs
- shadcn/ui + Tailwind: Modern, accessible components without heavy framework

### Database: SQLite

**Rationale:**
- Single-user app doesn't need separate database server
- Zero configuration, file-based storage
- Excellent Rust support via `rusqlite` or `sqlx`
- Easy to backup/transfer

## Security Considerations

1. **Input Validation**: All rolls validated (0-10, cannot exceed standing pins)
2. **SQL Injection**: Use parameterized queries (sqlx or rusqlite prepared statements)
3. **CORS**: Configure appropriately for development/production
4. **Rate Limiting**: Optional - consider if exposing to network

## Error Handling Strategy

### Backend Errors

```rust
pub enum ApiError {
    GameNotFound,
    GameAlreadyComplete,
    InvalidRoll { message: String },
    DatabaseError,
    InternalError,
}

impl ResponseError for ApiError {
    // Map to HTTP status codes
    // GameNotFound -> 404
    // InvalidRoll -> 400
    // etc.
}
```

### Frontend Error Handling

- Display user-friendly error messages
- Retry for transient failures
- Clear error state on new actions

## Testing Strategy

### Backend Tests
1. **Unit Tests**: Scoring engine (all edge cases)
2. **Integration Tests**: API endpoints with test database
3. **Property Tests**: Random roll sequences validate scoring invariants

### Frontend Tests
1. **Component Tests**: React Testing Library for UI components
2. **Hook Tests**: Custom hook testing with testing utilities
3. **E2E Tests**: Optional Playwright tests for full user flows

## Trade-offs Discussed

### 1. Game State: In-Memory vs Database
**Decision**: Hybrid approach
- Active game state in memory (fast access)
- All rolls persisted to database (recovery possible)
- Simplifies 10th frame special handling

### 2. Score Calculation: Client vs Server
**Decision**: Server-side only
- Source of truth is backend
- Prevents manipulation/corruption
- Frontend displays what backend returns

### 3. Frontend State Management: Context vs Redux
**Decision**: React Context API
- Simpler for single-user app
- Less boilerplate
- Sufficient for our state complexity

## Deployment Considerations

### Development
- Frontend: Vite dev server on port 5173
- Backend: Actix on port 8080
- CORS enabled for localhost

### Production
- Frontend: Static build served by backend or CDN
- Backend: Single binary deployment
- Database: SQLite file in data directory

## Future Extensibility

The architecture supports future additions:
- Multiplayer: Add `players` table and `game_player` junction
- Authentication: Add `users` table, foreign keys to games
- Alternative game modes: Add `game_type` enum to games
- Replay: Rolls table already stores all roll data

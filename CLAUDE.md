# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A web-based bowling game application with ReactJS/TypeScript frontend and Rust backend. Users play bowling games with standard 10-pin scoring rules and track performance analytics over time.

**Tech Stack:**
- Frontend: React + TypeScript + Vite + Tailwind CSS
- Backend: Rust + Actix-web + SQLx
- Database: SQLite

## Commands

### Backend (in `backend/`)

```bash
cargo run              # Start server at http://127.0.0.1:8080
cargo test             # Run unit and integration tests
cargo fmt              # Format code
cargo clippy           # Lint code
cargo run --bin seed N # Seed database with N demo games
```

### Frontend (in `frontend/`)

```bash
npm install            # Install dependencies
npm run dev            # Start dev server at http://localhost:5173
npm run build          # Build for production
npm run lint           # Run ESLint
npm run format         # Format with Prettier
```

## Architecture

### Backend Structure (Layered Architecture)

```
backend/src/
├── main.rs           # Server entry point, database init
├── lib.rs            # Module exports for testing
├── api/              # API layer
│   ├── routes.rs     # Route definitions
│   ├── handlers.rs   # Request handlers
│   └── models.rs     # Request/response DTOs
├── services/         # Business logic
│   ├── game_service.rs    # Game orchestration
│   ├── scoring.rs         # Pure scoring engine (no side effects)
│   └── analytics_service.rs
└── repository/       # Data access
    └── database.rs   # SQLite operations
```

Key pattern: Scoring is calculated server-side only (prevents manipulation). The scoring engine (`services/scoring.rs`) is pure logic with no database dependencies.

### Frontend Structure (Component-based)

```
frontend/src/
├── api/client.ts     # API client abstraction
├── components/
│   ├── Game/         # Game UI (GameBoard, PinDisplay, ScoreSheet, RollControls)
│   └── Analytics/    # Analytics UI (Dashboard, Statistics, TrendChart, GameHistory)
├── contexts/         # React Context for global state
├── hooks/            # Custom React hooks
└── types/            # TypeScript type definitions
```

### API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/games` | Create a new game |
| GET | `/api/games` | List all games |
| GET | `/api/games/:id` | Get a game by ID |
| POST | `/api/games/:id/roll` | Record a roll |
| GET | `/api/analytics` | Get overall statistics |
| GET | `/api/analytics/frames` | Get frame-by-frame stats |
| GET | `/health` | Health check |

## Bowling Scoring Rules

- 10 frames per game, up to 2 rolls per frame (except 10th)
- **Strike**: All 10 pins on first roll → 10 + next 2 rolls
- **Spare**: All 10 pins in 2 rolls → 10 + next 1 roll
- **Open frame**: Fewer than 10 pins → total pins knocked
- **10th frame**: Up to 3 rolls if strike or spare
- Maximum score: 300 (12 consecutive strikes)

## Database Schema

SQLite with two tables:
- `games`: id, started_at, completed_at, final_score, is_complete
- `rolls`: id, game_id, frame_number, roll_number, pins_knocked, created_at

## Configuration

Backend `.env`:
- `PORT` (default: 8080)
- `HOST` (default: 127.0.0.1)
- `DATABASE_URL` (default: sqlite::memory:)
- `FRONTEND_URL` (default: http://localhost:5173)

Frontend proxy in `vite.config.ts` forwards `/api` to backend.

## Code Conventions

- **Rust**: snake_case, Result types for errors, `#[cfg(test)]` for unit tests
- **TypeScript**: camelCase, functional components with hooks
- **Testing**: Backend uses `cargo test`; frontend has no test framework configured

## OpenSpec

This project uses OpenSpec for spec-driven development. See `openspec/AGENTS.md` for creating change proposals and managing specs.

Key commands:
```bash
openspec list              # List active changes
openspec list --specs      # List capabilities
openspec validate <id> --strict --no-interactive  # Validate a change
```

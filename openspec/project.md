# Project Context

## Purpose
A web-based bowling game application that allows users to simulate playing bowling with realistic 10-pin scoring rules. The app provides an interactive game interface and comprehensive analytics to track performance over time.

## Tech Stack
- **Frontend**: ReactJS with TypeScript
- **Backend**: Rust (web framework and services)
- **Database**: SQLite for data persistence
- **API**: RESTful API for frontend-backend communication

## Project Conventions

### Code Style
- **Rust**: Follow `rustfmt` and `clippy` conventions, use Result types for error handling
- **TypeScript/React**: ESLint + Prettier configuration, functional components with hooks
- **Naming**: camelCase for TypeScript, snake_case for Rust

### Architecture Patterns
- **Frontend**: Component-based architecture with state management (Context API or similar)
- **Backend**: Layered architecture (handlers → services → repository)
- **API**: RESTful design with JSON payloads

### Testing Strategy
- **Rust**: Unit tests with `cargo test`, integration tests for API endpoints
- **TypeScript**: Unit tests with Vitest/Jest, component tests with React Testing Library
- **E2E**: Optional API integration tests

### Git Workflow
- Feature branches for development
- Descriptive commit messages following conventional commits
- Main branch for production-ready code

## Domain Context

### Bowling Scoring Rules (Standard 10-Pin)
- A game consists of **10 frames**
- Each frame allows up to **2 rolls** (except 10th frame)
- **Strike**: All 10 pins knocked down on first roll (score = 10 + next 2 rolls)
- **Spare**: All 10 pins knocked down using both rolls (score = 10 + next 1 roll)
- **Open frame**: Fewer than 10 pins knocked down (score = total pins knocked down)
- **10th frame**: Can earn up to 3 rolls if strike or spare is achieved
- Maximum possible score: **300** (perfect game: 12 strikes)

### Game State
- Game in progress: tracking current frame, rolls, and pins
- Completed game: final score calculated and stored

## Important Constraints
- Single-player only (no multiplayer or real-time competition)
- All game data stored locally in SQLite
- Backend must validate all scoring calculations
- Frontend provides visual feedback for game actions

## External Dependencies
- None for core functionality (self-contained application)

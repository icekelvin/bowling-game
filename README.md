# Bowling Game Application

A web-based bowling game application with a ReactJS/TypeScript frontend and Rust backend. Play bowling games with standard 10-pin scoring rules and track your performance over time.

## Features

- Interactive bowling gameplay with standard 10-pin scoring rules
- Visual pin display showing standing pins
- Traditional bowling score sheet
- Comprehensive analytics dashboard
  - Average, high, and low scores
  - Strike and spare rates
  - Score trends over time
  - Frame-by-frame statistics
  - Game history
- Persistent game storage (SQLite)

## Tech Stack

- **Frontend**: ReactJS + TypeScript + Vite + Tailwind CSS + Recharts
- **Backend**: Rust + Actix-web + SQLx
- **Database**: SQLite

## Prerequisites

- Rust (1.70+)
- Node.js (18+)
- npm or yarn

## Quick Start

### Backend Setup

1. Navigate to the backend directory:
```bash
cd backend
```

2. Copy environment file:
```bash
cp .env.example .env
```

3. (Optional) Seed the database with demo games:
```bash
cargo run --bin seed 50
```

4. Run the backend server:
```bash
cargo run
```

The API will be available at `http://127.0.0.1:8080`

### Frontend Setup

1. Navigate to the frontend directory:
```bash
cd frontend
```

2. Install dependencies:
```bash
npm install
```

3. Run the development server:
```bash
npm run dev
```

The app will be available at `http://localhost:5173`

## Running Tests

### Backend Tests
```bash
cd backend
cargo test
```

### Frontend Tests
```bash
cd frontend
npm run test
```

## API Endpoints

### Games

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/games` | Create a new game |
| GET | `/api/games` | List all games |
| GET | `/api/games/:id` | Get a game by ID |
| POST | `/api/games/:id/roll` | Record a roll |

### Analytics

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/analytics` | Get overall statistics |
| GET | `/api/analytics/frames` | Get frame-by-frame stats |

### Health

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |

## Scoring Rules

The game follows standard 10-pin bowling rules:

- A game consists of **10 frames**
- Each frame allows up to **2 rolls** (except the 10th frame)
- **Strike**: All 10 pins knocked down on the first roll (score = 10 + next 2 rolls)
- **Spare**: All 10 pins knocked down using both rolls (score = 10 + next 1 roll)
- **Open frame**: Fewer than 10 pins knocked down (score = total pins knocked down)
- **10th frame**: Can earn up to 3 rolls if strike or spare is achieved
- Maximum possible score: **300** (perfect game: 12 strikes)

## Project Structure

```
.
├── backend/               # Rust backend
│   ├── migrations/        # Database migrations
│   │   └── schema.sql    # Database schema
│   └── src/
│       ├── api/          # API handlers, routes, models
│       ├── services/     # Business logic (scoring, game, analytics)
│       ├── repository/   # Database layer
│       ├── bin/          # Utility binaries (seeder)
│       ├── main.rs       # Server entry point
│       └── lib.rs        # Library exports
├── frontend/             # React frontend
│   ├── src/
│   │   ├── api/         # API client
│   │   ├── components/  # React components
│   │   │   ├── Game/    # Game UI components
│   │   │   └── Analytics/ # Analytics UI components
│   │   ├── contexts/    # React contexts
│   │   ├── hooks/       # Custom hooks
│   │   ├── types/       # TypeScript types
│   │   ├── App.tsx      # Main app component
│   │   └── main.tsx     # Entry point
│   ├── index.html
│   ├── package.json
│   ├── vite.config.ts
│   └── tailwind.config.js
└── README.md
```

## Development

### Backend Development

- Run with auto-reload: `cargo watch -x run`
- Run tests: `cargo test`
- Format code: `cargo fmt`
- Lint code: `cargo clippy`

### Frontend Development

- Run dev server: `npm run dev`
- Build for production: `npm run build`
- Run linter: `npm run lint`
- Format code: `npm run format`

## Configuration

### Backend Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8080 | Server port |
| `HOST` | 127.0.0.1 | Server host |
| `DATABASE_URL` | sqlite://bowling.db | Database path |
| `FRONTEND_URL` | http://localhost:5173 | CORS origin |

### Frontend Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `VITE_API_URL` | /api | Backend API URL |

## License

MIT

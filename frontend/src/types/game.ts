// Game types

export interface Frame {
  frame_number: number
  rolls: number[]
  score: number | null
  is_strike: boolean
  is_spare: boolean
}

export interface Game {
  id: string
  started_at: string
  completed_at: string | null
  final_score: number | null
  is_complete: boolean
  frames: Frame[]
  current_frame: number
}

export interface GameSummary {
  id: string
  started_at: string
  completed_at: string | null
  final_score: number | null
  is_complete: boolean
}

export interface RollRequest {
  pins: number
}

export interface ErrorResponse {
  error: string
  code: string
}

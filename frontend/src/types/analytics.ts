// Analytics types

export interface Analytics {
  total_games: number
  average_score: number
  high_score: number
  low_score: number
  strike_rate: number
  spare_rate: number
  scores_over_time: ScoreOverTime[]
}

export interface ScoreOverTime {
  game_id: string
  date: string
  score: number
}

export interface FrameStats {
  frame_number: number
  average_score: number
  strikes: number
  spares: number
  total_frames: number
}

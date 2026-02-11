import axios, { AxiosError } from 'axios'
import type { Game, GameSummary, RollRequest, ErrorResponse, Analytics, FrameStats } from '@/types'

const API_BASE_URL = import.meta.env.VITE_API_URL || '/api'

const api = axios.create({
  baseURL: API_BASE_URL,
  headers: {
    'Content-Type': 'application/json',
  },
})

// Extract error message from API response
export function getApiError(error: unknown): string {
  if (axios.isAxiosError(error)) {
    const data = (error as AxiosError<ErrorResponse>).response?.data
    return data?.error || error.message
  }
  return 'An unexpected error occurred'
}

// Games API
export async function createGame(): Promise<Game> {
  const response = await api.post<Game>('/games')
  return response.data
}

export async function getGame(id: string): Promise<Game> {
  const response = await api.get<Game>(`/games/${id}`)
  return response.data
}

export async function recordRoll(id: string, roll: RollRequest): Promise<Game> {
  const response = await api.post<Game>(`/games/${id}/roll`, roll)
  return response.data
}

export async function listGames(completeOnly = false): Promise<GameSummary[]> {
  const response = await api.get<GameSummary[]>('/games', {
    params: { complete: completeOnly },
  })
  return response.data
}

// Analytics API
export async function getAnalytics(): Promise<Analytics> {
  const response = await api.get<Analytics>('/analytics')
  return response.data
}

export async function getFrameStats(): Promise<FrameStats[]> {
  const response = await api.get<FrameStats[]>('/analytics/frames')
  return response.data
}

// Health check
export async function healthCheck(): Promise<{ status: string; service: string }> {
  const response = await api.get('/health')
  return response.data
}

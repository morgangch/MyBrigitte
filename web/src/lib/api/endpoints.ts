// Une fonction par route de docs/API.md. Les pages n'appellent pas fetch directement.
import { apiRequest, apiResponse, buildUrl, refreshAccessToken, setAccessToken, type TokenResponse } from './client.ts'
import type {
  Alert,
  DayStats,
  Me,
  NewTeam,
  NewUser,
  Page,
  Presence,
  Role,
  ScheduleDay,
  Stats,
  StatsComparison,
  Team,
  TeamStats,
  User,
  WeekStats,
  WorkPolicy,
  WorkSession,
} from '../../types/api.ts'

export type Period = { from: string; to: string }

// Assez pour une semaine ou un mois de pointages ; le backend refuse au-delà de 200.
const MAX_LIMIT = 200

// ---------- Auth ----------

export async function login(email: string, password: string) {
  const tokens = await apiRequest<TokenResponse>('/auth/login', {
    method: 'POST',
    body: { email, password },
    auth: false,
  })
  setAccessToken(tokens.access_token)
  return tokens
}

export const refresh = refreshAccessToken

export async function logout() {
  try {
    await apiRequest<void>('/auth/logout', { method: 'POST', auth: false })
  } finally {
    setAccessToken(null)
  }
}

// GET /auth/microsoft répond 302 vers Microsoft, ou 404 si la connexion Microsoft n'est pas
// configurée. On vérifie d'abord sans suivre la redirection, pour ne pas afficher un JSON brut.
export const MICROSOFT_LOGIN_URL = buildUrl('/auth/microsoft')

export async function isMicrosoftLoginAvailable() {
  try {
    const response = await fetch(MICROSOFT_LOGIN_URL, { redirect: 'manual', credentials: 'same-origin' })
    return response.type === 'opaqueredirect' || (response.status >= 300 && response.status < 400)
  } catch {
    return false
  }
}

// ---------- Moi ----------

export type UpdateMe = { first_name?: string; last_name?: string; phone_number?: string | null }
export type ChangePassword = { current_password?: string; new_password: string }

export const getMe = (signal?: AbortSignal) => apiRequest<Me>('/me', { signal })
export const updateMe = (body: UpdateMe) => apiRequest<Me>('/me', { method: 'PATCH', body })
export const changePassword = (body: ChangePassword) => apiRequest<void>('/me/password', { method: 'POST', body })
export const deleteMe = () => apiRequest<void>('/me', { method: 'DELETE' })

export const clockIn = () => apiRequest<WorkSession>('/me/clock-in', { method: 'POST' })
export const clockOut = () => apiRequest<WorkSession>('/me/clock-out', { method: 'POST' })

export const getMyWorkSessions = (period: Period, signal?: AbortSignal) =>
  apiRequest<Page<WorkSession>>('/me/work-sessions', { query: { ...period, limit: MAX_LIMIT }, signal })
export const getMySchedule = (period: Period, signal?: AbortSignal) =>
  apiRequest<ScheduleDay[]>('/me/schedule', { query: period, signal })
export const getMyWorkPolicy = (signal?: AbortSignal) => apiRequest<WorkPolicy>('/me/work-policy', { signal })
export const getMyStats = (period: Period, signal?: AbortSignal) =>
  apiRequest<Stats>('/me/stats', { query: period, signal })
export const getMyDailyStats = (period: Period, signal?: AbortSignal) =>
  apiRequest<DayStats[]>('/me/stats', { query: { ...period, group_by: 'day' }, signal })

// ---------- Utilisateurs (manager) ----------

export type UserQuery = {
  team_id?: string
  role?: Role
  is_active?: boolean
  q?: string
  limit?: number
  offset?: number
}

export type UpdateUser = {
  first_name?: string
  last_name?: string
  email?: string
  phone_number?: string | null
  role?: Role
  team_id?: string
  is_active?: boolean
}

export const listUsers = (query: UserQuery = {}, signal?: AbortSignal) =>
  apiRequest<Page<User>>('/users', { query: { limit: MAX_LIMIT, ...query }, signal })
export const getUser = (id: string, signal?: AbortSignal) =>
  apiRequest<User>(`/users/${encodeURIComponent(id)}`, { signal })
export const createUser = (body: NewUser) => apiRequest<User>('/users', { method: 'POST', body })
export const updateUser = (id: string, body: UpdateUser) =>
  apiRequest<User>(`/users/${encodeURIComponent(id)}`, { method: 'PATCH', body })
export const deactivateUser = (id: string) =>
  apiRequest<void>(`/users/${encodeURIComponent(id)}`, { method: 'DELETE' })

// ---------- Équipes (manager) ----------

export const listTeams = (signal?: AbortSignal) =>
  apiRequest<Page<Team>>('/teams', { query: { limit: MAX_LIMIT }, signal })
export const getTeam = (id: string, signal?: AbortSignal) =>
  apiRequest<Team>(`/teams/${encodeURIComponent(id)}`, { signal })
export const createTeam = (body: NewTeam) => apiRequest<Team>('/teams', { method: 'POST', body })

// ---------- Présence, statistiques et rapports (manager) ----------

type ScopedPeriod = Period & { team_id?: string }

export const getPresence = (query: { date?: string; team_id?: string } = {}, signal?: AbortSignal) =>
  apiRequest<Presence[]>('/presence', { query, signal })
export const getStatsComparison = (query: ScopedPeriod, signal?: AbortSignal) =>
  apiRequest<StatsComparison>('/stats', { query: { ...query, compare: 'previous' }, signal })
export const getWeeklyStats = (query: ScopedPeriod, signal?: AbortSignal) =>
  apiRequest<WeekStats[]>('/stats', { query: { ...query, group_by: 'week' }, signal })
export const getTeamStats = (query: ScopedPeriod, signal?: AbortSignal) =>
  apiRequest<TeamStats[]>('/stats', { query: { ...query, group_by: 'team' }, signal })
export const listAlerts = (query: ScopedPeriod, signal?: AbortSignal) =>
  apiRequest<Page<Alert>>('/alerts', { query: { ...query, limit: MAX_LIMIT }, signal })

export async function exportWorkSessions(query: ScopedPeriod) {
  const response = await apiResponse('/export/work-sessions', { query: { ...query, format: 'csv' } })
  return response.blob()
}

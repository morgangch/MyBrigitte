// Client HTTP de l'API (docs/API.md).
//
// Le front appelle toujours `/api/...` sur sa propre origine : le proxy nginx (Docker) ou le proxy
// de Vite (`bun run dev`) transmet au backend sans le préfixe. Pas de requête cross-origin, donc
// pas de CORS, et le cookie du refresh token (HttpOnly, SameSite=Strict, Path=/api/auth) suit.
//
// L'access token reste en mémoire (jamais dans localStorage) : au chargement de la page, on en
// redemande un avec le cookie, via POST /auth/refresh.

const API_BASE = '/api'

export type ApiErrorBody = {
  error: { code: string; message: string; fields?: Record<string, string> }
}

// Codes ajoutés par le client, en plus de ceux du backend :
// - network : serveur injoignable ou réponse illisible (proxy en 502, backend arrêté…)
// - not_implemented : la route n'existe pas encore côté backend (404 ou 405 sans corps ApiError)
export class ApiError extends Error {
  readonly status: number
  readonly code: string
  readonly fields: Record<string, string>

  constructor(status: number, code: string, message: string, fields: Record<string, string> = {}) {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.code = code
    this.fields = fields
  }
}

export type TokenResponse = {
  access_token: string
  token_type: 'Bearer'
  expires_in: number
}

type QueryValue = string | number | boolean | null | undefined

export type RequestOptions = {
  method?: 'GET' | 'POST' | 'PATCH' | 'DELETE'
  query?: Record<string, QueryValue>
  body?: unknown
  signal?: AbortSignal
  // false : pas d'access token ni de nouvel essai après un refresh (routes /auth/*)
  auth?: boolean
}

let accessToken: string | null = null
let unauthorizedListener: (() => void) | null = null

export function setAccessToken(token: string | null) {
  accessToken = token
}

// Appelé quand la session est perdue (refresh refusé) : l'AuthProvider renvoie vers /login.
export function onUnauthorized(listener: (() => void) | null) {
  unauthorizedListener = listener
}

export function buildUrl(path: string, query?: Record<string, QueryValue>) {
  const params = new URLSearchParams()
  for (const [key, value] of Object.entries(query ?? {})) {
    if (value !== undefined && value !== null && value !== '') params.set(key, String(value))
  }
  const search = params.toString()
  return `${API_BASE}${path}${search ? `?${search}` : ''}`
}

async function toApiError(response: Response): Promise<ApiError> {
  let body: unknown = null
  try {
    body = await response.json()
  } catch {
    // Corps vide ou HTML (page d'erreur nginx) : traité plus bas
  }
  const error = (body as ApiErrorBody | null)?.error
  if (error && typeof error.code === 'string') {
    return new ApiError(response.status, error.code, error.message, error.fields)
  }
  if (response.status === 404 || response.status === 405 || response.status === 501) {
    return new ApiError(response.status, 'not_implemented', 'Route not available on this server')
  }
  if (response.status === 401) return new ApiError(401, 'unauthenticated', 'Authentication required')
  return new ApiError(response.status, 'network', `Unexpected response (HTTP ${response.status})`)
}

async function send(path: string, options: RequestOptions, withToken: boolean) {
  const headers: Record<string, string> = { Accept: 'application/json' }
  if (options.body !== undefined) headers['Content-Type'] = 'application/json'
  if (withToken && accessToken) headers.Authorization = `Bearer ${accessToken}`

  try {
    return await fetch(buildUrl(path, options.query), {
      method: options.method ?? 'GET',
      headers,
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
      credentials: 'same-origin',
      signal: options.signal,
    })
  } catch (error) {
    if (error instanceof DOMException && error.name === 'AbortError') throw error
    throw new ApiError(0, 'network', 'Server unreachable')
  }
}

// Un refresh token ne sert qu'une fois : le backend révoque toutes les sessions s'il en voit un
// réutilisé. Deux refresh en parallèle (StrictMode, plusieurs requêtes en 401, plusieurs onglets)
// fermeraient donc la session. Dans l'onglet, les appels partagent la même promesse ; entre
// onglets, un verrou Web Locks les fait passer l'un après l'autre, chacun avec le dernier cookie.
let refreshPromise: Promise<TokenResponse> | null = null

async function requestRefresh(): Promise<TokenResponse> {
  const response = await send('/auth/refresh', { method: 'POST' }, false)
  if (!response.ok) throw await toApiError(response)
  return (await response.json()) as TokenResponse
}

export function refreshAccessToken(): Promise<TokenResponse> {
  if (!refreshPromise) {
    const run = () => requestRefresh()
    const locked = typeof navigator !== 'undefined' && navigator.locks
      ? navigator.locks.request('mybrigitte-auth-refresh', run)
      : run()
    refreshPromise = locked
      .then((tokens) => {
        setAccessToken(tokens.access_token)
        return tokens
      })
      .finally(() => {
        refreshPromise = null
      })
  }
  return refreshPromise
}

// Envoie la requête ; sur un 401, renouvelle l'access token une fois puis réessaie.
export async function apiResponse(path: string, options: RequestOptions = {}): Promise<Response> {
  const withAuth = options.auth !== false
  let response = await send(path, options, withAuth)

  if (response.status === 401 && withAuth) {
    try {
      await refreshAccessToken()
    } catch {
      setAccessToken(null)
      unauthorizedListener?.()
      throw await toApiError(response)
    }
    response = await send(path, options, true)
    if (response.status === 401) {
      setAccessToken(null)
      unauthorizedListener?.()
    }
  }

  if (!response.ok) throw await toApiError(response)
  return response
}

export async function apiRequest<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const response = await apiResponse(path, options)
  if (response.status === 204) return undefined as T
  try {
    return (await response.json()) as T
  } catch {
    throw new ApiError(response.status, 'network', 'Unreadable server response')
  }
}

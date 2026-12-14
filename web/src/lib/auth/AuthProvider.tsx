import { useCallback, useEffect, useMemo, useState, type ReactNode } from 'react'
import { onUnauthorized, setAccessToken } from '../api/client.ts'
import * as api from '../api/endpoints.ts'
import type { Me } from '../../types/api.ts'
import { AuthContext, type AuthContextValue, type AuthState } from './AuthContext.ts'

const ANONYMOUS: AuthState = { status: 'anonymous', me: null }

export default function AuthProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState<AuthState>({ status: 'loading', me: null })

  // Au chargement : le cookie du refresh token donne un access token, puis GET /me.
  // C'est aussi ce qui connecte l'utilisateur au retour de Microsoft (le callback pose le cookie).
  useEffect(() => {
    let cancelled = false
    api
      .refresh()
      .then(() => api.getMe())
      .then((me) => {
        if (!cancelled) setState({ status: 'authenticated', me })
      })
      .catch(() => {
        setAccessToken(null)
        if (!cancelled) setState(ANONYMOUS)
      })
    return () => {
      cancelled = true
    }
  }, [])

  // Refresh refusé pendant la navigation (session expirée ou révoquée) : retour à /login.
  useEffect(() => {
    onUnauthorized(() => setState(ANONYMOUS))
    return () => onUnauthorized(null)
  }, [])

  const login = useCallback(async (email: string, password: string) => {
    await api.login(email, password)
    const me = await api.getMe()
    setState({ status: 'authenticated', me })
  }, [])

  const logout = useCallback(async () => {
    try {
      await api.logout()
    } finally {
      setState(ANONYMOUS)
    }
  }, [])

  const setMe = useCallback((me: Me) => setState({ status: 'authenticated', me }), [])

  const reloadMe = useCallback(async () => {
    const me = await api.getMe()
    setState({ status: 'authenticated', me })
  }, [])

  const value = useMemo<AuthContextValue>(
    () => ({ ...state, login, logout, setMe, reloadMe }),
    [state, login, logout, setMe, reloadMe],
  )

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>
}

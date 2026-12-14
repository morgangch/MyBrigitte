import { createContext, useContext } from 'react'
import type { Me } from '../../types/api.ts'

export type AuthState =
  | { status: 'loading'; me: null }
  | { status: 'anonymous'; me: null }
  | { status: 'authenticated'; me: Me }

export type AuthContextValue = AuthState & {
  login: (email: string, password: string) => Promise<void>
  logout: () => Promise<void>
  // Après une modification du profil : remplace l'utilisateur connecté, ou le relit avec GET /me
  setMe: (me: Me) => void
  reloadMe: () => Promise<void>
}

export const AuthContext = createContext<AuthContextValue | null>(null)

export function useAuth() {
  const context = useContext(AuthContext)
  if (!context) throw new Error('useAuth must be used inside <AuthProvider>')
  return context
}

// Pour les pages derrière <RequireAuth> : l'utilisateur est forcément connecté.
export function useMe() {
  const { me } = useAuth()
  if (!me) throw new Error('useMe must be used behind <RequireAuth>')
  return me
}

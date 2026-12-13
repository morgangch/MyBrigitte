import { Navigate, Outlet, useLocation } from 'react-router'
import { useAuth } from '../lib/auth/AuthContext.ts'
import '../components/shared/ApiFeedback.css'

// Pages connectées : sans session, retour à /login, qui ramène ensuite à la page demandée.
export default function RequireAuth() {
  const { status } = useAuth()
  const location = useLocation()

  if (status === 'loading') {
    return (
      <main className="app-loading" role="status">
        Chargement…
      </main>
    )
  }
  if (status === 'anonymous') {
    return <Navigate to="/login" replace state={{ from: location }} />
  }
  return <Outlet />
}

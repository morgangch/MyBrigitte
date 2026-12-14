import { Navigate, Outlet } from 'react-router'
import { useMe } from '../lib/auth/AuthContext.ts'

export default function ManagerRoute() {
  const me = useMe()
  return me.role === 'manager' ? <Outlet /> : <Navigate to="/" replace />
}

import { useCallback, useMemo, useState, type ComponentProps } from 'react'
import { UserPlus } from 'lucide-react'
import PageLayout from '../layout/PageLayout.tsx'
import ApiFeedback from '../components/shared/ApiFeedback.tsx'
import { Button, Card, Toast } from '../components/ui'
import AddUserDrawer from '../components/users/AddUserDrawer.tsx'
import UsersFilters from '../components/users/UsersFilters.tsx'
import UsersTable from '../components/users/UsersTable.tsx'
import useApi from '../hooks/useApi.ts'
import { createUser, getPresence, listUsers } from '../lib/api/endpoints.ts'
import { errorMessage } from '../lib/api/messages.ts'
import { loadTeamRefs } from '../lib/api/teams.ts'
import { EMPTY_FILTERS, filterUsers } from '../lib/userFilters.ts'
import type { NewUser, PresenceStatus } from '../types/api.ts'

type ToastState = {
  id: number
  message: string
  tone: ComponentProps<typeof Toast>['tone']
}

// La présence du jour est un complément : si GET /presence échoue, la colonne reste vide.
async function loadPresence(signal: AbortSignal) {
  try {
    return await getPresence({}, signal)
  } catch {
    return []
  }
}

export default function UsersPage() {
  const users = useApi((signal) => listUsers({}, signal))
  const teams = useApi(loadTeamRefs)
  const presence = useApi(loadPresence)
  const [filters, setFilters] = useState(EMPTY_FILTERS)
  const [isAddUserOpen, setIsAddUserOpen] = useState(false)
  const [toast, setToast] = useState<ToastState | null>(null)

  const closeToast = useCallback(() => setToast(null), [])

  const presenceByUser = useMemo(
    () => new Map<string, PresenceStatus>((presence.data ?? []).map((item) => [item.user.id, item.status])),
    [presence.data],
  )
  const teamOptions = teams.data ?? []

  const handleCreateUser = async (newUser: NewUser) => {
    try {
      await createUser(newUser)
      setToast({ id: Date.now(), message: `Compte de ${newUser.first_name} ${newUser.last_name} créé.`, tone: 'success' })
      users.reload()
      teams.reload()
      return true
    } catch (error) {
      setToast({ id: Date.now(), message: errorMessage(error, "Le compte n'a pas pu être créé."), tone: 'danger' })
      return false
    }
  }

  const userItems = users.data?.items ?? []
  const totalCount = users.data?.total ?? 0

  return (
    <PageLayout
      title="Utilisateurs"
      subtitle={users.data ? `${totalCount} employés répartis dans ${teamOptions.length} équipes` : undefined}
      actions={
        <Button variant="primary" onClick={() => setIsAddUserOpen(true)}>
          <UserPlus size={16} />
          Ajouter un employé
        </Button>
      }
    >
      <Card className="card-flush">
        <UsersFilters filters={filters} teams={teamOptions} onChange={setFilters} />
        {users.data ? (
          <UsersTable
            users={filterUsers(userItems, filters, presenceByUser)}
            presenceByUser={presenceByUser}
            totalCount={totalCount}
          />
        ) : (
          <ApiFeedback error={users.error} onRetry={users.reload} />
        )}
      </Card>

      <AddUserDrawer
        open={isAddUserOpen}
        teams={teamOptions}
        onClose={() => setIsAddUserOpen(false)}
        onCreate={handleCreateUser}
      />

      {toast && <Toast key={toast.id} message={toast.message} tone={toast.tone} onClose={closeToast} />}
    </PageLayout>
  )
}

import { useCallback, useMemo, useState, type ComponentProps } from 'react'
import { Plus, Search } from 'lucide-react'
import PageLayout from '../layout/PageLayout.tsx'
import ApiFeedback from '../components/shared/ApiFeedback.tsx'
import PeriodPicker from '../components/shared/PeriodPicker.tsx'
import AddTeamDrawer from '../components/teams/AddTeamDrawer.tsx'
import TeamsTable from '../components/teams/TeamsTable.tsx'
import { Button, Card, Input, Toast } from '../components/ui'
import useApi from '../hooks/useApi.ts'
import { createTeam, getTeamStats, listTeams, listUsers } from '../lib/api/endpoints.ts'
import { errorMessage } from '../lib/api/messages.ts'
import { addDays, startOfWeek, toDateKey } from '../lib/time.ts'
import type { NewTeam, Stats, TeamStats, User } from '../types/api.ts'
import './TeamsPage.css'

type ToastState = {
  id: number
  message: string
  tone: ComponentProps<typeof Toast>['tone']
}

// Compléments du tableau : en cas d'échec, colonnes vides et liste de managers vide.
async function loadTeamStats(from: string, to: string, signal: AbortSignal): Promise<TeamStats[]> {
  try {
    return await getTeamStats({ from, to }, signal)
  } catch {
    return []
  }
}

async function loadManagers(signal: AbortSignal): Promise<User[]> {
  try {
    return (await listUsers({ role: 'manager' }, signal)).items
  } catch {
    return []
  }
}

export default function TeamsPage() {
  const [search, setSearch] = useState('')
  const [weekStart, setWeekStart] = useState(() => startOfWeek(new Date()))
  const [isAddTeamOpen, setIsAddTeamOpen] = useState(false)
  const [toast, setToast] = useState<ToastState | null>(null)

  const from = toDateKey(weekStart)
  const to = toDateKey(addDays(weekStart, 6))

  const teams = useApi((signal) => listTeams(signal))
  const teamStats = useApi((signal) => loadTeamStats(from, to, signal), `${from}|${to}`)
  const managers = useApi(loadManagers)

  const closeToast = useCallback(() => setToast(null), [])

  const statsByTeam = useMemo(
    () => new Map<string, Stats>((teamStats.data ?? []).map((item) => [item.team.id, item.stats])),
    [teamStats.data],
  )

  const teamItems = teams.data?.items ?? []
  const normalizedSearch = search.trim().toLowerCase()
  const filteredTeams = teamItems.filter((team) =>
    `${team.name} ${team.description ?? ''}`.toLowerCase().includes(normalizedSearch),
  )
  const memberCount = teamItems.reduce((total, team) => total + team.member_count, 0)

  const handleCreateTeam = async (newTeam: NewTeam) => {
    try {
      await createTeam(newTeam)
      setToast({ id: Date.now(), message: `Équipe ${newTeam.name} créée.`, tone: 'success' })
      teams.reload()
      teamStats.reload()
      managers.reload()
      return true
    } catch (error) {
      setToast({ id: Date.now(), message: errorMessage(error, "L'équipe n'a pas pu être créée."), tone: 'danger' })
      return false
    }
  }

  return (
    <PageLayout
      title="Équipes"
      subtitle={teams.data ? `${teams.data.total} équipes · ${memberCount} membres` : undefined}
      actions={
        <Button variant="primary" onClick={() => setIsAddTeamOpen(true)} disabled={!teams.data}>
          <Plus size={16} />
          Créer une équipe
        </Button>
      }
    >
      <Card className="card-flush">
        <div className="teams-toolbar">
          <Input
            aria-label="Rechercher une équipe"
            type="search"
            icon={Search}
            placeholder="Rechercher une équipe…"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
          />
          <PeriodPicker start={weekStart} onChange={setWeekStart} />
        </div>
        {teams.data ? (
          <TeamsTable teams={filteredTeams} statsByTeam={statsByTeam} totalCount={teams.data.total} />
        ) : (
          <ApiFeedback error={teams.error} onRetry={teams.reload} />
        )}
      </Card>

      <AddTeamDrawer
        open={isAddTeamOpen}
        teams={teamItems}
        managers={managers.data ?? []}
        onClose={() => setIsAddTeamOpen(false)}
        onCreate={handleCreateTeam}
      />

      {toast && <Toast key={toast.id} message={toast.message} tone={toast.tone} onClose={closeToast} />}
    </PageLayout>
  )
}

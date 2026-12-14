import { useCallback, useState, type ComponentProps } from 'react'
import { Download } from 'lucide-react'
import PageLayout from '../layout/PageLayout.tsx'
import ApiFeedback from '../components/shared/ApiFeedback.tsx'
import PeriodPicker from '../components/shared/PeriodPicker.tsx'
import ComplianceAlerts from '../components/reports/ComplianceAlerts.tsx'
import PunctualityByTeam from '../components/reports/PunctualityByTeam.tsx'
import ReportKpis from '../components/reports/ReportKpis.tsx'
import WeeklyHoursChart from '../components/reports/WeeklyHoursChart.tsx'
import { Button, Card, Select, Toast } from '../components/ui'
import useApi from '../hooks/useApi.ts'
import {
  exportWorkSessions,
  getStatsComparison,
  getTeamStats,
  getWeeklyStats,
  listAlerts,
} from '../lib/api/endpoints.ts'
import { errorMessage } from '../lib/api/messages.ts'
import { loadTeamRefs } from '../lib/api/teams.ts'
import { addDays, addMonths, startOfMonth, startOfWeek, toDateKey } from '../lib/time.ts'
import './ReportsPage.css'

type ToastState = {
  id: number
  message: string
  tone: ComponentProps<typeof Toast>['tone']
}

export default function ReportsPage() {
  const [teamId, setTeamId] = useState('')
  const [monthStart, setMonthStart] = useState(() => startOfMonth(new Date()))
  const [isExporting, setIsExporting] = useState(false)
  const [toast, setToast] = useState<ToastState | null>(null)

  const closeToast = useCallback(() => setToast(null), [])

  const monthEnd = addDays(addMonths(monthStart, 1), -1)
  const from = toDateKey(monthStart)
  const to = toDateKey(monthEnd)
  // Semaines entières (lundi → dimanche) qui touchent le mois
  const weeksFrom = toDateKey(startOfWeek(monthStart))
  const weeksTo = toDateKey(addDays(startOfWeek(monthEnd), 6))
  // "août" pour "+1,2 % vs août"
  const previousMonthLabel = addMonths(monthStart, -1).toLocaleDateString('fr-FR', { month: 'long' })
  // '' = tout le périmètre du manager (pas de team_id dans la requête)
  const scope = { team_id: teamId || undefined }

  const teams = useApi(loadTeamRefs)
  const comparison = useApi((signal) => getStatsComparison({ from, to, ...scope }, signal), `${from}|${to}|${teamId}`)
  const weekly = useApi((signal) => getWeeklyStats({ from: weeksFrom, to: weeksTo, ...scope }, signal), `${weeksFrom}|${weeksTo}|${teamId}`)
  const teamStats = useApi((signal) => getTeamStats({ from, to, ...scope }, signal), `${from}|${to}|${teamId}`)
  const alerts = useApi((signal) => listAlerts({ from, to, ...scope }, signal), `${from}|${to}|${teamId}`)

  const teamOptions = [
    { value: '', label: 'Toutes les équipes' },
    ...(teams.data ?? []).map((team) => ({ value: team.id, label: team.name })),
  ]

  async function handleExport() {
    setIsExporting(true)
    try {
      const blob = await exportWorkSessions({ from, to, ...scope })
      // Le navigateur ne télécharge pas tout seul une réponse de fetch : on passe par un lien temporaire
      const link = document.createElement('a')
      link.href = URL.createObjectURL(blob)
      link.download = `rapport-${from}_${to}.csv`
      link.click()
      URL.revokeObjectURL(link.href)
    } catch (error) {
      setToast({ id: Date.now(), message: errorMessage(error, "L'export n'a pas pu être généré."), tone: 'danger' })
    } finally {
      setIsExporting(false)
    }
  }

  return (
    <PageLayout
      title="Rapports"
      subtitle="Vue d'ensemble de Trinity Market"
      actions={
        <Button variant="primary" onClick={handleExport} disabled={isExporting}>
          <Download size={16} />
          {isExporting ? 'Export en cours…' : 'Exporter le rapport'}
        </Button>
      }
    >
      <Card className="reports-filters">
        <Select aria-label="Filtrer par équipe" options={teamOptions} value={teamId} onChange={(event) => setTeamId(event.target.value)} />
        <PeriodPicker unit="month" start={monthStart} onChange={setMonthStart} />
      </Card>

      {comparison.data ? (
        <ReportKpis comparison={comparison.data} previousLabel={previousMonthLabel} />
      ) : (
        <Card>
          <ApiFeedback error={comparison.error} onRetry={comparison.reload} />
        </Card>
      )}

      <div className="reports-charts">
        {teamStats.data ? (
          <PunctualityByTeam teams={teamStats.data} />
        ) : (
          <Card title="Ponctualité par équipe">
            <ApiFeedback error={teamStats.error} onRetry={teamStats.reload} />
          </Card>
        )}
        {weekly.data ? (
          <WeeklyHoursChart weeks={weekly.data} />
        ) : (
          <Card title="Heures moyennes par semaine">
            <ApiFeedback error={weekly.error} onRetry={weekly.reload} />
          </Card>
        )}
      </div>

      {alerts.data ? (
        <ComplianceAlerts alerts={alerts.data.items} total={alerts.data.total} />
      ) : (
        <Card title="Alertes de conformité">
          <ApiFeedback error={alerts.error} onRetry={alerts.reload} />
        </Card>
      )}

      {toast && <Toast key={toast.id} message={toast.message} tone={toast.tone} onClose={closeToast} />}
    </PageLayout>
  )
}

import { useState } from 'react'
import PageLayout from '../layout/PageLayout.tsx'
import HistoryTable from '../components/history/HistoryTable.tsx'
import ApiFeedback from '../components/shared/ApiFeedback.tsx'
import PeriodPicker from '../components/shared/PeriodPicker.tsx'
import { Card } from '../components/ui'
import useApi from '../hooks/useApi.ts'
import { getMyDailyStats, getMyWorkSessions } from '../lib/api/endpoints.ts'
import { addDays, startOfWeek, toDateKey } from '../lib/time.ts'

export default function HistoryPage() {
  const [todayKey] = useState(() => toDateKey(new Date()))
  const [weekStart, setWeekStart] = useState(() => startOfWeek(new Date()))

  const from = toDateKey(weekStart)
  const to = toDateKey(addDays(weekStart, 6))

  const history = useApi(async (signal) => {
    const [days, sessions] = await Promise.all([
      getMyDailyStats({ from, to }, signal),
      getMyWorkSessions({ from, to }, signal),
    ])
    return { days, sessions: sessions.items }
  }, `${from}|${to}`)

  // Les jours de la semaine affichée, du plus récent au plus ancien
  const days = [...(history.data?.days ?? [])].sort((a, b) => b.date.localeCompare(a.date))

  return (
    <PageLayout title="Mon historique" subtitle="Vos arrivées et départs">
      <Card
        title="Historique"
        className="card-flush"
        action={<PeriodPicker start={weekStart} onChange={setWeekStart} />}
      >
        {history.data ? (
          <HistoryTable days={days} sessions={history.data.sessions} todayKey={todayKey} />
        ) : (
          <ApiFeedback error={history.error} onRetry={history.reload} />
        )}
      </Card>
    </PageLayout>
  )
}

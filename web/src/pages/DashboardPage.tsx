import { useCallback, useState, type ComponentProps } from 'react'
import ClockHero from '../components/dashboard/ClockHero.tsx'
import DashboardStats from '../components/dashboard/DashboardStats.tsx'
import LastClockEvents from '../components/dashboard/LastClockEvents.tsx'
import WeekChart from '../components/dashboard/WeekChart.tsx'
import ApiFeedback from '../components/shared/ApiFeedback.tsx'
import { Toast } from '../components/ui'
import useApi from '../hooks/useApi.ts'
import PageLayout from '../layout/PageLayout.tsx'
import {
  clockIn,
  clockOut,
  getMyDailyStats,
  getMySchedule,
  getMyStats,
  getMyWorkPolicy,
  getMyWorkSessions,
} from '../lib/api/endpoints.ts'
import { errorMessage } from '../lib/api/messages.ts'
import { useMe } from '../lib/auth/AuthContext.ts'
import { addDays, formatDay, startOfWeek, toDateKey } from '../lib/time.ts'
import type { DayStats } from '../types/api.ts'
import './DashboardPage.css'

// Une session oubliée (départ non pointé) peut avoir commencé avant cette semaine :
// on remonte assez loin pour la retrouver et afficher les derniers pointages.
const SESSIONS_LOOKBACK_DAYS = 30

type ToastState = {
  id: number
  message: string
  tone: ComponentProps<typeof Toast>['tone']
}

// Lundi à vendredi, plus le week-end s'il était prévu ou travaillé
function isShownInChart(day: DayStats) {
  const weekday = new Date(`${day.date}T12:00`).getDay()
  return (weekday >= 1 && weekday <= 5) || day.stats.expected_minutes > 0 || day.stats.worked_minutes > 0
}

async function loadDashboard(today: Date, signal: AbortSignal) {
  const weekStart = startOfWeek(today)
  const week = { from: toDateKey(weekStart), to: toDateKey(addDays(weekStart, 6)) }
  const recent = { from: toDateKey(addDays(today, -SESSIONS_LOOKBACK_DAYS)), to: toDateKey(today) }

  const [sessions, schedule, weekStats, dailyStats, workPolicy] = await Promise.all([
    getMyWorkSessions(recent, signal),
    getMySchedule(week, signal),
    getMyStats(week, signal),
    getMyDailyStats(week, signal),
    getMyWorkPolicy(signal),
  ])
  return { sessions: sessions.items, schedule, weekStats, dailyStats, workPolicy }
}

export default function DashboardPage() {
  const me = useMe()
  const [today] = useState(() => new Date())
  const dashboard = useApi((signal) => loadDashboard(today, signal))
  const [isClocking, setIsClocking] = useState(false)
  const [toast, setToast] = useState<ToastState | null>(null)

  const closeToast = useCallback(() => setToast(null), [])

  const title = `Bonjour ${me.first_name} ${me.last_name}`
  const subtitle = formatDay(today)

  if (!dashboard.data) {
    return (
      <PageLayout title={title} subtitle={subtitle}>
        <ApiFeedback error={dashboard.error} onRetry={dashboard.reload} />
      </PageLayout>
    )
  }

  const { sessions, schedule, weekStats, dailyStats, workPolicy } = dashboard.data
  const todayKey = toDateKey(today)
  const currentSession = sessions.find((session) => session.end_time === null)
  const todaySchedule = schedule.find((day) => day.date === todayKey)
  const todayStats = dailyStats.find((day) => day.date === todayKey)?.stats

  async function handleClock() {
    setIsClocking(true)
    try {
      if (currentSession) await clockOut()
      else await clockIn()
    } catch (error) {
      // 409 session_already_open / no_open_session : l'état a changé ailleurs (autre onglet, mobile)
      setToast({ id: Date.now(), message: errorMessage(error, "Le pointage n'a pas été enregistré."), tone: 'danger' })
    } finally {
      setIsClocking(false)
      dashboard.reload()
    }
  }

  return (
    <PageLayout title={title} subtitle={subtitle}>
      <ClockHero currentSession={currentSession} onClock={handleClock} disabled={isClocking} />
      <DashboardStats
        currentSession={currentSession}
        todaySchedule={todaySchedule}
        todayStats={todayStats}
        weekStats={weekStats}
        lateToleranceMinutes={workPolicy.late_tolerance_minutes}
      />
      <div className="dashboard-info-cards">
        <WeekChart days={dailyStats.filter(isShownInChart)} />
        <LastClockEvents sessions={sessions} />
      </div>

      {toast && <Toast key={toast.id} message={toast.message} tone={toast.tone} onClose={closeToast} />}
    </PageLayout>
  )
}

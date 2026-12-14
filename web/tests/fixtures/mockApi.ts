import type { Page, Route } from '@playwright/test'
import {
  ALERTS,
  ME,
  MY_DAILY_STATS,
  MY_SCHEDULE,
  MY_WEEK_STATS,
  MY_WORK_POLICY,
  MY_WORK_SESSIONS,
  PRESENCE,
  REPORT_STATS,
  REPORT_WEEKLY_STATS,
  TEAM_STATS,
  TEAMS,
  USERS,
} from './apiData.ts'

// Répond aux appels /api/* avec les données factices : les tests tournent sans backend.
// `signedIn: false` simule un visiteur sans cookie de refresh token.
export async function mockApi(page: Page, { signedIn = true } = {}) {
  await page.route('**/api/**', (route: Route) => {
    const url = new URL(route.request().url())
    const path = url.pathname.replace(/^\/api/, '')
    const method = route.request().method()
    const json = (body: unknown, status = 200) => route.fulfill({ status, json: body })

    if (path === '/auth/refresh') {
      return signedIn
        ? json({ access_token: 'test-token', token_type: 'Bearer', expires_in: 900 })
        : json({ error: { code: 'unauthenticated', message: 'Authentication required' } }, 401)
    }
    if (path === '/auth/microsoft') return route.fulfill({ status: 404 })
    if (method !== 'GET') return route.fulfill({ status: 204 })

    const groupBy = url.searchParams.get('group_by')

    if (path === '/me') return json(ME)
    if (path === '/me/work-sessions') return json(MY_WORK_SESSIONS)
    if (path === '/me/schedule') return json(MY_SCHEDULE)
    if (path === '/me/work-policy') return json(MY_WORK_POLICY)
    if (path === '/me/stats') return json(groupBy === 'day' ? MY_DAILY_STATS : MY_WEEK_STATS)
    if (path === '/stats' && groupBy === 'team') return json(TEAM_STATS)
    if (path === '/stats' && groupBy === 'week') return json(REPORT_WEEKLY_STATS)
    if (path === '/stats') return json(REPORT_STATS)
    if (path === '/presence') return json(PRESENCE)
    if (path === '/alerts') return json(ALERTS)
    if (path === '/users') {
      const role = url.searchParams.get('role')
      const items = role ? USERS.items.filter((user) => user.role === role) : USERS.items
      return json({ items, total: items.length })
    }
    if (path.startsWith('/users/')) {
      const user = USERS.items.find((item) => item.id === path.slice('/users/'.length))
      return user ? json(user) : json({ error: { code: 'not_found', message: 'Data not found' } }, 404)
    }
    if (path === '/teams') return json(TEAMS)
    if (path.startsWith('/teams/')) {
      const team = TEAMS.items.find((item) => item.id === path.slice('/teams/'.length))
      return team ? json(team) : json({ error: { code: 'not_found', message: 'Data not found' } }, 404)
    }
    return route.fulfill({ status: 404 })
  })
}

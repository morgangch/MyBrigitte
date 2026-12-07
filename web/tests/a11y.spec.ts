import AxeBuilder from '@axe-core/playwright'
import { expect, test } from '@playwright/test'

// WCAG 2.1 level A and AA rules. Every route of App.tsx is listed here;
// add new pages so they are checked too.
const WCAG_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']

const PAGES = [
  { name: 'login', path: '/login' },
  { name: 'dashboard', path: '/' },
  { name: 'history', path: '/history' },
  { name: 'profile', path: '/profile' },
  { name: 'users', path: '/users' },
  { name: 'employee', path: '/users/a0000000-0000-4000-8000-000000000003' },
  { name: 'teams', path: '/teams' },
  { name: 'team detail', path: '/teams/b0000000-0000-4000-8000-000000000001' },
  { name: 'reports', path: '/reports' },
  { name: 'not found', path: '/does-not-exist' },
]

for (const { name, path } of PAGES) {
  test(`${name} page has no WCAG 2.1 AA violations`, async ({ page }) => {
    await page.goto(path)
    await page.waitForLoadState('networkidle')

    const { violations } = await new AxeBuilder({ page }).withTags(WCAG_TAGS).analyze()
    const report = violations.map(
      (v) => `[${v.impact}] ${v.id}: ${v.help}\n  ${v.nodes.map((n) => n.target.join(' ')).join('\n  ')}`,
    )
    expect(report, report.join('\n')).toEqual([])
  })
}

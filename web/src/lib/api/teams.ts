import { ApiError } from './client.ts'
import { listTeams, listUsers } from './endpoints.ts'
import type { TeamRef } from '../../types/api.ts'

// Équipes proposées dans les listes déroulantes (filtres, création d'utilisateur, rapports).
// Tant que le backend ne sert pas GET /teams, on les déduit des utilisateurs (GET /users) :
// la création d'un compte reste possible, mais une équipe sans membre n'apparaît pas.
export async function loadTeamRefs(signal?: AbortSignal): Promise<TeamRef[]> {
  try {
    const teams = await listTeams(signal)
    return teams.items.map(({ id, name }) => ({ id, name }))
  } catch (error) {
    if (!(error instanceof ApiError) || error.code !== 'not_implemented') throw error
  }

  const users = await listUsers({}, signal)
  const teams = new Map<string, TeamRef>()
  for (const user of users.items) {
    if (user.team) teams.set(user.team.id, user.team)
  }
  return [...teams.values()].sort((a, b) => a.name.localeCompare(b.name, 'fr'))
}

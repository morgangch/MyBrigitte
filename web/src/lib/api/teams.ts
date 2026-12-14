import { ApiError } from './client.ts'
import { listTeams, listUsers } from './endpoints.ts'
import type { TeamRef } from '../../types/api.ts'

// Équipes proposées dans les listes déroulantes (filtres, création d'utilisateur, rapports).
// Repli si GET /teams répond not_implemented : on les déduit des utilisateurs (GET /users).
// La création d'un compte reste possible, mais une équipe sans membre n'apparaît pas.
// En attendant la vraie route, le backend sert des équipes d'exemple (backend/src/placeholder.rs),
// qui n'existent en base qu'après le seed de dev.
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

import { RotateCcw, Search } from 'lucide-react'
import { Button, Input, Select } from '../ui'
import { PRESENCE_STATUS_LABELS } from '../../lib/labels.ts'
import { EMPTY_FILTERS, hasActiveFilters, type UserFilters } from '../../lib/userFilters.ts'
import type { TeamRef } from '../../types/api.ts'
import './UsersFilters.css'

const STATUS_OPTIONS = [
  { value: '', label: 'Tous les états' },
  ...Object.entries(PRESENCE_STATUS_LABELS).map(([value, label]) => ({ value, label })),
]

type UsersFiltersProps = {
  filters: UserFilters
  teams: TeamRef[]
  onChange: (filters: UserFilters) => void
}

export default function UsersFilters({ filters, teams, onChange }: UsersFiltersProps) {
  const teamOptions = [
    { value: '', label: 'Toutes les équipes' },
    ...teams.map((team) => ({ value: team.id, label: team.name })),
  ]

  return (
    <div className="users-filters">
      <Input
        aria-label="Rechercher un employé"
        type="search"
        icon={Search}
        placeholder="Nom ou email…"
        value={filters.search}
        onChange={(event) => onChange({ ...filters, search: event.target.value })}
      />
      <Select
        aria-label="Filtrer par équipe"
        options={teamOptions}
        value={filters.teamId}
        onChange={(event) => onChange({ ...filters, teamId: event.target.value })}
      />
      <Select
        aria-label="Filtrer par état"
        options={STATUS_OPTIONS}
        value={filters.status}
        onChange={(event) => onChange({ ...filters, status: event.target.value })}
      />
      <Button
        className="users-filters-reset"
        aria-label="Réinitialiser les filtres"
        onClick={() => onChange(EMPTY_FILTERS)}
        disabled={!hasActiveFilters(filters)}
      >
        <RotateCcw size={16} />
      </Button>
    </div>
  )
}

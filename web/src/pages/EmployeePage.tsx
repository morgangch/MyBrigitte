import { useParams } from 'react-router'
import ApiFeedback from '../components/shared/ApiFeedback.tsx'
import useApi from '../hooks/useApi.ts'
import PageLayout from '../layout/PageLayout.tsx'
import { getUser } from '../lib/api/endpoints.ts'

export default function EmployeePage() {
  const { id = '' } = useParams()
  const user = useApi((signal) => getUser(id, signal), id)

  const title = user.data ? `${user.data.first_name} ${user.data.last_name}` : 'Employé'
  const subtitle = user.data?.team
    ? `${user.data.team.name} · Heures par jour et par semaine sur une période`
    : 'Heures par jour et par semaine sur une période'

  return (
    <PageLayout title={title} subtitle={subtitle}>
      {!user.data && <ApiFeedback error={user.error} onRetry={user.reload} />}
    </PageLayout>
  )
}

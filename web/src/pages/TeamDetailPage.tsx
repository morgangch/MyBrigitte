import { useParams } from 'react-router'
import ApiFeedback from '../components/shared/ApiFeedback.tsx'
import useApi from '../hooks/useApi.ts'
import PageLayout from '../layout/PageLayout.tsx'
import { getTeam } from '../lib/api/endpoints.ts'

export default function TeamDetailPage() {
  const { id = '' } = useParams()
  const team = useApi((signal) => getTeam(id, signal), id)

  return (
    <PageLayout title={team.data?.name ?? 'Équipe'} subtitle="Moyennes de l'équipe sur la période">
      {!team.data && <ApiFeedback error={team.error} onRetry={team.reload} />}
    </PageLayout>
  )
}

import { useCallback, useState, type ComponentProps } from 'react'
import { Trash2 } from 'lucide-react'
import { useNavigate } from 'react-router'
import PageLayout from '../layout/PageLayout.tsx'
import MicrosoftAccount from '../components/profile/MicrosoftAccount.tsx'
import PasswordForm from '../components/profile/PasswordForm.tsx'
import PersonalInfoForm from '../components/profile/PersonalInfoForm.tsx'
import ProfileHeader from '../components/profile/ProfileHeader.tsx'
import ProfileSection from '../components/profile/ProfileSection.tsx'
import { Button, Card, Toast } from '../components/ui'
import { deleteMe } from '../lib/api/endpoints.ts'
import { errorMessage } from '../lib/api/messages.ts'
import { useAuth, useMe } from '../lib/auth/AuthContext.ts'

type ToastState = {
  id: number
  message: string
  tone: ComponentProps<typeof Toast>['tone']
}

export default function ProfilePage() {
  const me = useMe()
  const { logout } = useAuth()
  const navigate = useNavigate()
  const [toast, setToast] = useState<ToastState | null>(null)
  const [isDeleting, setIsDeleting] = useState(false)

  const closeToast = useCallback(() => setToast(null), [])
  const notify = useCallback((message: string, tone: ToastState['tone']) => {
    setToast({ id: Date.now(), message, tone })
  }, [])

  async function handleDelete() {
    if (!window.confirm('Supprimer définitivement votre compte ? Cette action est irréversible.')) return
    setIsDeleting(true)
    try {
      await deleteMe()
      await logout().catch(() => {})
      navigate('/login', { replace: true })
    } catch (error) {
      notify(errorMessage(error, "Le compte n'a pas pu être supprimé."), 'danger')
      setIsDeleting(false)
    }
  }

  return (
    <PageLayout title="Mon profil" subtitle="Gérez vos informations et la sécurité de votre compte">
      <Card className="card-flush">
        <ProfileHeader user={me} />

        <ProfileSection
          title="Informations personnelles"
          description="Ces informations sont visibles par votre manager et votre équipe."
        >
          {/* key : le formulaire non contrôlé repart des valeurs enregistrées après une mise à jour */}
          <PersonalInfoForm key={`${me.first_name}|${me.last_name}|${me.phone_number}`} user={me} onNotify={notify} />
        </ProfileSection>

        <ProfileSection
          title="Sécurité"
          description="Utilisez au moins 12 caractères. Ne réutilisez pas un mot de passe d'un autre site."
        >
          <MicrosoftAccount email={me.email} />
          <PasswordForm hasPassword={me.has_password} onNotify={notify} />
        </ProfileSection>

        <ProfileSection
          title="Supprimer mon compte"
          description="Vos données personnelles seront effacées sous 30 jours, conformément au RGPD. Les heures déjà validées restent anonymisées pour la paie."
        >
          <div>
            <Button variant="danger" onClick={handleDelete} disabled={isDeleting}>
              <Trash2 size={16} />
              {isDeleting ? 'Suppression…' : 'Supprimer mon compte'}
            </Button>
          </div>
        </ProfileSection>
      </Card>

      {toast && <Toast key={toast.id} message={toast.message} tone={toast.tone} onClose={closeToast} />}
    </PageLayout>
  )
}

import { useState, type SubmitEvent } from 'react'
import { Button, Input } from '../ui'
import { changePassword } from '../../lib/api/endpoints.ts'
import { errorMessage, fieldError } from '../../lib/api/messages.ts'
import { useAuth } from '../../lib/auth/AuthContext.ts'
import './ProfileForm.css'

const MIN_PASSWORD_LENGTH = 12

type PasswordFormProps = {
  hasPassword: boolean
  onNotify: (message: string, tone: 'success' | 'danger') => void
}

export default function PasswordForm({ hasPassword, onNotify }: PasswordFormProps) {
  const { reloadMe } = useAuth()
  const [error, setError] = useState<unknown>(null)
  const [confirmError, setConfirmError] = useState<string | null>(null)
  const [isSaving, setIsSaving] = useState(false)

  // POST /me/password : current_password n'est demandé que si un mot de passe existe déjà
  const handleSubmit = async (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault()
    const form = event.currentTarget
    const formData = new FormData(form)
    const newPassword = String(formData.get('new_password') ?? '')
    const currentPassword = String(formData.get('current_password') ?? '')

    setError(null)
    if (newPassword !== String(formData.get('confirm_password') ?? '')) {
      setConfirmError('Les deux mots de passe ne correspondent pas.')
      return
    }
    setConfirmError(null)

    setIsSaving(true)
    try {
      await changePassword({
        new_password: newPassword,
        ...(hasPassword ? { current_password: currentPassword } : {}),
      })
      form.reset()
      onNotify(hasPassword ? 'Mot de passe mis à jour.' : 'Mot de passe défini.', 'success')
      // has_password passe à true : le formulaire demande ensuite le mot de passe actuel
      if (!hasPassword) await reloadMe().catch(() => {})
    } catch (reason) {
      setError(reason)
      onNotify(errorMessage(reason, "Le mot de passe n'a pas pu être modifié."), 'danger')
    } finally {
      setIsSaving(false)
    }
  }

  return (
    <form className="profile-form" onSubmit={handleSubmit}>
      {hasPassword ? (
        <Input
          label="Mot de passe actuel"
          name="current_password"
          type="password"
          autoComplete="current-password"
          placeholder="*************"
          error={fieldError(error, 'current_password')}
          required
        />
      ) : (
        <p className="text-secondary">Vous vous connectez avec Microsoft. Définissez un mot de passe pour pouvoir aussi vous connecter avec votre email.</p>
      )}
      <div className="profile-form-grid">
        <Input
          label="Nouveau mot de passe"
          name="new_password"
          type="password"
          autoComplete="new-password"
          placeholder="*************"
          minLength={MIN_PASSWORD_LENGTH}
          error={fieldError(error, 'new_password')}
          required
        />
        <Input
          label="Confirmer"
          name="confirm_password"
          type="password"
          autoComplete="new-password"
          placeholder="*************"
          minLength={MIN_PASSWORD_LENGTH}
          error={confirmError}
          required
        />
      </div>
      <div className="profile-form-actions">
        <Button type="submit" disabled={isSaving}>
          {isSaving ? 'Enregistrement…' : hasPassword ? 'Mettre à jour le mot de passe' : 'Définir le mot de passe'}
        </Button>
      </div>
    </form>
  )
}

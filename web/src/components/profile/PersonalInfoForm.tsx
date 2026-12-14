import { useState, type SubmitEvent } from 'react'
import { Button, Input } from '../ui'
import { updateMe } from '../../lib/api/endpoints.ts'
import { errorMessage, fieldError } from '../../lib/api/messages.ts'
import { useAuth } from '../../lib/auth/AuthContext.ts'
import type { Me } from '../../types/api.ts'
import './ProfileForm.css'

type PersonalInfoFormProps = {
  user: Me
  onNotify: (message: string, tone: 'success' | 'danger') => void
}

export default function PersonalInfoForm({ user, onNotify }: PersonalInfoFormProps) {
  const { setMe } = useAuth()
  const [error, setError] = useState<unknown>(null)
  const [isSaving, setIsSaving] = useState(false)

  // PATCH /me (l'email vient du compte Microsoft et ne se modifie pas ici)
  const handleSubmit = async (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault()
    const formData = new FormData(event.currentTarget)
    const text = (name: string) => String(formData.get(name) ?? '').trim()

    setError(null)
    setIsSaving(true)
    try {
      const updated = await updateMe({
        first_name: text('first_name'),
        last_name: text('last_name'),
        phone_number: text('phone_number') || null,
      })
      setMe(updated)
      onNotify('Informations enregistrées.', 'success')
    } catch (reason) {
      setError(reason)
      onNotify(errorMessage(reason, "Les informations n'ont pas pu être enregistrées."), 'danger')
    } finally {
      setIsSaving(false)
    }
  }

  return (
    <form className="profile-form" onSubmit={handleSubmit}>
      <div className="profile-form-grid">
        <Input label="Prénom" name="first_name" autoComplete="given-name" defaultValue={user.first_name} error={fieldError(error, 'first_name')} required />
        <Input label="Nom" name="last_name" autoComplete="family-name" defaultValue={user.last_name} error={fieldError(error, 'last_name')} required />
        <Input label="Email (compte Microsoft)" type="email" defaultValue={user.email} readOnly />
        <Input label="Téléphone" name="phone_number" type="tel" autoComplete="tel" defaultValue={user.phone_number ?? ''} error={fieldError(error, 'phone_number')} />
      </div>
      <div className="profile-form-actions">
        <Button type="submit" variant="primary" disabled={isSaving}>{isSaving ? 'Enregistrement…' : 'Enregistrer'}</Button>
      </div>
    </form>
  )
}

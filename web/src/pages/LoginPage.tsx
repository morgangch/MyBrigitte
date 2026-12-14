import { Button, Input, Logo } from '../components/ui'
import { Mail, Lock } from 'lucide-react'
import { Navigate, useLocation, useNavigate, useSearchParams, type Location } from 'react-router'
import microsoftLogo from '../assets/microsoft.svg'
import { useState, type SubmitEvent } from 'react'
import { isMicrosoftLoginAvailable, MICROSOFT_LOGIN_URL } from '../lib/api/endpoints.ts'
import { errorMessage } from '../lib/api/messages.ts'
import { useAuth } from '../lib/auth/AuthContext.ts'

// Erreurs renvoyées par GET /auth/microsoft/callback dans /login?error=<code>
const MICROSOFT_ERRORS: Record<string, string> = {
  microsoft_cancelled: 'Connexion avec Microsoft annulée.',
  microsoft_invalid_state: 'La connexion avec Microsoft a expiré. Réessayez.',
  microsoft_unknown_account: "Aucun compte MyBrigitte n'est associé à ce compte Microsoft. Demandez-en un à votre manager.",
  microsoft_failed: 'La connexion avec Microsoft a échoué. Réessayez.',
}

// Page d'origine si RequireAuth nous a redirigés ici, sinon le tableau de bord
function redirectTarget(location: Location) {
  const from = (location.state as { from?: Location } | null)?.from
  return from && from.pathname !== '/login' ? `${from.pathname}${from.search}${from.hash}` : '/'
}

export default function LoginPage() {
  const { status, login } = useAuth()
  const location = useLocation()
  const navigate = useNavigate()
  const [searchParams] = useSearchParams()
  const callbackError = searchParams.get('error')
  const [errorMessageText, setErrorMessage] = useState<string | null>(() =>
    callbackError ? (MICROSOFT_ERRORS[callbackError] ?? MICROSOFT_ERRORS.microsoft_failed) : null,
  )
  const [isSubmitting, setIsSubmitting] = useState(false)

  if (status === 'authenticated' && !isSubmitting) {
    return <Navigate to={redirectTarget(location)} replace />
  }

  const handleSubmit = async (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault()
    setErrorMessage(null)
    const formData = new FormData(event.currentTarget)
    const email = String(formData.get('email') ?? '').trim()
    const password = String(formData.get('password') ?? '')
    if (!email || !password) {
      setErrorMessage('Veuillez remplir tous les champs.')
      return
    }

    setIsSubmitting(true)
    try {
      await login(email, password)
      navigate(redirectTarget(location), { replace: true })
    } catch (error) {
      setErrorMessage(errorMessage(error, 'Connexion impossible.'))
    } finally {
      setIsSubmitting(false)
    }
  }

  const handleMicrosoftLogin = async () => {
    setErrorMessage(null)
    if (await isMicrosoftLoginAvailable()) {
      // Navigation complète : Microsoft renvoie ensuite vers /api/auth/microsoft/callback, puis vers /
      window.location.assign(MICROSOFT_LOGIN_URL)
    } else {
      setErrorMessage("La connexion avec Microsoft n'est pas configurée sur ce serveur.")
    }
  }

  return (
    <main className="login-page">
      <form className="login-form" onSubmit={handleSubmit}>
        <Logo size="large" />
        <div className="page-heading">
          <h1>Bon retour parmi nous!</h1>
          <p className="page-subtitle">Connectez-vous pour pointer et suivre votre temps.</p>
        </div>

        <Button onClick={handleMicrosoftLogin} disabled={status === 'loading'}>
          <img src={microsoftLogo} alt="" className="button-icon" />
          Continuer avec Microsoft
        </Button>

        <Input label="Adresse e-mail" type="email" name="email" autoComplete="username" placeholder="Entrez votre adresse e-mail" icon={Mail} required />
        <Input label="Mot de passe" type="password" name="password" autoComplete="current-password" placeholder="Entrez votre mot de passe" icon={Lock} required />

        {errorMessageText && <p className="field-error" role="alert">{errorMessageText}</p>}

        <Button type="submit" variant="primary" disabled={isSubmitting || status === 'loading'}>
          {isSubmitting ? 'Connexion…' : 'Se connecter'}
        </Button>
        <p className="page-subtitle text-center">Vous n'avez pas de compte ? Demandez-en un à votre manager.</p>

      </form>
    </main>
  )
}

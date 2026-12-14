import { RotateCcw } from 'lucide-react'
import { Button } from '../ui'
import { errorMessage } from '../../lib/api/messages.ts'
import './ApiFeedback.css'

type ApiFeedbackProps = {
  error: unknown
  onRetry?: () => void
  loadingLabel?: string
}

// Ce qu'on affiche à la place d'un bloc tant que ses données ne sont pas là :
// « Chargement… », ou l'erreur de l'API avec un bouton pour réessayer.
export default function ApiFeedback({ error, onRetry, loadingLabel = 'Chargement…' }: ApiFeedbackProps) {
  if (!error) {
    return (
      <p className="api-feedback" role="status">
        {loadingLabel}
      </p>
    )
  }

  return (
    <div className="api-feedback" role="alert">
      <p className="api-feedback-error">{errorMessage(error, 'Impossible de charger ces données.')}</p>
      {onRetry && (
        <Button onClick={onRetry}>
          <RotateCcw size={16} />
          Réessayer
        </Button>
      )}
    </div>
  )
}

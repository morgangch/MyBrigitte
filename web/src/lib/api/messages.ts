import { ApiError } from './client.ts'

// Message à afficher pour un `code` d'ApiError (docs/API.md, section Erreurs).
const CODE_MESSAGES: Record<string, string> = {
  validation_failed: 'Certains champs sont invalides.',
  invalid_credentials: 'Email ou mot de passe incorrect.',
  unauthenticated: 'Votre session a expiré. Reconnectez-vous.',
  forbidden: "Vous n'avez pas accès à cette action.",
  not_found: 'Élément introuvable.',
  email_taken: 'Un compte existe déjà avec cet email.',
  team_name_taken: 'Une équipe porte déjà ce nom.',
  session_already_open: 'Votre arrivée est déjà pointée.',
  no_open_session: "Aucune arrivée en cours : pointez d'abord votre arrivée.",
  session_overlap: 'Ce pointage chevauche un autre pointage.',
  team_not_empty: "L'équipe contient encore des membres ou des sous-équipes.",
  team_cycle: 'Ce déplacement créerait une boucle entre équipes.',
  policy_overlap: 'Ce contrat chevauche un autre contrat.',
  too_many_attempts: 'Trop de tentatives. Réessayez dans une minute.',
  network: 'Le serveur est injoignable. Vérifiez votre connexion et réessayez.',
  not_implemented: "Cette fonctionnalité n'est pas encore disponible sur le serveur.",
  internal_error: 'Erreur du serveur. Réessayez plus tard.',
}

// Erreur d'un champ (`fields` de validation_failed) traduite pour l'affichage.
const FIELD_MESSAGES: Record<string, string> = {
  required: 'Champ obligatoire.',
  'too long': 'Valeur trop longue.',
  'too short': 'Valeur trop courte.',
  'invalid format': 'Format invalide.',
  incorrect: 'Valeur incorrecte.',
}

// Noms des champs de formulaire renvoyés dans `fields`
const FIELD_LABELS: Record<string, string> = {
  first_name: 'prénom',
  last_name: 'nom',
  email: 'email',
  phone_number: 'téléphone',
  team_id: 'équipe',
  role: 'rôle',
  name: 'nom',
  current_password: 'mot de passe actuel',
  new_password: 'nouveau mot de passe',
}

export function errorMessage(error: unknown, fallback = 'Une erreur est survenue.') {
  if (!(error instanceof ApiError)) return fallback
  const message = CODE_MESSAGES[error.code] ?? (error.message || fallback)
  const details = Object.keys(error.fields)
    .filter((field) => field in FIELD_LABELS)
    .map((field) => `${FIELD_LABELS[field]} : ${fieldError(error, field)}`)
  return details.length > 0 ? `${message} (${details.join(', ')})` : message
}

export function fieldError(error: unknown, field: string) {
  if (!(error instanceof ApiError)) return null
  const message = error.fields[field]
  if (!message) return null
  return FIELD_MESSAGES[message] ?? message
}

export function isAbortError(error: unknown) {
  return error instanceof DOMException && error.name === 'AbortError'
}

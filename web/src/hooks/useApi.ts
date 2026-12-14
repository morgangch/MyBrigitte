import { useCallback, useEffect, useRef, useState } from 'react'
import { isAbortError } from '../lib/api/messages.ts'

export type ApiState<T> = {
  data: T | undefined
  error: unknown
  isLoading: boolean
  reload: () => void
}

type Result<T> = { requestKey: string; data: T | undefined; error: unknown }

// Charge une ressource de l'API, puis la recharge quand `key` change (mettre dans `key` toutes
// les valeurs dont `load` dépend, ex. `${from}|${to}`) ou quand on appelle `reload`.
// La requête précédente est annulée : une réponse lente ne remplace jamais une plus récente.
// Pendant un rechargement, les données précédentes restent affichées.
export default function useApi<T>(load: (signal: AbortSignal) => Promise<T>, key = ''): ApiState<T> {
  const [result, setResult] = useState<Result<T> | null>(null)
  const [version, setVersion] = useState(0)
  const loadRef = useRef(load)

  useEffect(() => {
    loadRef.current = load
  })

  const requestKey = `${version}#${key}`

  useEffect(() => {
    const controller = new AbortController()
    loadRef.current(controller.signal).then(
      (data) => {
        if (!controller.signal.aborted) setResult({ requestKey, data, error: null })
      },
      (error: unknown) => {
        if (controller.signal.aborted || isAbortError(error)) return
        setResult({ requestKey, data: undefined, error })
      },
    )
    return () => controller.abort()
  }, [requestKey])

  const reload = useCallback(() => setVersion((current) => current + 1), [])

  const isLoading = result?.requestKey !== requestKey
  return {
    data: result?.data,
    error: isLoading ? null : result.error,
    isLoading,
    reload,
  }
}

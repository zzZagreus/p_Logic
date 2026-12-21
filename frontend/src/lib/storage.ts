import type { ProofLine } from '../data/exercises'

const DRAFTS_KEY = 'p-logic.drafts.v1'
const COMPLETED_KEY = 'p-logic.completed.v1'

export type ProofMap = Record<string, ProofLine[]>

function read(storage: Storage, key: string): ProofMap {
  try {
    const value = JSON.parse(storage.getItem(key) ?? '{}')
    return value && typeof value === 'object' ? value : {}
  } catch {
    return {}
  }
}

export function loadDrafts(): ProofMap {
  return read(sessionStorage, DRAFTS_KEY)
}

export function saveDrafts(value: ProofMap) {
  sessionStorage.setItem(DRAFTS_KEY, JSON.stringify(value))
}

export function loadCompleted(): ProofMap {
  return read(localStorage, COMPLETED_KEY)
}

export function saveCompleted(value: ProofMap) {
  localStorage.setItem(COMPLETED_KEY, JSON.stringify(value))
}

export function hasDraft(lines: ProofLine[] | undefined): boolean {
  return Boolean(lines?.some((line) => line.formula.trim() || line.citation.trim()))
}

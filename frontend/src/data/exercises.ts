import data from '../../public/assets/exercises.json'

export type Exercise = {
  id: string
  section: string
  premises: string[]
  conclusion: string
  page: number
}

export type ProofLine = {
  formula: string
  citation: string
}

export const exercises: Exercise[] = data.exercises.map((exercise) => ({
  ...exercise,
  section: exercise.id.split('.').slice(0, 2).join('.'),
}))

export const sections = [...new Set(exercises.map((exercise) => exercise.section))]
  .map((id) => ({ id, title: `第 ${id} 小节` }))

export const rules = data.available_rules

export function emptyProof(exercise: Exercise): ProofLine[] {
  return [
    ...exercise.premises.map((formula) => ({ formula, citation: '' })),
    { formula: '', citation: '' },
  ]
}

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

export type RuleEntry = {
  id: string
  text: string
}

export const exercises: Exercise[] = data.exercises.map((exercise) => ({
  ...exercise,
  section: exercise.id.split('.').slice(0, 2).join('.'),
}))

export const sections = [...new Set(exercises.map((exercise) => exercise.section))]
  .map((id) => ({ id, title: `第 ${id} 小节` }))

export async function loadRuleEntries(): Promise<RuleEntry[]> {
  const response = await fetch(`${import.meta.env.BASE_URL}assets/rules.txt`, { cache: 'no-store' })
  if (!response.ok) throw new Error('规则库资源加载失败。')
  const text = await response.text()
  const entries: RuleEntry[] = []
  let current: RuleEntry | null = null

  const flush = () => {
    if (current) entries.push(current)
    current = null
  }
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim()
    const header = line.match(/^\[(.+)]$/)
    if (header) {
      flush()
      current = { id: header[1], text: '' }
    } else if (!line) {
      flush()
    } else if (current) {
      current.text = current.text ? `${current.text} ${line}` : line
    }
  }
  flush()

  const allowed = new Set(data.available_rules)
  return entries.filter((entry) => allowed.has(entry.id))
}

export function emptyProof(exercise: Exercise): ProofLine[] {
  return [
    ...exercise.premises.map((formula) => ({ formula, citation: '' })),
    { formula: '', citation: '' },
  ]
}

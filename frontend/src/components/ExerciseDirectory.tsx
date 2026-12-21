import { Check, ChevronDown, ChevronRight, Download, Maximize2 } from 'lucide-react'
import { exercises, sections, type Exercise } from '../data/exercises'
import { t, type Language } from '../lib/i18n'
import { hasDraft, type ProofMap } from '../lib/storage'

type Props = {
  language: Language
  completed: ProofMap
  drafts: ProofMap
  collapsed: Record<string, boolean>
  onToggleSection: (section: string) => void
  onSelect: (exercise: Exercise) => void
  onExport: () => void
  onFullscreen: () => void
}

export function ExerciseDirectory({ language, completed, drafts, collapsed, onToggleSection, onSelect, onExport, onFullscreen }: Props) {
  const completeCount = Object.keys(completed).filter((id) => exercises.some((exercise) => exercise.id === id)).length

  return (
    <section className="directory" aria-label={t(language, 'exerciseDirectory')}>
      <header className="directory-head">
        <div className="heading-line">
          <div className="directory-title"><h1>{t(language, 'exerciseDirectory')}</h1><span>{t(language, 'completed')} {completeCount} / {exercises.length}</span></div>
          <div className="head-actions">
            <button className="button secondary" onClick={onExport}><Download size={15} />{t(language, 'exportDocument')}</button>
            <button className="button secondary" onClick={onFullscreen}><Maximize2 size={14} />{t(language, 'fullscreen')}</button>
          </div>
        </div>
        <p>{t(language, 'selectExercise')}</p>
      </header>
      <div className="catalogue">
        {sections.map((section) => {
          const items = exercises.filter((exercise) => exercise.section === section.id)
          const isCollapsed = collapsed[section.id]
          return (
            <section className="exercise-section" key={section.id}>
              <button className="section-heading" onClick={() => onToggleSection(section.id)} aria-expanded={!isCollapsed}>
                {isCollapsed ? <ChevronRight size={16} /> : <ChevronDown size={16} />}
                <h2>{section.id}　{t(language, 'section')}</h2><span>{t(language, 'exerciseCount').replace('{count}', String(items.length))}</span>
              </button>
              {!isCollapsed && <div className="exercise-list">
                {items.map((exercise) => {
                  const done = Boolean(completed[exercise.id])
                  const draft = !done && hasDraft(drafts[exercise.id])
                  return (
                    <button className="exercise" key={exercise.id} onClick={() => onSelect(exercise)}>
                      <span className="exercise-number">{exercise.id}</span>
                      <span className="exercise-body">
                        <span className="logic-line"><span className="logic-label">{t(language, 'premises')}</span><span className="logic">{exercise.premises.join(', ')}</span></span>
                        <span className="logic-line"><span className="logic-label">{t(language, 'conclusion')}</span><span className="logic">{exercise.conclusion}</span></span>
                      </span>
                      <span className="exercise-state">
                        {draft && <span className="draft-label">{t(language, 'draft')}</span>}
                        <span className={`completion ${done ? 'done' : ''}`} aria-label={done ? t(language, 'done') : draft ? t(language, 'hasDraft') : t(language, 'notDone')}>{done && <Check size={13} strokeWidth={2.2} />}</span>
                      </span>
                    </button>
                  )
                })}
              </div>}
            </section>
          )
        })}
      </div>
    </section>
  )
}

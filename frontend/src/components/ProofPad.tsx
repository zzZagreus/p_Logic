import { useEffect, useRef, useState } from 'react'
import { ArrowLeft, BookOpen, Check, CheckCircle2, CircleAlert, Maximize2, Minimize2, Plus, Trash2 } from 'lucide-react'
import { emptyProof, loadRuleEntries, type Exercise, type ProofLine, type RuleEntry } from '../data/exercises'
import { t, type Language } from '../lib/i18n'
import { checkProofKernel } from '../lib/kernel'

export type LineStatus = 'idle' | 'editing' | 'incomplete' | 'valid' | 'error'
export type CheckedLine = { status: LineStatus; message?: string }

type Props = {
  language: Language
  exercise: Exercise
  initialRows?: ProofLine[]
  fullscreen: boolean
  kernelReady: boolean
  onBack: () => void
  onFullscreen: () => void
  onJumpToTextbook: (page: number) => void
  onDraftChange: (rows: ProofLine[]) => void
  onEdit: () => void
  onComplete: (rows: ProofLine[]) => void
  notify: (message: string) => void
}

export function ProofPad({ language, exercise, initialRows, fullscreen, kernelReady, onBack, onFullscreen, onJumpToTextbook, onDraftChange, onEdit, onComplete, notify }: Props) {
  const [rows, setRows] = useState<ProofLine[]>(initialRows?.length ? initialRows : emptyProof(exercise))
  const [activeIndex, setActiveIndex] = useState<number | null>(null)
  const [checks, setChecks] = useState<CheckedLine[]>([])
  const [showRules, setShowRules] = useState(true)
  const [ruleEntries, setRuleEntries] = useState<RuleEntry[]>([])
  const [ruleQuery, setRuleQuery] = useState('')
  const root = useRef<HTMLElement>(null)
  const lastActiveIndex = useRef(0)

  useEffect(() => {
    setRows(initialRows?.length ? initialRows : emptyProof(exercise))
    setChecks([])
    setActiveIndex(null)
  }, [exercise.id])
  useEffect(() => onDraftChange(rows), [rows])
  useEffect(() => {
    let cancelled = false
    loadRuleEntries()
      .then((entries) => { if (!cancelled) setRuleEntries(entries) })
      .catch((error) => notify(error.message || String(error)))
    return () => { cancelled = true }
  }, [])

  function collectProof() {
    const lines: string[] = []
    const lineMap: number[] = []
    rows.forEach((row, index) => {
      const formula = row.formula.trim()
      if (!formula) return
      const citation = row.citation.trim()
      lines.push(citation ? `${formula} | ${citation}` : formula)
      lineMap.push(index)
    })
    return { text: lines.join('\n'), lineMap }
  }

  function resultLine(result: string, lineMap: number[]): number | null {
    const match = result.match(/Proof line (\d+)/)
    return match ? lineMap[Number(match[1]) - 1] ?? null : null
  }

  useEffect(() => {
    if (!kernelReady) return
    const timer = window.setTimeout(() => {
      const { text, lineMap } = collectProof()
      if (!text) { setChecks([]); return }
      const result = checkProofKernel(text)
      if (result === '证明成立') {
        setChecks(rows.map((row) => row.formula.trim() ? { status: 'valid' } : { status: 'idle' }))
        return
      }
      const errorIndex = resultLine(result, lineMap)
      setChecks(rows.map((_, index) => {
        if (index === activeIndex) return { status: 'editing' }
        if (index === errorIndex) return { status: 'error', message: result }
        return { status: 'idle' }
      }))
    }, 650)
    return () => window.clearTimeout(timer)
  }, [rows, activeIndex, exercise, kernelReady])

  function updateLine(index: number, field: keyof ProofLine, value: string) {
    onEdit()
    setRows((current) => current.map((row, rowIndex) => rowIndex === index ? { ...row, [field]: value } : row))
    setChecks((current) => current.map((result, rowIndex) => rowIndex === index ? { status: 'editing' } : result))
  }

  function focusLine(index: number, field: 'formula' | 'citation' = 'formula', atEnd = false) {
    window.setTimeout(() => {
      const input = root.current?.querySelector<HTMLInputElement>(`[data-line="${index}"][data-field="${field}"]`)
      input?.focus()
      if (atEnd) input?.setSelectionRange(input.value.length, input.value.length)
    }, 0)
  }

  function addLine(after = rows.length - 1) {
    const next = after + 1
    onEdit()
    setRows((current) => [...current.slice(0, next), { formula: '', citation: '' }, ...current.slice(next)])
    lastActiveIndex.current = next
    setActiveIndex(next)
    focusLine(next)
  }

  function removeLine(index: number) {
    onEdit()
    if (rows.length === 1) {
      setRows(emptyProof(exercise))
      setChecks([])
      return
    }
    setRows((current) => current.filter((_, rowIndex) => rowIndex !== index))
    setActiveIndex(null)
  }

  function handleFormulaKeyDown(event: React.KeyboardEvent<HTMLInputElement>, index: number) {
    if (event.nativeEvent.isComposing) return
    if (event.key === 'Tab') {
      event.preventDefault()
      const target = event.currentTarget
      const start = target.selectionStart ?? rows[index].formula.length
      const end = target.selectionEnd ?? start
      updateLine(index, 'formula', `${rows[index].formula.slice(0, start)}  ${rows[index].formula.slice(end)}`)
      window.setTimeout(() => { target.selectionStart = target.selectionEnd = start + 2 }, 0)
      return
    }
    if (event.key === 'Enter') {
      event.preventDefault()
      focusLine(index, 'citation')
      return
    }
    if ((event.key === 'Backspace' || event.key === 'Delete') && !rows[index].formula.trim()) {
      event.preventDefault()
      removeLine(index)
      focusLine(Math.max(0, index - 1), 'formula', true)
    }
  }

  function insertRule(rule: string) {
    const index = Math.min(activeIndex ?? lastActiveIndex.current, rows.length - 1)
    const citation = rows[index]?.citation.trim() ?? ''
    updateLine(index, 'citation', citation ? `${citation}, ${rule}` : rule)
    setActiveIndex(index)
    focusLine(index, 'citation')
  }

  function handleCheck() {
    if (!kernelReady) { notify(t(language, 'kernelNotReady')); return }
    const nonEmpty = rows.filter((row) => row.formula.trim() || row.citation.trim())
    if (!nonEmpty.length) { notify(t(language, 'writeProofFirst')); return }
    if (rows.some((row) => !row.formula.trim() && row.citation.trim())) {
      setChecks(rows.map((row) => !row.formula.trim() && row.citation.trim()
        ? { status: 'incomplete', message: t(language, 'missingBody') }
        : { status: 'idle' }))
      notify(t(language, 'incompleteNotice'))
      return
    }

    const { text, lineMap } = collectProof()
    const result = checkProofKernel(text)
    if (result === '证明成立') {
      setChecks(rows.map((row) => row.formula.trim() ? { status: 'valid' } : { status: 'idle' }))
      onComplete(nonEmpty)
      notify(t(language, 'proofPassed'))
      return
    }
    const index = resultLine(result, lineMap)
    setChecks(rows.map((_, rowIndex) => rowIndex === index
      ? { status: 'error', message: result }
      : { status: 'idle' }))
    notify(t(language, 'errorFound'))
  }

  const normalizedQuery = ruleQuery.trim().toLowerCase()
  const filteredRules = ruleEntries.filter((entry) => `${entry.id} ${entry.text}`.toLowerCase().includes(normalizedQuery))

  return (
    <section className="proof-pad" ref={root} aria-label={`Proof pad: ${exercise.id}`}>
      <header className="pad-topbar">
        <button className="back-button" onClick={onBack}><ArrowLeft size={16} />{t(language, 'directory')}</button>
        <span className="pad-exercise-id">{exercise.id}</span>
        <button className="icon-button fullscreen-pad" onClick={onFullscreen} aria-label={fullscreen ? '退出全屏' : '全屏'}>{fullscreen ? <Minimize2 size={16} /> : <Maximize2 size={16} />}</button>
      </header>
      <div className="pad-scroll">
        <div className="problem">
          <div className="problem-heading"><h1>{t(language, 'exercise')} {exercise.id}</h1><button className="textbook-link" onClick={() => onJumpToTextbook(exercise.page)}><BookOpen size={15} />{t(language, 'viewPage')}</button></div>
          <div className="problem-logic"><span>{t(language, 'premises')}</span><div>{exercise.premises.join(', ')}</div><span>{t(language, 'conclusion')}</span><div>{exercise.conclusion}</div></div>
        </div>

        <div className="proof-content">
          <div className="proof-title"><h2>{t(language, 'proof')}</h2><span>{t(language, 'editingQuiet')}</span></div>
          <div className="proof-table" role="group" aria-label="逐行证明编辑区">
            {rows.map((row, index) => {
              const result = checks[index] ?? { status: 'idle' as const }
              return (
                <div className={`proof-line ${result.status}`} key={index}>
                  <div className="proof-row">
                    <div className="line-number">
                      <span>{index + 1}</span>
                      {result.status === 'valid' && <CheckCircle2 className="line-valid" size={13} />}
                      {result.status === 'error' && <CircleAlert className="line-error" size={13} />}
                    </div>
                    <div className="formula-field"><input data-line={index} data-field="formula" value={row.formula} onChange={(event) => updateLine(index, 'formula', event.target.value)} onFocus={() => { lastActiveIndex.current = index; setActiveIndex(index) }} onBlur={() => setActiveIndex(null)} onKeyDown={(event) => handleFormulaKeyDown(event, index)} placeholder={t(language, 'formulaPlaceholder')} aria-label={`${language === 'zh' ? '第' : 'Line'} ${index + 1}${language === 'zh' ? ' 行公式' : ' formula'}`} /></div>
                    <div className="citation-field"><input data-line={index} data-field="citation" value={row.citation} onChange={(event) => updateLine(index, 'citation', event.target.value)} onFocus={() => { lastActiveIndex.current = index; setActiveIndex(index) }} onBlur={() => setActiveIndex(null)} onKeyDown={(event) => { if (event.key === 'Enter') { event.preventDefault(); addLine(index) } }} placeholder={t(language, 'citationPlaceholder')} aria-label={`${language === 'zh' ? '第' : 'Line'} ${index + 1}${language === 'zh' ? ' 行引用' : ' citation'}`} /></div>
                    <button className="delete-line" onClick={() => removeLine(index)} aria-label={`${language === 'zh' ? '删除第' : 'Delete line'} ${index + 1}${language === 'zh' ? ' 行' : ''}`}><Trash2 size={14} /></button>
                  </div>
                  {result.message && <div className="line-message" role="alert"><CircleAlert size={13} />{result.message}</div>}
                </div>
              )
            })}
          </div>
          <button className="add-line" onClick={() => addLine()}><Plus size={15} />{t(language, 'addLine')}</button>

          <div className="rules-panel">
            <div className="rules-heading">
              <h2>{t(language, 'availableRules')}<span>{t(language, 'clickToInsert')}</span></h2>
              <button className="button secondary rules-toggle" onClick={() => setShowRules((value) => !value)}>{t(language, showRules ? 'hideRules' : 'showRules')}</button>
            </div>
            {showRules && <>
              <input className="rule-search" type="search" value={ruleQuery} onChange={(event) => setRuleQuery(event.target.value)} placeholder={t(language, 'searchRules')} aria-label={t(language, 'searchRules')} />
              {ruleEntries.length === 0 && normalizedQuery === '' && <p className="rule-empty">{t(language, 'ruleLoading')}</p>}
              {filteredRules.length === 0 && normalizedQuery !== '' && <p className="rule-empty">{t(language, 'noRulesFound')}</p>}
              <div className="rule-list">{filteredRules.map((entry) => <button key={entry.id} title={entry.text} onClick={() => insertRule(entry.id)}><strong>{entry.id}</strong><span>{entry.text}</span></button>)}</div>
            </>}
          </div>
        </div>
        <footer className="check-dock">
          <span>{t(language, kernelReady ? 'kernelFooter' : 'kernelFooterLoading')}</span>
          <button className="button check-button" onClick={handleCheck} disabled={!kernelReady}><Check size={16} />{t(language, 'check')}</button>
        </footer>
      </div>
    </section>
  )
}

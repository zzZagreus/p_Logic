import { useEffect, useRef, useState } from 'react'
import { Moon, Sun } from 'lucide-react'
import { ExerciseDirectory } from './components/ExerciseDirectory'
import { ProofPad } from './components/ProofPad'
import { TextbookReader } from './components/TextbookReader'
import { exercises, type Exercise, type ProofLine } from './data/exercises'
import { t, type Language } from './lib/i18n'
import { initializeKernel } from './lib/kernel'
import { loadCompleted, loadDrafts, saveCompleted, saveDrafts } from './lib/storage'

export default function App() {
  const [theme, setTheme] = useState<'light' | 'dark'>(() => localStorage.getItem('p-logic.theme') === 'dark' ? 'dark' : 'light')
  const [language, setLanguage] = useState<Language>(() => localStorage.getItem('p-logic.language') === 'en' ? 'en' : 'zh')
  const [selected, setSelected] = useState<Exercise | null>(null)
  const [drafts, setDrafts] = useState(loadDrafts)
  const [completed, setCompleted] = useState(loadCompleted)
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({ '11.2': true, '11.3': true })
  const [fullscreen, setFullscreen] = useState(false)
  const [page, setPage] = useState(63)
  const [zoom, setZoom] = useState(100)
  const [leftWidth, setLeftWidth] = useState(49)
  const [kernelStatus, setKernelStatus] = useState<'loading' | 'ready' | 'error'>('loading')
  const [kernelCount, setKernelCount] = useState(0)
  const [kernelError, setKernelError] = useState('')
  const [toast, setToast] = useState('')
  const mainRef = useRef<HTMLElement>(null)
  const toastTimer = useRef<number | null>(null)

  useEffect(() => {
    document.documentElement.classList.toggle('dark', theme === 'dark')
    localStorage.setItem('p-logic.theme', theme)
  }, [theme])
  useEffect(() => {
    document.documentElement.lang = language === 'zh' ? 'zh-CN' : 'en'
    localStorage.setItem('p-logic.language', language)
  }, [language])
  useEffect(() => saveDrafts(drafts), [drafts])
  useEffect(() => saveCompleted(completed), [completed])
  useEffect(() => {
    initializeKernel()
      .then((count) => {
        setKernelCount(count)
        setKernelStatus('ready')
      })
      .catch((error) => {
        setKernelError(error.message || String(error))
        setKernelStatus('error')
      })
  }, [])

  function notify(message: string) {
    setToast(message)
    if (toastTimer.current) window.clearTimeout(toastTimer.current)
    toastTimer.current = window.setTimeout(() => setToast(''), 3200)
  }

  function updateDraft(id: string, rows: ProofLine[]) {
    setDrafts((current) => ({ ...current, [id]: rows }))
  }

  function invalidateCompletion(id: string) {
    setCompleted((current) => {
      const next = { ...current }
      delete next[id]
      return next
    })
  }

  function completeProof(id: string, rows: ProofLine[]) {
    setCompleted((current) => ({ ...current, [id]: rows }))
  }

  function jumpToTextbook(nextPage: number) {
    setPage(nextPage)
    setFullscreen(false)
    if (window.matchMedia('(max-width: 900px)').matches) window.scrollTo({ top: 0, behavior: 'smooth' })
  }

  function exportDocument() {
    const records = exercises.filter((exercise) => completed[exercise.id])
    if (!records.length) {
      notify(t(language, 'exportEmpty'))
      return
    }
    const content = [
      language === 'zh' ? '# P_Logic 已完成证明' : '# P_Logic completed proofs',
      '',
      ...records.flatMap((exercise) => [
        `## ${exercise.id}`,
        '',
        `${t(language, 'premises')}: ${exercise.premises.join(', ')}`,
        '',
        `${t(language, 'conclusion')}: ${exercise.conclusion}`,
        '',
        ...completed[exercise.id].map((line, index) => `${index + 1}. ${line.formula}　〔${line.citation}〕`),
        '',
      ]),
    ].join('\n')
    const url = URL.createObjectURL(new Blob([content], { type: 'text/markdown;charset=utf-8' }))
    const anchor = document.createElement('a')
    anchor.href = url
    anchor.download = 'P_Logic-completed-proofs.md'
    anchor.click()
    URL.revokeObjectURL(url)
    notify(t(language, 'exportDone').replace('{count}', String(records.length)))
  }

  function startResize(event: React.PointerEvent<HTMLDivElement>) {
    if (window.matchMedia('(max-width: 900px)').matches) return
    event.currentTarget.setPointerCapture(event.pointerId)
    const move = (pointer: PointerEvent) => {
      const rect = mainRef.current?.getBoundingClientRect()
      if (!rect) return
      setLeftWidth(Math.min(72, Math.max(28, ((pointer.clientX - rect.left) / rect.width) * 100)))
    }
    const stop = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop, { once: true })
  }

  const kernelMessage = kernelStatus === 'ready'
    ? `${t(language, 'kernelConnected')} · ${kernelCount} ${t(language, 'rulesUnit')}`
    : kernelStatus === 'error'
      ? `${t(language, 'kernelFailed')}: ${kernelError}`
      : t(language, 'kernelLoading')

  return (
    <div className={`app ${fullscreen ? 'is-fullscreen' : ''}`}>
      <header className="topbar">
        <div className="brand">P_LOGIC</div><div className="top-divider" /><div className="book-name">{t(language, 'bookTitle')}</div>
        <div className={`top-status ${kernelStatus}`}><span />{kernelMessage} · {t(language, 'storage')}</div>
        <button className="icon-button language-toggle" onClick={() => setLanguage(language === 'zh' ? 'en' : 'zh')} aria-label={language === 'zh' ? 'Switch to English' : '切换到中文'}>{language === 'zh' ? 'EN' : '中文'}</button>
        <button className="icon-button theme-toggle" onClick={() => setTheme(theme === 'light' ? 'dark' : 'light')} aria-label={t(language, theme === 'light' ? 'themeToDark' : 'themeToLight')}>{theme === 'light' ? <Moon size={16} /> : <Sun size={16} />}</button>
      </header>
      <main className="main" ref={mainRef} style={{ gridTemplateColumns: `${leftWidth}fr 7px ${100 - leftWidth}fr` }}>
        {!fullscreen && <>
          <TextbookReader language={language} page={page} onPageChange={(value) => setPage(Math.min(77, Math.max(1, value)))} zoom={zoom} onZoomChange={setZoom} />
          <div className="splitter" role="separator" aria-label="调整教材与操作区宽度" aria-valuenow={Math.round(leftWidth)} tabIndex={0} onPointerDown={startResize} onKeyDown={(event) => { if (event.key === 'ArrowLeft') setLeftWidth((value) => Math.max(28, value - 2)); if (event.key === 'ArrowRight') setLeftWidth((value) => Math.min(72, value + 2)) }}><div className="split-grip"><i /><i /><i /></div></div>
        </>}
        <div className="work-area">
          {selected ? <ProofPad
            key={selected.id}
            language={language}
            exercise={selected}
            initialRows={drafts[selected.id] ?? completed[selected.id]}
            fullscreen={fullscreen}
            kernelReady={kernelStatus === 'ready'}
            onBack={() => setSelected(null)}
            onFullscreen={() => setFullscreen((value) => !value)}
            onJumpToTextbook={jumpToTextbook}
            onDraftChange={(rows) => updateDraft(selected.id, rows)}
            onEdit={() => invalidateCompletion(selected.id)}
            onComplete={(rows) => completeProof(selected.id, rows)}
            notify={notify}
          /> : <ExerciseDirectory
            language={language}
            completed={completed}
            drafts={drafts}
            collapsed={collapsed}
            onToggleSection={(section) => setCollapsed((current) => ({ ...current, [section]: !current[section] }))}
            onSelect={setSelected}
            onExport={exportDocument}
            onFullscreen={() => setFullscreen(true)}
          />}
        </div>
      </main>
      {toast && <div className="toast" role="status">{toast}</div>}
    </div>
  )
}

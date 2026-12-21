import { ChevronLeft, ChevronRight, ZoomIn, ZoomOut } from 'lucide-react'
import { t, type Language } from '../lib/i18n'

type Props = {
  language: Language
  page: number
  onPageChange: (page: number) => void
  zoom: number
  onZoomChange: (zoom: number) => void
}

export function TextbookReader({ language, page, onPageChange, zoom, onZoomChange }: Props) {
  const source = `${import.meta.env.BASE_URL}assets/textbook.pdf#page=${page}&zoom=${zoom}`

  return (
    <section className="reader" aria-label={t(language, 'textbook')}>
      <div className="reader-toolbar">
        <h2>{t(language, 'textbook')}</h2>
        <div className="reader-controls">
          <button className="icon-button" aria-label={t(language, 'previousPage')} disabled={page <= 1} onClick={() => onPageChange(page - 1)}><ChevronLeft size={16} /></button>
          <span className="page-count">{page} / 77</span>
          <button className="icon-button" aria-label={t(language, 'nextPage')} disabled={page >= 77} onClick={() => onPageChange(page + 1)}><ChevronRight size={16} /></button>
          <span className="reader-tool-divider" />
          <button className="icon-button" aria-label={t(language, 'zoomOut')} disabled={zoom <= 50} onClick={() => onZoomChange(Math.max(50, zoom - 10))}><ZoomOut size={16} /></button>
          <button className="zoom-button" onClick={() => onZoomChange(100)} aria-label={t(language, 'zoomReset')}>{zoom}%</button>
          <button className="icon-button" aria-label={t(language, 'zoomIn')} disabled={zoom >= 200} onClick={() => onZoomChange(Math.min(200, zoom + 10))}><ZoomIn size={16} /></button>
        </div>
      </div>
      <iframe className="pdf-frame" src={source} title={t(language, 'bookTitle')} />
    </section>
  )
}

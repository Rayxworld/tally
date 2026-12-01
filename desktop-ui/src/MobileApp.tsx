import { useRef, useState } from 'react'
import './MobileApp.css'

type PickedFile = {
  name: string
  size: number
  type: string
}

function formatSize(bytes: number) {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

export default function MobileApp() {
  const picker = useRef<HTMLInputElement>(null)
  const [files, setFiles] = useState<PickedFile[]>([])

  function handleFiles(selection: FileList | null) {
    if (!selection) return
    setFiles(Array.from(selection).map(file => ({
      name: file.name,
      size: file.size,
      type: file.type || 'Unknown file type',
    })))
  }

  return (
    <main className="mobile-shell">
      <header className="mobile-header">
        <div className="mobile-brand-mark">T</div>
        <div>
          <div className="mobile-brand">Tally</div>
          <div className="mobile-byline">by Rayxworld</div>
        </div>
        <span className="mobile-version">ANDROID</span>
      </header>

      <section className="mobile-welcome">
        <div className="mobile-eyebrow">FILE ORGANIZATION, WITH CONTROL</div>
        <h1>Your files.<br /><span>Your way.</span></h1>
        <p>Tally helps you bring order to your files without moving anything behind your back.</p>
      </section>

      <section className="mobile-panel">
        <div className="mobile-panel-icon">▤</div>
        <h2>Android preview</h2>
        <p>The Android interface is now running. Full folder access, safe move previews, approval and undo are still being connected to Android storage.</p>
        <button className="mobile-primary" onClick={() => picker.current?.click()}>
          Choose files to preview
        </button>
        <input
          ref={picker}
          className="mobile-hidden-input"
          type="file"
          multiple
          onChange={event => handleFiles(event.target.files)}
        />
        <div className="mobile-note">Preview only — your files will not be moved, renamed or deleted.</div>
      </section>

      {files.length > 0 && (
        <section className="mobile-files">
          <div className="mobile-files-heading">
            <h2>Selected files</h2>
            <span>{files.length}</span>
          </div>
          {files.map((file, index) => (
            <div className="mobile-file" key={`${file.name}-${index}`}>
              <div className="mobile-file-icon">▧</div>
              <div className="mobile-file-info">
                <div className="mobile-file-name">{file.name}</div>
                <div className="mobile-file-meta">{file.type} · {formatSize(file.size)}</div>
              </div>
            </div>
          ))}
          <button className="mobile-secondary" onClick={() => { setFiles([]); if (picker.current) picker.current.value = '' }}>
            Clear selection
          </button>
        </section>
      )}

      <footer className="mobile-footer">
        <span>Completely free.</span>
        <span>Nothing changes without your approval.</span>
      </footer>
    </main>
  )
}

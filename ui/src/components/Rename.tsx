import { useState } from 'react'
import { run, update } from '../store'

export function Rename({ what, id, value }: { what: 'tab' | 'workspace'; id: number; value: string }): React.JSX.Element {
  const [name, setName] = useState(value)
  const save = async (e: React.FormEvent): Promise<void> => {
    e.preventDefault()
    const next = name.trim()
    const done =
      what === 'tab' ? await run({ op: 'renameTab', tab: id, name: next || undefined }) : next ? await run({ op: 'renameWorkspace', workspace: id, name: next }) : null
    if (done) update({ dialog: null })
  }
  return (
    <form className="dialog rename" onSubmit={(e) => void save(e)}>
      <h2>Rename {what}</h2>
      <input autoFocus value={name} onChange={(e) => setName(e.target.value)} onFocus={(e) => e.target.select()} maxLength={80} spellCheck={false} />
      {what === 'tab' && <span className="muted small">Leave it empty to name the tab after its pane again.</span>}
      <div className="row end">
        <button type="button" className="btn" onClick={() => update({ dialog: null })}>
          Cancel
        </button>
        <button type="submit" className="btn primary" disabled={what === 'workspace' && !name.trim()}>
          Rename
        </button>
      </div>
    </form>
  )
}

import { useEffect, useMemo, useRef, useState } from 'react'
import { leaves, paneAddress, run, tabLabel, update, useStore } from '../store'
import { terminals } from '../terminals'
import type { Pane, Workspace } from '../types'
import { KindIcon, kindLabel, shownKind, StateDot } from './icons'

type Filter = 'all' | 'blocked' | 'working' | 'done' | 'idle'

const FILTERS: Array<{ key: Filter; label: string }> = [
  { key: 'all', label: 'All' },
  { key: 'blocked', label: 'Needs you' },
  { key: 'working', label: 'Working' },
  { key: 'done', label: 'Done' },
  { key: 'idle', label: 'Idle' }
]

interface Row {
  pane: Pane
  workspace: Workspace
  tab: string
  address: string
  text: string
}

function passes(pane: Pane, filter: Filter): boolean {
  if (filter === 'all') return true
  if (pane.status !== 'running' || shownKind(pane) === 'shell') return false
  return filter === 'idle' ? pane.agent === 'idle' || pane.agent === 'unknown' : pane.agent === filter
}

export function Goto(): React.JSX.Element {
  const s = useStore((x) => x)
  const [query, setQuery] = useState('')
  const [filter, setFilter] = useState<Filter>('all')
  const [picked, setPicked] = useState(0)
  const list = useRef<HTMLDivElement>(null)

  const rows = useMemo(() => {
    const all: Row[] = []
    for (const workspace of s.state.workspaces) {
      const machine = s.state.machines.find((m) => m.id === workspace.machine)?.label ?? ''
      workspace.tabs.forEach((tab, index) => {
        const label = tabLabel(s, tab, index)
        for (const id of leaves(tab.layout)) {
          const pane = s.panes.get(id)
          if (!pane) continue
          const address = paneAddress(s, id) ?? ''
          const text = [pane.name, kindLabel(pane), label, workspace.name, machine, pane.cwd, address].join(' ').toLowerCase()
          all.push({ pane, workspace, tab: label, address, text })
        }
      })
    }
    const words = query.toLowerCase().split(/\s+/).filter(Boolean)
    return all.filter((row) => passes(row.pane, filter) && words.every((word) => row.text.includes(word)))
  }, [s, query, filter])

  const at = Math.min(picked, Math.max(0, rows.length - 1))
  useEffect(() => {
    list.current?.querySelector('.goto-row.active')?.scrollIntoView({ block: 'nearest' })
  }, [at, rows.length])

  const jump = (row: Row | undefined): void => {
    if (!row) return
    update({ dialog: null })
    void run({ op: 'focusPane', pane: row.pane.id }).then(() => window.setTimeout(() => terminals.focus(row.pane.id), 0))
  }

  const section = (step: 1 | -1): void => {
    const here = rows[at]?.workspace.id
    const starts = rows.map((row, i) => (rows[i - 1]?.workspace.id !== row.workspace.id ? i : -1)).filter((i) => i >= 0)
    const current = starts.findIndex((start, i) => rows[start]?.workspace.id === here && (starts[i + 1] ?? rows.length) > at)
    const next = starts[(current + step + starts.length) % starts.length]
    if (next !== undefined) setPicked(next)
  }

  const onKey = (e: React.KeyboardEvent): void => {
    const move = (to: number): void => {
      e.preventDefault()
      if (rows.length > 0) setPicked((to + rows.length) % rows.length)
    }
    if (e.key === 'ArrowDown' || (e.ctrlKey && e.key === 'n')) move(at + 1)
    else if (e.key === 'ArrowUp' || (e.ctrlKey && e.key === 'p')) move(at - 1)
    else if (e.key === 'PageDown') (e.preventDefault(), section(1))
    else if (e.key === 'PageUp') (e.preventDefault(), section(-1))
    else if (e.key === 'Enter') (e.preventDefault(), jump(rows[at]))
    else if (e.key === 'Tab') {
      e.preventDefault()
      const i = FILTERS.findIndex((f) => f.key === filter)
      setFilter(FILTERS[(i + (e.shiftKey ? FILTERS.length - 1 : 1)) % FILTERS.length]?.key ?? 'all')
      setPicked(0)
    }
  }

  return (
    <div className="dialog goto">
      <input
        autoFocus
        className="goto-input"
        placeholder="Jump to a pane: name, agent, tab, workspace or folder"
        value={query}
        spellCheck={false}
        onChange={(e) => (setQuery(e.target.value), setPicked(0))}
        onKeyDown={onKey}
      />
      <div className="goto-filters">
        {FILTERS.map((f) => (
          <button key={f.key} className={f.key === filter ? 'on' : ''} onClick={() => (setFilter(f.key), setPicked(0))}>
            {f.label}
          </button>
        ))}
      </div>
      <div className="goto-list" ref={list}>
        {rows.length === 0 && <div className="empty-hint">Nothing matches.</div>}
        {rows.map((row, i) => (
          <div key={row.pane.id}>
            {rows[i - 1]?.workspace.id !== row.workspace.id && (
              <div className="goto-head">
                <span>{row.workspace.name}</span>
                <span className="muted">{row.workspace.cwd}</span>
              </div>
            )}
            <div className={`goto-row${i === at ? ' active' : ''}`} onMouseMove={() => i !== at && setPicked(i)} onClick={() => jump(row)}>
              <StateDot state={row.pane.agent === 'unknown' && shownKind(row.pane) !== 'shell' ? 'idle' : row.pane.agent} exited={row.pane.status === 'exited'} />
              <KindIcon kind={shownKind(row.pane)} agent={row.pane.agentKind} />
              <span className="goto-name">{row.pane.name}</span>
              <span className="goto-kind">{kindLabel(row.pane)}</span>
              <span className="goto-tab">{row.tab}</span>
              <span className="goto-address">{row.address}</span>
            </div>
          </div>
        ))}
      </div>
      <div className="goto-foot muted">↑↓ choose · Enter jump · Tab filter · PgUp/PgDn workspace · Esc close</div>
    </div>
  )
}

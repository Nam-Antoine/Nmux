import { send, sure } from './api'
import { shownKind } from './components/icons'
import { terminals } from './terminals'
import { activeTab, activeWorkspace, getStore, leaves, run, tabLabel, togglePanel, undoLast, update } from './store'
import type { PaneSpec, Settings, Side } from './types'

interface Prefix {
  label: string
  key: string
  byte: string
}

const CTRL_B: Prefix = { label: 'Ctrl+B', key: 'b', byte: '\x02' }

export const PREFIXES: Record<string, Prefix> = {
  b: CTRL_B,
  a: { label: 'Ctrl+A', key: 'a', byte: '\x01' },
  space: { label: 'Ctrl+Space', key: ' ', byte: '\x00' }
}

export function prefixOf(settings: Settings): Prefix {
  return PREFIXES[settings.prefix] ?? CTRL_B
}

export function bindings(prefix: string): Array<[string, string]> {
  return [
    ['c', 'New Claude Code tab'],
    ['s', 'New shell tab'],
    ['v', 'Split right (shell)'],
    ['-', 'Split down (shell)'],
    ['V', 'Split right (Claude Code)'],
    ['_', 'Split down (Claude Code)'],
    ['h j k l / arrows', 'Move between panes'],
    ['H J K L', 'Resize the focused pane'],
    ['z', 'Zoom the focused pane'],
    ['[', 'Copy mode: move, search and copy with the keyboard'],
    ['x', 'Close pane'],
    ['X', 'Close tab'],
    ['T', 'Rename tab'],
    ['n / p', 'Next / previous tab'],
    ['1–9', 'Jump to tab'],
    ['a', 'Jump to any pane or agent'],
    ['Alt+1–9', 'Jump to that agent, in workspace order'],
    ['w', 'Next workspace'],
    ['Shift+1–9', 'Jump to that workspace'],
    ['N', 'New workspace'],
    ['W', 'Rename workspace'],
    ['D', 'Close workspace'],
    ['b', 'Toggle sidebar'],
    ['f', 'Files panel'],
    ['o', 'Ports panel'],
    ['g', 'Changes panel'],
    [prefix, `Send ${prefix} to the pane`],
    ['?', 'This help']
  ]
}

const SIDES: Record<string, Side> = {
  h: 'left',
  j: 'down',
  k: 'up',
  l: 'right',
  arrowleft: 'left',
  arrowdown: 'down',
  arrowup: 'up',
  arrowright: 'right'
}

let prefixTimer: number | undefined

function arm(on: boolean): void {
  window.clearTimeout(prefixTimer)
  update({ prefix: on })
  if (on) prefixTimer = window.setTimeout(() => update({ prefix: false }), 3000)
}

const claude: PaneSpec = { kind: 'claude' }
const shell: PaneSpec = { kind: 'shell' }

export function handleKey(ev: KeyboardEvent): boolean {
  const s = getStore()
  if (s.dialog) return false
  const key = ev.key
  const prefix = prefixOf(s.state.settings)
  const isPrefix = ev.ctrlKey && !ev.shiftKey && !ev.altKey && key.toLowerCase() === prefix.key

  if (!s.prefix) {
    const direct = key.toLowerCase()
    if (isPrefix) {
      arm(true)
      return true
    }
    if (ev.ctrlKey && !ev.shiftKey && !ev.altKey && direct === 'z') return undoLast()
    const focused = activeTab(s)?.focused
    if (ev.ctrlKey && ev.shiftKey && !ev.altKey && (direct === 'o' || direct === 'e') && focused !== undefined) {
      void run({ op: 'splitPane', target: focused, dir: direct === 'o' ? 'right' : 'down', pane: shell })
      return true
    }
    return false
  }

  if (key === 'Control' || key === 'Shift' || key === 'Alt' || key === 'Meta') return true
  arm(false)

  const ws = activeWorkspace(s)
  const tab = activeTab(s)
  const pane = tab?.focused
  const lower = key.toLowerCase()
  const digit = /^Digit([1-9])$/.exec(ev.code)?.[1]

  if (isPrefix) {
    if (pane !== undefined) send({ op: 'write', pane, data: prefix.byte })
    return true
  }
  if (key === 'Escape') return true
  if (digit && ev.altKey) {
    const agents = s.state.workspaces
      .flatMap((w) => w.tabs.flatMap((t) => leaves(t.layout)))
      .filter((id) => {
        const p = s.panes.get(id)
        return p !== undefined && shownKind(p) !== 'shell'
      })
    const target = agents[Number(digit) - 1]
    if (target !== undefined) void run({ op: 'focusPane', pane: target })
    return true
  }
  if (digit && ev.shiftKey) {
    const target = s.state.workspaces[Number(digit) - 1]
    if (target) void run({ op: 'selectWorkspace', workspace: target.id })
    return true
  }
  if (key === '?') return update({ dialog: { type: 'help' } }), true
  if (key === 'N') return update({ dialog: { type: 'workspace' } }), true
  if (key === 'a') return update({ dialog: { type: 'goto' } }), true
  if (key === 'b') return update({ sidebarOpen: !s.sidebarOpen }), true
  if (key === 'f') return togglePanel('files'), true
  if (key === 'o') return togglePanel('ports'), true
  if (key === 'g') return togglePanel('changes'), true
  if (!ws || !tab || pane === undefined) return true

  if (key === 'c') void run({ op: 'createTab', workspace: ws.id, pane: claude })
  else if (key === 's') void run({ op: 'createTab', workspace: ws.id, pane: shell })
  else if (key === 'v') void run({ op: 'splitPane', target: pane, dir: 'right', pane: shell })
  else if (key === '-') void run({ op: 'splitPane', target: pane, dir: 'down', pane: shell })
  else if (key === 'V') void run({ op: 'splitPane', target: pane, dir: 'right', pane: claude })
  else if (key === '_') void run({ op: 'splitPane', target: pane, dir: 'down', pane: claude })
  else if (key === 'z') void run({ op: 'toggleZoom', pane })
  else if (key === '[') terminals.copyMode(pane)
  else if (key === 'x') void run({ op: 'closePane', pane })
  else if (key === 'X') void run({ op: 'closeTab', tab: tab.id })
  else if (key === 'T') update({ dialog: { type: 'rename', what: 'tab', id: tab.id, value: tabLabel(s, tab, ws.tabs.indexOf(tab)) } })
  else if (key === 'W') update({ dialog: { type: 'rename', what: 'workspace', id: ws.id, value: ws.name } })
  else if (key === 'D') {
    const running = ws.tabs.flatMap((t) => leaves(t.layout)).filter((id) => s.panes.get(id)?.status === 'running').length
    const warn = running > 0 ? `Close "${ws.name}"? This stops ${running} running pane${running > 1 ? 's' : ''}.` : `Close "${ws.name}"?`
    void sure(warn).then((yes) => (yes ? run({ op: 'closeWorkspace', workspace: ws.id }) : null))
  } else if (key === 'n' || key === 'p') {
    const i = ws.tabs.findIndex((t) => t.id === tab.id)
    const next = ws.tabs[(i + (key === 'n' ? 1 : ws.tabs.length - 1)) % ws.tabs.length]
    if (next) void run({ op: 'selectTab', tab: next.id })
  } else if (/^[1-9]$/.test(key)) {
    const target = ws.tabs[Number(key) - 1]
    if (target) void run({ op: 'selectTab', tab: target.id })
  } else if (key === 'w') {
    const all = s.state.workspaces
    const next = all[(all.findIndex((w) => w.id === ws.id) + 1) % all.length]
    if (next) void run({ op: 'selectWorkspace', workspace: next.id })
  } else if (SIDES[lower]) {
    const side = SIDES[lower]
    if (ev.shiftKey) void run({ op: 'resizeSplit', pane, side, delta: 0.05 })
    else void run({ op: 'focusSide', pane, side })
  }
  return true
}

export function installGlobalKeys(): void {
  window.addEventListener('keydown', (ev) => {
    const target = ev.target as HTMLElement | null
    if (target?.closest('.xterm')) return
    if (target && /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName)) return
    if (handleKey(ev)) ev.preventDefault()
  })
}

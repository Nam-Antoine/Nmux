import { useSyncExternalStore } from 'react'
import { call, notify, onConnected, onDisconnected, onFileDrop, onServerEvent, sure } from './api'
import { terminals } from './terminals'
import { dress } from './themes'
import { chime } from './sound'
import type { AgentChoice, AgentState, Forward, Machine, Pane, PaneId, PaneKind, State, Tab, Workspace } from './types'

export type Dialog =
  | { type: 'workspace'; machine?: number }
  | { type: 'machine' }
  | { type: 'tab'; workspace: number; kind: PaneKind }
  | { type: 'help' }
  | { type: 'goto' }
  | { type: 'rename'; what: 'tab' | 'workspace'; id: number; value: string }
  | { type: 'worktrees'; workspace: number }
  | { type: 'settings' }
  | null

export interface ToastAction {
  label: string
  run: () => void
}

export type Panel = 'files' | 'ports' | 'changes'

export function togglePanel(which: Panel): void {
  update({ panel: store.panel === which ? null : which })
}

export interface Store {
  state: State
  panes: Map<PaneId, Pane>
  connected: boolean
  problem: string | null
  sidebarOpen: boolean
  dialog: Dialog
  panel: Panel | null
  forwards: Forward[]
  prefix: boolean
  toast: string | null
  toastAction: ToastAction | null
  agents: AgentChoice[]
}

let store: Store = {
  state: { workspaces: [], panes: [], machines: [], settings: { textSize: 14, notify: true, skipPermissions: false, theme: 'dark', paneFont: '', appFont: '', awake: 'working', prefix: 'b', sound: true } },
  panes: new Map(),
  connected: false,
  problem: null,
  sidebarOpen: true,
  dialog: null,
  panel: null,
  forwards: [],
  prefix: false,
  toast: null,
  toastAction: null,
  agents: []
}

const listeners = new Set<() => void>()

export function getStore(): Store {
  return store
}

export function update(patch: Partial<Store>): void {
  store = { ...store, ...patch }
  for (const l of listeners) l()
}

export function useStore<T>(select: (s: Store) => T): T {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l)
      return () => listeners.delete(l)
    },
    () => select(store)
  )
}

function setState(state: State): void {
  state.machines ??= []
  const panes = new Map(state.panes.map((p) => [p.id, p]))
  terminals.retain(panes)
  dress(state.settings)
  terminals.look(state.settings)
  update({ state, panes })
}

let toastTimer: number | undefined
export function toast(message: string, action: ToastAction | null = null): void {
  window.clearTimeout(toastTimer)
  update({ toast: message, toastAction: action })
  toastTimer = window.setTimeout(() => update({ toast: null, toastAction: null }), action ? 12_000 : 5000)
}

const undos: Array<() => void> = []

export function undoable(message: string, back: () => void): void {
  const once = (): void => {
    const at = undos.indexOf(once)
    if (at < 0) return
    undos.splice(at, 1)
    back()
  }
  undos.push(once)
  if (undos.length > 50) undos.shift()
  toast(message, { label: 'Undo', run: once })
}

export function undoLast(): boolean {
  const last = undos[undos.length - 1]
  last?.()
  return last !== undefined
}

export async function run(op: Parameters<typeof call>[0]): Promise<Awaited<ReturnType<typeof call>> | null> {
  try {
    return await call(op)
  } catch (err) {
    toast(String(err))
    return null
  }
}

export async function trustMachine(machine: Machine): Promise<void> {
  const warn = `Let nc on "${machine.label}" reach every pane? Anyone who can use that account can then read and type into the panes on this computer.`
  if (machine.trusted || (await sure(warn))) await run({ op: 'trustMachine', machine: machine.id, trusted: !machine.trusted })
}

function checkMachines(): void {
  for (const machine of store.state.machines) {
    if (machine.status !== 'checking') void call({ op: 'checkMachine', machine: machine.id }).catch(() => {})
  }
}

const PINNED = ['codex', 'pi', 'agy']
const HIDDEN = ['copilot']

export function menuAgents(agents: AgentChoice[]): AgentChoice[] {
  const pinned = PINNED.flatMap((label) => agents.filter((a) => a.label === label))
  return [...pinned, ...agents.filter((a) => a.installed && !PINNED.includes(a.label))]
}

export function agentLabel(agent: AgentChoice): string {
  return agent.installed ? agent.name : `${agent.name} (installs first)`
}

export function loadAgents(): void {
  call({ op: 'listAgents' })
    .then((reply) => {
      if (reply.kind === 'agents') update({ agents: reply.agents.filter((a) => !HIDDEN.includes(a.label)) })
    })
    .catch(() => {})
}

async function refresh(): Promise<void> {
  try {
    const reply = await call({ op: 'getState' })
    if (reply.kind === 'state') setState(reply.state)
    update({ connected: true, problem: null })
    terminals.reattachAll()
    const forwards = await call({ op: 'listForwards' })
    if (forwards.kind === 'forwards') update({ forwards: forwards.forwards })
    void call({ op: 'setWindowVisible', visible: !document.hidden })
    checkMachines()
    loadAgents()
  } catch (err) {
    update({ connected: false, problem: String(err) })
  }
}

export async function start(): Promise<void> {
  await onServerEvent((event) => {
    if (event.event === 'state') setState(event.state)
    else if (event.event === 'output') terminals.output(event.pane, event.seq, event.data)
    else if (event.event === 'forwards') update({ forwards: event.forwards })
    else if (event.event === 'attention') {
      const pane = store.panes.get(event.pane)
      const away = document.hidden || !document.hasFocus()
      if (pane && store.state.settings.sound) chime(event.blocked ? 'blocked' : 'done')
      if (pane && store.state.settings.notify && away) {
        void notify(event.blocked ? 'Needs your answer' : 'Finished', pane.name)
      } else if (pane && !away && !event.seen) {
        toast(`${pane.name} ${event.blocked ? 'needs your answer' : 'finished'}`, { label: 'Go', run: () => void run({ op: 'focusPane', pane: pane.id }) })
      }
    }
  })
  await onConnected(() => void refresh())
  await onFileDrop((paths, x, y) => {
    const at = document.elementFromPoint(x, y) as HTMLElement | null
    if (at?.closest('[data-drop]')) return
    const under = at?.closest<HTMLElement>('[data-pane]')
    const pane = under ? Number(under.dataset.pane) : activeTab(store)?.focused
    if (pane === undefined || paths.length === 0) return
    terminals.paste(pane, paths.map((p) => (/\s/.test(p) ? `"${p}"` : p)).join(' ') + ' ')
    terminals.focus(pane)
  })
  await onDisconnected((why) => update({ connected: false, problem: why }))
  document.addEventListener('visibilitychange', () => {
    if (store.connected) void call({ op: 'setWindowVisible', visible: !document.hidden }).catch(() => {})
  })
  window.setInterval(() => {
    if (store.connected && !document.hidden) checkMachines()
  }, 60_000)
  await refresh()
}

export function activeWorkspace(s: Store): Workspace | undefined {
  return s.state.workspaces.find((w) => w.id === s.state.activeWorkspace) ?? s.state.workspaces[0]
}

export function activeTab(s: Store): Tab | undefined {
  const ws = activeWorkspace(s)
  return ws?.tabs.find((t) => t.id === ws.activeTab) ?? ws?.tabs[0]
}

export function leaves(node: Tab['layout']): PaneId[] {
  return node.type === 'leaf' ? [node.pane] : [...leaves(node.a), ...leaves(node.b)]
}

const RANK: Record<AgentState, number> = { blocked: 4, working: 3, done: 2, idle: 1, unknown: 0 }

export function rollup(s: Store, ids: PaneId[]): AgentState {
  let best: AgentState = 'unknown'
  for (const id of ids) {
    const agent = s.panes.get(id)?.agent ?? 'unknown'
    if (RANK[agent] > RANK[best]) best = agent
  }
  return best
}

export function workspacePanes(ws: Workspace): PaneId[] {
  return ws.tabs.flatMap((t) => leaves(t.layout))
}

export function paneAddress(s: Store, pane: PaneId): string | undefined {
  for (const ws of s.state.workspaces) {
    const panes = workspacePanes(ws)
    const index = panes.indexOf(pane)
    if (index >= 0) return `n${ws.number}${index === 0 ? '' : String.fromCharCode(97 + Math.min(index, 25))}`
  }
  return undefined
}

export function tabLabel(s: Store, tab: Tab, index: number): string {
  return tab.name ?? s.panes.get(tab.focused)?.name ?? String(index + 1)
}

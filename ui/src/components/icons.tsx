import type { AgentState, Pane, PaneKind } from '../types'

const base = { width: 16, height: 16, viewBox: '0 0 16 16', fill: 'none', stroke: 'currentColor', strokeWidth: 1.4, strokeLinecap: 'round', strokeLinejoin: 'round' } as const

export const Plus = () => (
  <svg {...base}><path d="M8 3.5v9M3.5 8h9" /></svg>
)
export const Check = () => (
  <svg {...base}><path d="M3.5 8.5l3 3 6-7" /></svg>
)
export const Close = () => (
  <svg {...base}><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg>
)
export const SidebarIcon = () => (
  <svg {...base}><rect x="2.5" y="3" width="11" height="10" rx="2" /><path d="M6.5 3v10" /></svg>
)
export const SplitRight = () => (
  <svg {...base}><rect x="2.5" y="3" width="11" height="10" rx="2" /><path d="M8 3v10" /></svg>
)
export const SplitDown = () => (
  <svg {...base}><rect x="2.5" y="3" width="11" height="10" rx="2" /><path d="M2.5 8h11" /></svg>
)
export const Zoom = () => (
  <svg {...base}><path d="M9.5 3h3.5v3.5M6.5 13H3V9.5M13 3L9 7M3 13l4-4" /></svg>
)
export const Chevron = ({ open }: { open: boolean }) => (
  <svg {...base} style={{ transform: open ? 'rotate(90deg)' : undefined, transition: 'transform var(--t-med) var(--ease-out)' }}><path d="M6 4l4 4-4 4" /></svg>
)
export const Sliders = () => (
  <svg {...base}><path d="M2.5 5h5.5M12 5h1.5M2.5 11h1.5M8 11h5.5" /><circle cx="10" cy="5" r="1.8" /><circle cx="6" cy="11" r="1.8" /></svg>
)
export const Up = () => (
  <svg {...base}><path d="M8 12.5v-9M4.5 7L8 3.5 11.5 7" /></svg>
)
export const Refresh = () => (
  <svg {...base}><path d="M13 8a5 5 0 11-1.6-3.7M13 3v2.6h-2.6" /></svg>
)
export const FilesIcon = () => (
  <svg {...base}><path d="M4 2.5h5l3 3V13a.5.5 0 01-.5.5h-7A.5.5 0 014 13zM9 2.5v3h3" /></svg>
)
export const PortsIcon = () => (
  <svg {...base}><circle cx="8" cy="8" r="5.5" /><path d="M2.5 8h11M8 2.5c1.8 1.6 1.8 9.4 0 11M8 2.5c-1.8 1.6-1.8 9.4 0 11" /></svg>
)
export const BranchIcon = () => (
  <svg {...base}><circle cx="4.5" cy="3.8" r="1.5" /><circle cx="4.5" cy="12.2" r="1.5" /><circle cx="11.5" cy="5.8" r="1.5" /><path d="M4.5 5.3v5.4M11.5 7.3c0 2.4-3.2 2.2-7 3.4" /></svg>
)
export const Pencil = () => (
  <svg {...base}><path d="M10.8 2.8l2.4 2.4L6 12.4l-3 .6.6-3z" /></svg>
)
export const FolderIcon = () => (
  <svg {...base}><path d="M2.5 5a1.5 1.5 0 011.5-1.5h2.2l1.3 1.5H12A1.5 1.5 0 0113.5 6.5v4.5A1.5 1.5 0 0112 12.5H4A1.5 1.5 0 012.5 11z" /></svg>
)
export const NewFile = () => (
  <svg {...base}><path d="M4 2.5h5l3 3V13a.5.5 0 01-.5.5h-7A.5.5 0 014 13zM8 7.3v4M6 9.3h4" /></svg>
)
export const NewFolder = () => (
  <svg {...base}><path d="M2.5 5a1.5 1.5 0 011.5-1.5h2.2l1.3 1.5H12A1.5 1.5 0 0113.5 6.5v4.5A1.5 1.5 0 0112 12.5H4A1.5 1.5 0 012.5 11zM8 7v3.4M6.3 8.7h3.4" /></svg>
)
export const Upload = () => (
  <svg {...base}><path d="M8 10.5v-7M5 6l3-3 3 3M3 13h10" /></svg>
)
export const Download = () => (
  <svg {...base}><path d="M8 3v7M5 7.5l3 3 3-3M3 13h10" /></svg>
)
export const Trash = () => (
  <svg {...base}><path d="M3.5 4.5h9M6.5 4.5V3h3v1.5M4.8 4.5l.5 8a.5.5 0 00.5.5h4.4a.5.5 0 00.5-.5l.5-8" /></svg>
)
export const Copy = () => (
  <svg {...base}><rect x="5.5" y="5.5" width="8" height="8" rx="1.5" /><path d="M10.5 5.5V4A1.5 1.5 0 009 2.5H4A1.5 1.5 0 002.5 4v5A1.5 1.5 0 004 10.5h1.5" /></svg>
)
export const Insert = () => (
  <svg {...base}><path d="M2.5 8h7M7 5.5L9.5 8 7 10.5M13 3.5v9" /></svg>
)
export const External = () => (
  <svg {...base}><path d="M9.5 3H13v3.5M13 3L8 8M11.5 9.5V12a1 1 0 01-1 1H4a1 1 0 01-1-1V5.5a1 1 0 011-1h2.5" /></svg>
)

export const Play = () => (
  <svg {...base} fill="currentColor" stroke="none"><path d="M5.2 3.4v9.2a.5.5 0 00.77.42l7-4.6a.5.5 0 000-.84l-7-4.6a.5.5 0 00-.77.42z" /></svg>
)
export const Search = () => (
  <svg {...base}><circle cx="7.2" cy="7.2" r="4.2" /><path d="M10.4 10.4l3 3" /></svg>
)
export const Clock = () => (
  <svg {...base}><circle cx="8" cy="8" r="5.6" /><path d="M8 4.8V8l2.2 1.4" /></svg>
)
export const Monitor = () => (
  <svg {...base}><rect x="2" y="3" width="12" height="8" rx="1.5" /><path d="M6 13.5h4M8 11v2.5" /></svg>
)
export const ServerIcon = () => (
  <svg {...base}><rect x="2.5" y="3" width="11" height="4.2" rx="1.2" /><rect x="2.5" y="8.8" width="11" height="4.2" rx="1.2" /></svg>
)
export const Keyboard = () => (
  <svg {...base}><rect x="1.8" y="4" width="12.4" height="8" rx="1.6" /><path d="M4.5 6.8h.01M7 6.8h.01M9.5 6.8h.01M11.6 6.8h.01M5 9.5h6" /></svg>
)
export const WinMin = () => (
  <svg {...base} strokeWidth={1.1}><path d="M3 8.5h10" /></svg>
)
export const WinMax = () => (
  <svg {...base} strokeWidth={1.1}><rect x="3" y="5" width="8" height="8" rx="1" /><path d="M5.5 5V3.6a.6.6 0 01.6-.6h6.3a.6.6 0 01.6.6v6.3a.6.6 0 01-.6.6H11" /></svg>
)
export const WinClose = () => (
  <svg {...base} strokeWidth={1.1}><path d="M3.5 3.5l9 9M12.5 3.5l-9 9" /></svg>
)

export type ShownKind = PaneKind | 'agent'

const OPENAI =
  'M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z'

const AGY_ARCH =
  'M89.6992 93.695C94.3659 97.195 101.366 94.8617 94.9492 88.445C75.6992 69.7783 79.7825 18.445 55.8659 18.445C31.9492 18.445 36.0325 69.7783 16.7825 88.445C9.78251 95.445 17.3658 97.195 22.0325 93.695C40.1159 81.445 38.9492 59.8617 55.8659 59.8617C72.7825 59.8617 71.6159 81.445 89.6992 93.695Z'

export function KindIcon({ kind, agent }: { kind: ShownKind; agent?: string }): React.JSX.Element {
  if (kind === 'agent' && agent === 'codex') {
    return (
      <svg width="16" height="16" viewBox="-1 -1 26 26" className="kind-icon codex" fill="currentColor" role="img" aria-label="Codex">
        <path d={OPENAI} />
      </svg>
    )
  }
  if (kind === 'agent' && agent === 'agy') {
    return (
      <svg width="16" height="16" viewBox="11 12 90 90" className="kind-icon agy" role="img" aria-label="Antigravity">
        <defs>
          <linearGradient id="agy-arch" x1="13" y1="60" x2="98" y2="60" gradientUnits="userSpaceOnUse">
            <stop offset="0" stopColor="#00B95C" />
            <stop offset="0.35" stopColor="#FBBC04" />
            <stop offset="0.65" stopColor="#FC413D" />
            <stop offset="1" stopColor="#3186FF" />
          </linearGradient>
        </defs>
        <path d={AGY_ARCH} fill="url(#agy-arch)" />
      </svg>
    )
  }
  if (kind === 'agent' && agent === 'pi') {
    return (
      <svg width="16" height="16" viewBox="-0.4 -0.4 4.8 4.8" className="kind-icon pi" shapeRendering="crispEdges" role="img" aria-label="Pi">
        <path d="M0 0h3v1H0zM2 1h1v1H2z" fill="rgb(228 138 122)" />
        <path d="M0 1h1v3H0zM1 2h1v1H1z" fill="rgb(79 142 179)" />
        <path d="M3 2h1v2H3z" fill="rgb(234 182 93)" />
      </svg>
    )
  }
  if (kind === 'agent') {
    return (
      <svg {...base} className="kind-icon agent"><rect x="3" y="5.2" width="10" height="7.6" rx="2" /><path d="M8 5.2V3M6.3 8.6v1.2M9.7 8.6v1.2" /><circle cx="8" cy="2.6" r=".5" /></svg>
    )
  }
  if (kind === 'shell') {
    return (
      <svg {...base} className="kind-icon shell"><rect x="2.2" y="2.7" width="11.6" height="10.6" rx="1.8" /><path d="M5 6.2l1.8 1.6L5 9.4M8.4 10h2.4" /></svg>
    )
  }
  if (kind === 'cloud') {
    return (
      <svg {...base} className="kind-icon cloud"><path d="M4.8 12a2.6 2.6 0 01-.3-5.2 3.6 3.6 0 017 .8A2.2 2.2 0 0111.4 12z" /></svg>
    )
  }
  return (
    <svg width="16" height="13" viewBox="0 0 20 16" className="kind-icon claude" fill="currentColor" shapeRendering="crispEdges">
      <path d="M3 3h14v8H3z" />
      <path d="M0 6h3v3H0zM17 6h3v3h-3z" />
      <path d="M4 11h2v3H4zM7 11h2v3H7zM11 11h2v3h-2zM14 11h2v3h-2z" />
      <path d="M6 5h1.5v2.5H6zM12.5 5H14v2.5h-1.5z" fill="var(--side)" />
    </svg>
  )
}

export const shownKind = (pane: Pane): ShownKind => (pane.runsClaude ? 'claude' : pane.kind === 'shell' && pane.agentKind ? 'agent' : pane.kind)

export const KIND_LABEL: Record<PaneKind, string> = { claude: 'Claude Code', shell: 'Shell', cloud: 'Cloud' }

const AGENT_NAMES: Record<string, string> = {
  amp: 'Amp',
  agy: 'Antigravity',
  cline: 'Cline',
  codex: 'Codex',
  cursor: 'Cursor Agent',
  devin: 'Devin',
  droid: 'Droid',
  gemini: 'Gemini CLI',
  copilot: 'GitHub Copilot',
  grok: 'Grok',
  hermes: 'Hermes',
  kilo: 'Kilo Code',
  kimi: 'Kimi Code',
  kiro: 'Kiro',
  letta: 'Letta Code',
  maki: 'Maki',
  muse: 'Muse',
  opencode: 'OpenCode',
  pi: 'Pi',
  qodercli: 'Qoder',
  qwen: 'Qwen Code',
  agent: 'Agent'
}

export function kindLabel(pane: Pane): string {
  const kind = shownKind(pane)
  return kind === 'agent' ? (AGENT_NAMES[pane.agentKind ?? ''] ?? pane.agentKind ?? 'Agent') : KIND_LABEL[kind]
}

const STATE_TITLE: Record<AgentState, string> = {
  blocked: 'Needs your answer',
  working: 'Working',
  done: 'Finished, not seen yet',
  idle: 'Idle',
  unknown: ''
}

export function StateDot({ state, exited }: { state: AgentState; exited?: boolean }): React.JSX.Element {
  const cls = exited ? 'exited' : state
  return <span className={`dot ${cls}`} title={exited ? 'Not running' : STATE_TITLE[state]} />
}

const AVATAR_COLORS = ['#5b8def', '#8b6cf0', '#3fb37f', '#e0823d', '#d9577a', '#2fa8b5', '#c9a227']

export function Avatar({ name }: { name: string }): React.JSX.Element {
  let hash = 0
  for (const ch of name) hash = (hash * 31 + ch.codePointAt(0)!) >>> 0
  const letter = (name.trim()[0] ?? '?').toUpperCase()
  return (
    <span className="avatar" style={{ background: AVATAR_COLORS[hash % AVATAR_COLORS.length] }}>
      {letter}
    </span>
  )
}

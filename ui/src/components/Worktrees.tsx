import { useCallback, useEffect, useState } from 'react'
import { call, sure } from '../api'
import { run, toast, update, useStore } from '../store'
import type { Workspace, Worktree } from '../types'
import { BranchIcon } from './icons'

const plain = (path: string): string => path.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase()

export function Worktrees({ workspace }: { workspace: number }): React.JSX.Element {
  const spaces = useStore((s) => s.state.workspaces)
  const ws = spaces.find((w) => w.id === workspace)
  const [list, setList] = useState<Worktree[] | null>(null)
  const [problem, setProblem] = useState('')
  const [branch, setBranch] = useState('')
  const [base, setBase] = useState('')
  const [busy, setBusy] = useState(false)

  const load = useCallback(() => {
    call({ op: 'gitWorktrees', workspace })
      .then((reply) => reply.kind === 'worktrees' && (setList(reply.worktrees), setProblem('')))
      .catch((err) => (setList([]), setProblem(String(err))))
  }, [workspace])
  useEffect(load, [load])

  const openAt = (path: string): Workspace | undefined => spaces.find((w) => w.machine === undefined && plain(w.cwd) === plain(path))

  const open = async (path: string): Promise<void> => {
    const there = openAt(path)
    const done = there ? await run({ op: 'selectWorkspace', workspace: there.id }) : await run({ op: 'createWorkspace', cwd: path, pane: { kind: 'claude' } })
    if (done) update({ dialog: null })
  }

  const create = async (e: React.FormEvent): Promise<void> => {
    e.preventDefault()
    if (!branch.trim() || busy) return
    setBusy(true)
    const reply = await run({ op: 'addWorktree', workspace, branch: branch.trim(), base: base.trim() || undefined })
    setBusy(false)
    if (reply?.kind === 'path') await open(reply.path)
  }

  const remove = async (tree: Worktree): Promise<void> => {
    const there = openAt(tree.path)
    const name = tree.branch ?? tree.path
    const ask = there ? `Remove the worktree for "${name}"? This closes the workspace "${there.name}" and deletes the folder. The branch is kept.` : `Remove the worktree for "${name}"? This deletes the folder. The branch is kept.`
    if (!(await sure(ask))) return
    if (there && !(await run({ op: 'closeWorkspace', workspace: there.id }))) return
    try {
      await call({ op: 'removeWorktree', workspace, path: tree.path, force: false })
    } catch (err) {
      if (!(await sure(`${String(err)}\n\nRemove it anyway? Changes that are not committed in that folder are lost.`))) return load()
      if (!(await run({ op: 'removeWorktree', workspace, path: tree.path, force: true }))) return load()
    }
    toast(`Removed the worktree for ${name}`)
    load()
  }

  return (
    <div className="dialog worktrees">
      <h2>Worktrees{ws ? ` of ${ws.name}` : ''}</h2>
      <p className="muted">
        A worktree is a second checkout of the same repository, on its own branch and in its own folder, so agents can work on
        separate branches at the same time. New ones go in <code>~/.nmux/worktrees</code>.
      </p>
      <form className="worktree-new" onSubmit={(e) => void create(e)}>
        <input autoFocus value={branch} onChange={(e) => setBranch(e.target.value)} placeholder="Branch, new or existing" spellCheck={false} />
        <input value={base} onChange={(e) => setBase(e.target.value)} placeholder="Start from (optional)" spellCheck={false} title="For a new branch: the branch or commit it starts from. Empty means where this workspace is now." />
        <button type="submit" className="btn primary" disabled={!branch.trim() || busy}>
          {busy ? 'Creating…' : 'Create and open'}
        </button>
      </form>
      {problem && <div className="empty-hint">{problem}</div>}
      {list === null && <div className="empty-hint">Reading…</div>}
      <div className="worktree-list">
        {(list ?? []).map((tree) => {
          const there = openAt(tree.path)
          return (
            <div className="host-row" key={tree.path} title={tree.path}>
              <BranchIcon />
              <span className="worktree-branch">{tree.branch ?? 'no branch'}</span>
              <span className="worktree-path muted">{tree.path}</span>
              {tree.main && <span className="worktree-tag">main checkout</span>}
              <button className="btn" onClick={() => void open(tree.path)}>
                {there ? 'Go to' : 'Open'}
              </button>
              {!tree.main && (
                <button className="btn danger" onClick={() => void remove(tree)}>
                  Remove
                </button>
              )}
            </div>
          )
        })}
      </div>
      <div className="row end">
        <button type="button" className="btn" onClick={() => update({ dialog: null })}>
          Close
        </button>
      </div>
    </div>
  )
}

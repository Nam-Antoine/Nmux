import type { Terminal } from '@xterm/xterm'

interface Point {
  x: number
  y: number
}

interface Search {
  text: string
  back: boolean
}

const isWord = (ch: string): boolean => /[\p{L}\p{N}_]/u.test(ch)
const isSpace = (ch: string): boolean => ch === ' ' || ch === '' || ch === ' '

export class CopyMode {
  active = false
  private at: Point = { x: 0, y: 0 }
  private anchor: (Point & { lines: boolean }) | null = null
  private prompt: Search | null = null
  private last: Search | null = null
  private found = 0
  private note = ''
  private readonly bar: HTMLDivElement

  constructor(
    private readonly term: Terminal,
    host: HTMLElement,
    private readonly copy: (text: string) => void
  ) {
    this.bar = document.createElement('div')
    this.bar.className = 'copy-bar'
    this.bar.hidden = true
    host.appendChild(this.bar)
  }

  enter(): void {
    if (this.active) return
    const buffer = this.term.buffer.active
    this.active = true
    this.anchor = null
    this.prompt = null
    this.found = 0
    this.note = ''
    this.at = { x: buffer.cursorX, y: buffer.baseY + buffer.cursorY }
    this.bar.hidden = false
    this.draw()
  }

  exit(): void {
    if (!this.active) return
    this.active = false
    this.bar.hidden = true
    this.term.clearSelection()
    this.term.scrollToBottom()
  }

  private text(y: number): string {
    return this.term.buffer.active.getLine(y)?.translateToString(true) ?? ''
  }

  private get last_line(): number {
    return this.term.buffer.active.length - 1
  }

  private move(x: number, y: number): void {
    this.at = { x: Math.max(0, Math.min(this.term.cols - 1, x)), y: Math.max(0, Math.min(this.last_line, y)) }
    this.found = 0
  }

  private ordered(): [Point, Point] {
    const a = this.anchor ?? this.at
    const [start, end] = a.y < this.at.y || (a.y === this.at.y && a.x <= this.at.x) ? [a, this.at] : [this.at, a]
    return this.anchor?.lines ? [{ x: 0, y: start.y }, { x: this.term.cols - 1, y: end.y }] : [start, end]
  }

  private draw(): void {
    const { cols, rows } = this.term
    const buffer = this.term.buffer.active
    if (this.at.y < buffer.viewportY) this.term.scrollToLine(this.at.y)
    else if (this.at.y >= buffer.viewportY + rows) this.term.scrollToLine(this.at.y - rows + 1)
    if (this.anchor) {
      const [start, end] = this.ordered()
      this.term.select(start.x, start.y, (end.y - start.y) * cols + end.x - start.x + 1)
    } else {
      this.term.select(this.at.x, this.at.y, Math.max(1, this.found))
    }
    const where = `${this.at.y + 1}/${buffer.length}`
    if (this.prompt) this.bar.textContent = `${this.prompt.back ? '?' : '/'}${this.prompt.text}▏`
    else this.bar.textContent = `COPY ${where}${this.anchor ? (this.anchor.lines ? ' · lines' : ' · selecting') : ''}${this.note ? ` · ${this.note}` : ''}`
  }

  private word(forward: boolean, end: boolean, big: boolean): void {
    const kind = (ch: string): number => (isSpace(ch) ? 0 : big || isWord(ch) ? 1 : 2)
    let { x, y } = this.at
    let line = this.text(y)
    const step = (): boolean => {
      if (forward) {
        if (x < line.length - 1) x += 1
        else if (y < this.last_line) (y += 1), (x = 0), (line = this.text(y))
        else return false
      } else {
        if (x > 0) x -= 1
        else if (y > 0) (y -= 1), (line = this.text(y)), (x = Math.max(0, line.length - 1))
        else return false
      }
      return true
    }
    const here = (): number => kind(line[x] ?? '')
    if (forward && !end) {
      const from = here()
      while (here() === from && from !== 0 && step() && x !== 0) {}
      while (here() === 0 && step()) {}
    } else {
      const ahead = (): number => {
        const keep = { x, y, line }
        const moved = step()
        const k = moved ? here() : -1
        const wrapped = moved && (forward ? x === 0 : keep.x === 0)
        ;({ x, y, line } = keep)
        return wrapped ? 0 : k
      }
      if (!step()) return
      while (here() === 0 && step()) {}
      const in_kind = here()
      while (in_kind !== 0 && ahead() === in_kind) step()
    }
    this.move(x, y)
  }

  private paragraph(forward: boolean): void {
    let y = this.at.y
    const blank = (line: number): boolean => this.text(line).trim() === ''
    const step = forward ? 1 : -1
    while (y + step >= 0 && y + step <= this.last_line && blank(y)) y += step
    while (y + step >= 0 && y + step <= this.last_line && !blank(y)) y += step
    this.move(0, y)
  }

  private search(search: Search, again: boolean): void {
    if (!search.text) return
    const exact = /\p{Lu}/u.test(search.text)
    const needle = exact ? search.text : search.text.toLowerCase()
    const total = this.last_line + 1
    for (let i = 0; i <= total; i++) {
      const y = (((this.at.y + (search.back ? -i : i)) % total) + total) % total
      const line = exact ? this.text(y) : this.text(y).toLowerCase()
      let x: number
      if (i === 0) x = search.back ? (this.at.x > 0 ? line.lastIndexOf(needle, this.at.x - 1) : -1) : line.indexOf(needle, this.at.x + (again ? 1 : 0))
      else x = search.back ? line.lastIndexOf(needle) : line.indexOf(needle)
      if (x >= 0) {
        this.move(x, y)
        this.found = needle.length
        this.note = ''
        return
      }
    }
    this.note = `no "${search.text}"`
  }

  private typed(ev: KeyboardEvent): void {
    const prompt = this.prompt
    if (!prompt) return
    if (ev.key === 'Escape') this.prompt = null
    else if (ev.key === 'Enter') {
      this.prompt = null
      this.last = prompt
      this.search(prompt, false)
    } else if (ev.key === 'Backspace') prompt.text = prompt.text.slice(0, -1)
    else if (ev.ctrlKey && ev.key.toLowerCase() === 'u') prompt.text = ''
    else if (ev.key.length === 1 && !ev.ctrlKey && !ev.altKey && !ev.metaKey) prompt.text += ev.key
  }

  key(ev: KeyboardEvent): void {
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(ev.key)) return
    if (this.prompt) {
      this.typed(ev)
      return this.draw()
    }
    const { x, y } = this.at
    const rows = this.term.rows
    const key = ev.ctrlKey ? `C-${ev.key.toLowerCase()}` : ev.key
    this.note = ''
    switch (key) {
      case 'q':
        return this.exit()
      case 'Escape':
        if (this.anchor || this.found) {
          this.anchor = null
          this.found = 0
          break
        }
        return this.exit()
      case 'y':
      case 'Enter': {
        if (!this.anchor && !this.found) this.anchor = { ...this.at, lines: true }
        this.draw()
        const text = this.term.getSelection()
        this.exit()
        if (text) this.copy(text)
        return
      }
      case 'v':
      case ' ':
        this.anchor = this.anchor && !this.anchor.lines ? null : { ...this.at, lines: false }
        break
      case 'V':
        this.anchor = this.anchor?.lines ? null : { ...this.at, lines: true }
        break
      case 'h':
      case 'ArrowLeft':
        this.move(x - 1, y)
        break
      case 'l':
      case 'ArrowRight':
        this.move(x + 1, y)
        break
      case 'j':
      case 'ArrowDown':
        this.move(x, y + 1)
        break
      case 'k':
      case 'ArrowUp':
        this.move(x, y - 1)
        break
      case '0':
      case 'Home':
        this.move(0, y)
        break
      case '^':
        this.move(Math.max(0, this.text(y).search(/\S/)), y)
        break
      case '$':
      case 'End':
        this.move(Math.max(0, this.text(y).length - 1), y)
        break
      case 'g':
        this.move(0, 0)
        break
      case 'G':
        this.move(0, this.last_line)
        break
      case 'w':
      case 'W':
        this.word(true, false, key === 'W')
        break
      case 'e':
      case 'E':
        this.word(true, true, key === 'E')
        break
      case 'b':
      case 'B':
        this.word(false, true, key === 'B')
        break
      case '{':
        this.paragraph(false)
        break
      case '}':
        this.paragraph(true)
        break
      case 'PageUp':
      case 'C-b':
        this.move(x, y - rows)
        break
      case 'PageDown':
      case 'C-f':
        this.move(x, y + rows)
        break
      case 'C-u':
        this.move(x, y - Math.ceil(rows / 2))
        break
      case 'C-d':
        this.move(x, y + Math.ceil(rows / 2))
        break
      case '/':
      case '?':
        this.prompt = { text: '', back: key === '?' }
        break
      case 'n':
      case 'N':
        if (this.last) this.search(key === 'n' ? this.last : { ...this.last, back: !this.last.back }, true)
        break
    }
    this.draw()
  }
}

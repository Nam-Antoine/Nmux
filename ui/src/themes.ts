import type { ITheme } from '@xterm/xterm'
import type { Settings } from './types'

const dark: ITheme = {
  background: '#17191d',
  foreground: '#d7dae0',
  cursor: '#d7dae0',
  cursorAccent: '#17191d',
  selectionBackground: '#2f3644',
  black: '#1b1f2a',
  red: '#f07178',
  green: '#98c379',
  yellow: '#e5c07b',
  blue: '#7aa2f7',
  magenta: '#c678dd',
  cyan: '#56b6c2',
  white: '#c8ccd4',
  brightBlack: '#5c6370',
  brightRed: '#ff8a8f',
  brightGreen: '#b5e890',
  brightYellow: '#f5d68a',
  brightBlue: '#9ab8ff',
  brightMagenta: '#d99cf0',
  brightCyan: '#7fd8e0',
  brightWhite: '#ffffff'
}

const light: ITheme = {
  background: '#ffffff',
  foreground: '#24292f',
  cursor: '#24292f',
  cursorAccent: '#ffffff',
  selectionBackground: '#a9c7f0',
  black: '#24292f',
  red: '#cf222e',
  green: '#1a7f37',
  yellow: '#9a6700',
  blue: '#0969da',
  magenta: '#8250df',
  cyan: '#1b7c83',
  white: '#6e7781',
  brightBlack: '#57606a',
  brightRed: '#a40e26',
  brightGreen: '#2da44e',
  brightYellow: '#bf8700',
  brightBlue: '#218bff',
  brightMagenta: '#a475f9',
  brightCyan: '#3192aa',
  brightWhite: '#8c959f'
}

const paper: ITheme = {
  background: '#f5efe3',
  foreground: '#2f2a24',
  cursor: '#b06a1f',
  cursorAccent: '#f5efe3',
  selectionBackground: '#e6c98c',
  black: '#2f2a24',
  red: '#b93a32',
  green: '#557a2c',
  yellow: '#9a6400',
  blue: '#2e64a8',
  magenta: '#8e4a9c',
  cyan: '#2a7a78',
  white: '#6e6455',
  brightBlack: '#5a5145',
  brightRed: '#d0503f',
  brightGreen: '#6b9436',
  brightYellow: '#b67a00',
  brightBlue: '#3f7cc4',
  brightMagenta: '#a861b5',
  brightCyan: '#35918e',
  brightWhite: '#8d8270'
}

const mist: ITheme = {
  background: '#e9edf2',
  foreground: '#1f2733',
  cursor: '#2d63c8',
  cursorAccent: '#e9edf2',
  selectionBackground: '#a8c2ec',
  black: '#1f2733',
  red: '#c2364a',
  green: '#2f7a40',
  yellow: '#8f6200',
  blue: '#2d63c8',
  magenta: '#7a4cc4',
  cyan: '#1d7688',
  white: '#5c6879',
  brightBlack: '#4a5566',
  brightRed: '#d84d5f',
  brightGreen: '#3d9450',
  brightYellow: '#a87600',
  brightBlue: '#3f7be0',
  brightMagenta: '#9263db',
  brightCyan: '#2890a4',
  brightWhite: '#7b8698'
}

const sage: ITheme = {
  background: '#e9eee6',
  foreground: '#232b23',
  cursor: '#3a7a3f',
  cursorAccent: '#e9eee6',
  selectionBackground: '#b3d4a5',
  black: '#232b23',
  red: '#b8393a',
  green: '#2f7034',
  yellow: '#8a6200',
  blue: '#2f66a6',
  magenta: '#8a4a8f',
  cyan: '#22777a',
  white: '#5d695c',
  brightBlack: '#4a5649',
  brightRed: '#cf4e4d',
  brightGreen: '#3f8c45',
  brightYellow: '#a37600',
  brightBlue: '#3f7cc0',
  brightMagenta: '#a262a7',
  brightCyan: '#2f8f92',
  brightWhite: '#7c877a'
}

export const THEMES: Array<{ id: string; label: string; terminal: ITheme }> = [
  { id: 'dark', label: 'Dark', terminal: dark },
  { id: 'black', label: 'Black', terminal: { ...dark, background: '#050506', cursorAccent: '#050506' } },
  { id: 'light', label: 'Light', terminal: light },
  { id: 'paper', label: 'Paper', terminal: paper },
  { id: 'mist', label: 'Mist', terminal: mist },
  { id: 'sage', label: 'Sage', terminal: sage }
]

export const PANE_FONTS = ['Cascadia Mono', 'Cascadia Code', 'Consolas', 'JetBrains Mono', 'Fira Code', 'Source Code Pro', 'Hack', 'IBM Plex Mono', 'Lucida Console', 'Courier New']
export const APP_FONTS = ['Segoe UI', 'Inter', 'Roboto', 'Arial', 'Verdana', 'Tahoma']

const PANE_STACK = '"Cascadia Mono", Consolas, "Courier New", monospace'

export function paneLook(settings: Settings): { theme: ITheme; fontFamily: string; fontSize: number } {
  const theme = THEMES.find((t) => t.id === settings.theme)?.terminal ?? dark
  return { theme, fontFamily: `${JSON.stringify(settings.paneFont || 'Geist Mono Variable')}, ${PANE_STACK}`, fontSize: settings.textSize }
}

export function dress(settings: Settings): void {
  const root = document.documentElement
  root.dataset.theme = settings.theme
  for (const [name, font] of [['--pane-font', settings.paneFont], ['--app-font', settings.appFont]] as const) {
    if (font) root.style.setProperty(name, JSON.stringify(font))
    else root.style.removeProperty(name)
  }
}

export function installed(fonts: string[]): string[] {
  const pen = document.createElement('canvas').getContext('2d')
  if (!pen) return fonts
  const width = (family: string): number => {
    pen.font = `72px ${family}`
    return pen.measureText('mmmwwwiiilll0O1').width
  }
  return fonts.filter((font) => ['monospace', 'serif'].some((plain) => width(`${JSON.stringify(font)}, ${plain}`) !== width(plain)))
}

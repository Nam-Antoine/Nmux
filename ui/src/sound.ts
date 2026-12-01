let context: AudioContext | null = null

export function chime(kind: 'done' | 'blocked'): void {
  try {
    context ??= new AudioContext()
    const audio = context
    void audio.resume()
    const notes = kind === 'done' ? [659, 880] : [880, 659, 880]
    notes.forEach((pitch, i) => {
      const start = audio.currentTime + i * 0.13
      const tone = audio.createOscillator()
      const volume = audio.createGain()
      tone.type = 'sine'
      tone.frequency.value = pitch
      volume.gain.setValueAtTime(0.0001, start)
      volume.gain.exponentialRampToValueAtTime(0.09, start + 0.015)
      volume.gain.exponentialRampToValueAtTime(0.0001, start + 0.12)
      tone.connect(volume).connect(audio.destination)
      tone.start(start)
      tone.stop(start + 0.13)
    })
  } catch {
  }
}

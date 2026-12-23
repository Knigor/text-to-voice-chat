import { Channel, invoke } from '@tauri-apps/api/core'

export type VoiceId = 'denis' | 'dmitri' | 'irina' | 'ruslan' | 'daniel'

export interface Voice {
    id: VoiceId
    installed: boolean
    selected: boolean
    downloadBytes: number
}

export interface OutputRoute {
    local: boolean
    playback: string | null
    microphone: string | null
}

export interface OutputSettings {
    devices: string[]
    defaultDevice: string | null
    microphones: { name: string, output: string }[]
    output: OutputRoute
}

const errors = [
    'NOT_INSTALLED', 'INVALID_MODEL', 'DOWNLOAD_FAILED', 'STORAGE', 'BUSY',
    'INVALID_TEXT', 'SYNTHESIS', 'OUTPUT_UNAVAILABLE', 'MICROPHONE_UNAVAILABLE', 'WORKER',
] as const

export type SpeechError = typeof errors[number]

export function errorCode(error: unknown): SpeechError {
    return errors.find(code => code === error) ?? 'WORKER'
}

export const speech = {
    list: () => invoke<Voice[]>('list_voices'),
    install: (id: VoiceId, update: (downloadedBytes: number) => void) => {
        const progress = new Channel<number>(update)
        return invoke<void>('install_voice', { id, progress })
    },
    select: (id: VoiceId) => invoke<void>('select_voice', { id }),
    preview: (id: VoiceId) => invoke<void>('preview_voice', { id }),
    stopPreview: () => invoke<void>('stop_preview'),
    output: () => invoke<OutputSettings>('get_output'),
    configure: (output: OutputRoute) => invoke<void>('set_output', { output }),
    say: (text: string, done: (code: SpeechError | null) => void) => {
        const finished = new Channel<SpeechError | null>(done)
        return invoke<void>('speak', { text, finished })
    },
    stop: () => invoke<void>('stop_speech'),
}

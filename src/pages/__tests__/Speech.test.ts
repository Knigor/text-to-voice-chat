import type { Channel } from '@tauri-apps/api/core'

import { clearMocks, mockIPC } from '@tauri-apps/api/mocks'
import userEvent from '@testing-library/user-event'
import { cleanup, render, screen, within } from '@testing-library/vue'
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest'

import HomeView from '@/pages/HomeView.vue'

import { createAppI18n } from '@/i18n'

function setup() {
    localStorage.setItem('locale', 'ru-RU')
    render(HomeView, { global: { plugins: [createAppI18n()] } })
    return userEvent.setup()
}

async function manager() {
    const user = setup()
    await user.click(screen.getByRole('button', { name: 'Настройки' }))
    await user.click(await screen.findByRole('menuitem', { name: 'Менеджер голосов' }))
    await screen.findByText('Денис')
    return user
}

function catalog(command: string) {
    if (command === 'list_voices') return [
        {
            id: 'denis',
            installed: true,
            selected: true,
            downloadBytes: 67190991
        },
        {
            id: 'irina',
            installed: false,
            selected: false,
            downloadBytes: 67153308
        },
    ]
    if (command === 'get_output') return audioDevices()
}

function audioDevices() {
    return {
        devices: ['Speakers', 'Headphones'],
        defaultDevice: 'Speakers',
        microphones: [
            { name: 'CABLE Output', output: 'CABLE Input' }
        ],
        output: {
            playback: null,
            microphone: null,
            local: true
        }
    }
}

describe('Озвучка в Tauri', () => {
    beforeEach(() => {
        vi.stubGlobal('isTauri', true)
    })

    afterEach(() => {
        cleanup()
        clearMocks()
        vi.unstubAllGlobals()
        localStorage.clear()
    })

    test('на первом запуске сохраняет черновик до скачивания и явного выбора Дениса', async () => {
        const voices = ['denis', 'dmitri', 'irina', 'ruslan'].map(id => ({
            id,
            installed: false,
            selected: false,
            downloadBytes: 67190991,
        }))
        const ipc = vi.fn((command: string) => {
            if (command === 'list_voices') return voices
            return catalog(command)
        })
        mockIPC(ipc)
        const user = setup()
        const input = screen.getByRole<HTMLTextAreaElement>('textbox')
        expect(await screen.findByRole('button', { name: 'Скачать голос' })).toBeTruthy()
        await user.type(input, 'Привет, Андрей!{Enter}')
        expect(input.value).toBe('Привет, Андрей!')
        expect(ipc.mock.calls.flat()).not.toContain('speak')
        expect(ipc.mock.calls.flat()).not.toContain('install_voice')
        const dialog = within(await screen.findByRole('dialog'))
        expect(dialog.getAllByRole('button', { name: 'Скачать' })).toHaveLength(4)
        expect(dialog.queryByText('Выбран')).toBeNull()
        const denis = within(dialog.getByText('Денис').closest('li')!)
        await user.click(denis.getByRole('button', { name: 'Скачать' }))
        expect(ipc).toHaveBeenCalledWith('install_voice', expect.objectContaining({ id: 'denis' }))
        expect(dialog.queryByText('Выбран')).toBeNull()
        await user.click(await denis.findByRole('button', { name: 'Выбрать' }))
        expect(ipc).toHaveBeenCalledWith('select_voice', { id: 'denis' })
        expect(await denis.findByText('Выбран')).toBeTruthy()
        await user.click(dialog.getByRole('button', { name: 'Закрыть' }))
        expect(input.value).toBe('Привет, Андрей!')
        await user.click(input)
        await user.keyboard('{Enter}')
        expect(ipc).toHaveBeenCalledWith('speak', expect.objectContaining({ text: 'Привет, Андрей!' }))
        expect(input.value).toBe('')
    })

    test('передаёт фразу по Enter, игнорирует запоздалый результат после Esc и поддерживает повтор', async () => {
        const callbacks: Channel<string | null>[] = []
        const ipc = vi.fn((command: string, args: unknown) => {
            if (command === 'speak') callbacks.push((args as { finished: Channel<string | null> }).finished)
            return catalog(command)
        })
        mockIPC(ipc)
        const user = setup()
        const input = screen.getByRole<HTMLTextAreaElement>('textbox')
        expect(input.value).toBe('')
        await user.type(input, 'Привет, Андрей!{Enter}Черновик{Escape}')
        expect(input.value).toBe('Черновик')
        expect(ipc).toHaveBeenCalledWith('speak', expect.objectContaining({ text: 'Привет, Андрей!' }))
        expect(ipc.mock.calls.map(([cmd]) => cmd)).toContain('stop_speech')
        await user.click(screen.getByRole('button', { name: 'Озвучить повторно' }))
        expect(callbacks).toHaveLength(2)
        callbacks[0].onmessage('WORKER')
        expect(screen.queryByRole('alert')).toBeNull()
        callbacks[1].onmessage('OUTPUT_UNAVAILABLE')
        expect((await screen.findByRole('alert')).textContent).toContain('Проверьте выбранное устройство')
        expect(screen.getAllByRole('listitem')).toHaveLength(1)
    })

    test('проигрывает пример до установки и не меняет голос до явного выбора', async () => {
        let finish: () => void = () => {}
        const ipc = vi.fn((command: string, args: unknown) => {
            if (command === 'install_voice') {
                const { progress } = args as { progress: Channel<number> }
                progress.onmessage(43)
                return new Promise<void>(resolve => finish = resolve)
            }
            return catalog(command)
        })
        mockIPC(ipc)
        const user = await manager()
        await user.click(screen.getByRole('button', { name: 'Прослушать голос «Ирина»' }))
        expect(ipc).toHaveBeenCalledWith('preview_voice', { id: 'irina' })
        await user.click(screen.getByRole('button', { name: 'Скачать' }))
        expect(await screen.findByText('43%')).toBeTruthy()
        finish()
        const select = await screen.findByRole('button', { name: 'Выбрать' })
        expect(screen.getByText('Выбран').closest('li')?.textContent).toContain('Денис')
        expect(ipc.mock.calls.map(([cmd]) => cmd)).not.toContain('select_voice')
        await user.click(select)
        expect(ipc).toHaveBeenCalledWith('select_voice', { id: 'irina' })
        expect(screen.getByText('Выбран').closest('li')?.textContent).toContain('Ирина')
    })

    test('передаёт речь в VB-CABLE и сохраняет выбранные наушники для прослушивания', async () => {
        const ipc = vi.fn(catalog)
        mockIPC(ipc)
        const user = await manager()
        const playback = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Устройство вывода' })
        const mic = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Передавать озвучку в VB-CABLE' })
        expect(playback.value).toBe('')
        expect(mic.value).toBe('')
        expect(screen.getByText('Системное · Speakers')).toBeTruthy()
        await user.selectOptions(playback, 'Headphones')
        await user.selectOptions(mic, 'CABLE Output')
        const output = {
            playback: 'Headphones',
            microphone: 'CABLE Output',
            local: true
        }
        expect(ipc).toHaveBeenLastCalledWith('set_output', { output })
        expect(screen.getByText(/«CABLE Output» как устройство ввода/)).toBeTruthy()
        await user.click(screen.getByRole('checkbox'))
        expect(ipc).toHaveBeenLastCalledWith('set_output', { output: { ...output, local: false } })
        await user.selectOptions(mic, '')
        expect(ipc).toHaveBeenLastCalledWith('set_output', { output: { ...output, microphone: null } })
        expect(playback.value).toBe('Headphones')
        expect(screen.queryByRole('checkbox')).toBeNull()
    })

    test('после подключения кабеля показывает записывающее устройство и сохраняет системное воспроизведение', async () => {
        let connected = false
        const ipc = vi.fn((command: string) => {
            if (command === 'get_output' && !connected) return { ...audioDevices(), microphones: [] }
            return catalog(command)
        })
        mockIPC(ipc)
        const user = await manager()
        const mic = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Передавать озвучку в VB-CABLE' })
        expect(mic.disabled).toBe(true)
        expect(screen.getByText(/VB-CABLE не найден/)).toBeTruthy()
        expect(screen.getByRole('link', { name: 'Поддержать разработчика' }).getAttribute('href')).toBe('https://vb-audio.com/Cable/')
        connected = true
        await user.click(screen.getByRole('button', { name: 'Обновить список устройств' }))
        await user.selectOptions(mic, 'CABLE Output')
        expect(screen.queryByText('CABLE Input')).toBeNull()
        expect(screen.queryByText(/VB-CABLE не найден/)).toBeNull()
        expect(screen.getByText(/Чат передаёт только озвучку/)).toBeTruthy()
        expect(ipc).toHaveBeenLastCalledWith('set_output', {
            output: { ...audioDevices().output, microphone: 'CABLE Output' }
        })
    })

    test('при ошибке подключения микрофона не показывает несохранённый выбор', async () => {
        mockIPC(command => command === 'set_output' ? Promise.reject('MICROPHONE_UNAVAILABLE') : catalog(command))
        const user = await manager()
        const mic = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Передавать озвучку в VB-CABLE' })
        await user.selectOptions(mic, 'CABLE Output')
        expect((await screen.findByRole('alert')).textContent).toContain('Устройство записи недоступно')
        expect(mic.value).toBe('')
        expect(screen.queryByRole('checkbox')).toBeNull()
    })

    test('позволяет отключить пропавший микрофон и вернуться к системному выходу', async () => {
        const ipc = vi.fn((command: string) => {
            if (command === 'get_output') return {
                ...audioDevices(),
                output: {
                    playback: 'Disconnected headphones',
                    microphone: 'Disconnected mic',
                    local: false
                }
            }
            return catalog(command)
        })
        mockIPC(ipc)
        const user = await manager()
        expect(screen.getByText('Disconnected mic · Недоступно')).toBeTruthy()
        expect(screen.getByText('Disconnected headphones · Недоступно')).toBeTruthy()
        await user.selectOptions(screen.getByRole('combobox', { name: 'Передавать озвучку в VB-CABLE' }), '')
        expect(ipc).toHaveBeenLastCalledWith('set_output', { output: audioDevices().output })
        expect(screen.queryByText(/Недоступно/)).toBeNull()
    })

    test('сохраняет старый выбор при ошибке и останавливает пример при закрытии окна', async () => {
        const ipc = vi.fn((command: string) => {
            if (command === 'preview_voice') return new Promise(() => {})
            if (command === 'install_voice') return Promise.reject('DOWNLOAD_FAILED')
            return catalog(command)
        })
        mockIPC(ipc)
        const user = await manager()
        await user.click(screen.getByRole('button', { name: 'Скачать' }))
        expect((await screen.findByRole('alert')).textContent).toContain('Не удалось скачать')
        expect(screen.getByText('Выбран').closest('li')?.textContent).toContain('Денис')
        const dialog = within(screen.getByRole('dialog'))
        await user.click(dialog.getByRole('button', { name: 'Прослушать голос «Ирина»' }))
        await user.keyboard('{Escape}')
        expect(ipc.mock.calls.map(([cmd]) => cmd)).toContain('stop_preview')
        expect(ipc.mock.calls.map(([cmd]) => cmd)).not.toContain('stop_speech')
    })
})

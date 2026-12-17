import { clearMocks, mockIPC, mockWindows } from '@tauri-apps/api/mocks'
import userEvent from '@testing-library/user-event'
import { cleanup, fireEvent, render, screen } from '@testing-library/vue'
import { afterEach, describe, expect, test, vi } from 'vitest'

import WindowTitleBar from '@/components/WindowTitleBar.vue'

import { createAppI18n } from '@/i18n'

function renderTitleBar(windows: boolean) {
    localStorage.setItem('locale', 'ru-RU')
    render(WindowTitleBar, { props: { windows }, global: { plugins: [createAppI18n()] } })
}

describe('WindowTitleBar', () => {
    afterEach(() => {
        cleanup()
        clearMocks()
        localStorage.clear()
    })

    test('на macOS оставляет системные кнопки и область перетаскивания', () => {
        renderTitleBar(false)
        const title = screen.getByText('text-to-voice-chat')
        expect(title.closest('[data-tauri-drag-region]')).toBeTruthy()
        expect(screen.queryAllByRole('button')).toHaveLength(0)
    })

    test('на Windows управляет текущим окном и обновляет название кнопки после разворачивания', async () => {
        const user = userEvent.setup()
        let maximized = false
        const ipc = vi.fn((command: string) => {
            if (command === 'plugin:window|is_maximized') return maximized
            if (command === 'plugin:window|toggle_maximize') maximized = !maximized
        })
        mockWindows('main')
        mockIPC(ipc)
        renderTitleBar(true)

        await user.click(screen.getByRole('button', { name: 'Свернуть окно' }))
        await user.click(screen.getByRole('button', { name: 'Развернуть окно' }))
        await fireEvent(window, new Event('resize'))
        expect(await screen.findByRole('button', { name: 'Восстановить размер окна' })).toBeTruthy()
        await user.click(screen.getByRole('button', { name: 'Закрыть окно' }))

        for (const action of ['minimize', 'toggle_maximize', 'close']) {
            expect(ipc).toHaveBeenCalledWith(`plugin:window|${action}`, { label: 'main' })
        }
    })
})

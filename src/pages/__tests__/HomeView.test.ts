import { cleanup, fireEvent, render, screen, within } from '@testing-library/vue'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, test, vi } from 'vitest'
import { nextTick } from 'vue'

import HomeView from '@/pages/HomeView.vue'

import { createAppI18n } from '@/i18n'

function renderHome() {
    localStorage.setItem('locale', 'ru-RU')
    render(HomeView, { global: { plugins: [createAppI18n()] } })

    return {
        user: userEvent.setup(),
        input: screen.getByRole<HTMLTextAreaElement>('textbox', { name: 'Сообщение' }),
        submit: screen.getByRole('button', { name: 'Отправить' }),
    }
}

describe('HomeView', () => {
    const initialLang = document.documentElement.lang
    const initialClass = document.documentElement.className

    afterEach(() => {
        cleanup()
        vi.useRealTimers()
        vi.unstubAllGlobals()
        localStorage.clear()
        document.documentElement.lang = initialLang
        document.documentElement.className = initialClass
    })

    test('по Enter добавляет фразу один раз и оставляет фокус в пустом поле', async () => {
        const { user, input } = renderHome()
        await nextTick()
        expect(document.activeElement).toBe(input)
        expect(input.value).toBe('Привет, Андрей')

        await user.keyboard('{Enter}')
        const history = within(screen.getByRole('log'))
        expect(history.getAllByText('Привет, Андрей')).toHaveLength(1)
        expect(history.getByRole('button', { name: 'Остановить озвучку' }).closest('li')?.textContent)
            .toContain('Привет, Андрей')
        expect(input.value).toBe('')
        expect(document.activeElement).toBe(input)
    })

    test('игнорирует пустой ввод, автоповтор клавиши и подтверждение композиции', async () => {
        const {
            user,
            input,
            submit
        } = renderHome()
        await fireEvent.keyDown(input, { key: 'Enter', isComposing: true })
        await fireEvent.keyDown(input, { key: 'Enter', repeat: true })
        expect(input.value).toBe('Привет, Андрей')
        await user.clear(input)
        await user.type(input, '   {Enter}')
        expect(submit.hasAttribute('disabled')).toBe(true)
        expect(screen.getAllByRole('listitem')).toHaveLength(4)
    })

    test('Shift + Enter переносит строку, кнопка отправляет всю фразу', async () => {
        const {
            user,
            input,
            submit
        } = renderHome()
        await user.clear(input)
        await user.type(input, 'Раз{Shift>}{Enter}{/Shift}Два')
        expect(input.value).toBe('Раз\nДва')
        await user.click(submit)
        expect(within(screen.getByRole('log')).getByText('Раз Два').textContent).toBe('Раз\nДва')
        expect(document.activeElement).toBe(input)
    })

    test('повторяет реплику без дубликата, показывает очередь и останавливается по Esc', async () => {
        vi.useFakeTimers()
        const { input } = renderHome()
        await fireEvent.click(screen.getAllByRole('button', { name: 'Озвучить повторно' })[0])
        expect(screen.getAllByRole('listitem')).toHaveLength(4)
        await fireEvent.keyDown(input, { key: 'Enter' })
        expect(screen.getByLabelText('В очереди').closest('li')?.textContent).toContain('Привет, Андрей')
        await vi.advanceTimersByTimeAsync(2500)
        expect(screen.getByRole('button', { name: 'Остановить озвучку' }).closest('li')?.textContent)
            .toContain('Привет, Андрей')

        await fireEvent.update(input, 'Черновик')
        await fireEvent.keyDown(input, { key: 'Escape' })
        expect(screen.queryByRole('button', { name: 'Остановить озвучку' })).toBeNull()
        expect(input.value).toBe('Черновик')
    })

    test('хранит отдельные черновики и называет новый чат по первой реплике', async () => {
        const { user, input } = renderHome()
        await user.click(screen.getByRole('button', { name: 'Новый чат' }))
        expect(input.value).toBe('')
        expect(screen.getByText('Напишите фразу и нажмите Enter')).toBeTruthy()
        await user.type(input, 'Новая встреча{Enter}Ещё фраза')
        expect(screen.getByRole('heading', { name: 'Новая встреча' })).toBeTruthy()

        await user.click(screen.getByRole('button', { name: /Вечер с друзьями/ }))
        expect(input.value).toBe('Привет, Андрей')
        await user.click(screen.getByRole('button', { name: /Новая встреча/ }))
        expect(input.value).toBe('Ещё фраза')
    })

    test('переключает язык и тему, сохраняя текст, позицию курсора и историю', async () => {
        const { user, input } = renderHome()
        await nextTick()
        input.setSelectionRange(3, 3)
        await user.click(screen.getByRole('button', { name: 'English' }))
        await user.click(screen.getByRole('button', { name: 'Switch to dark theme' }))
        expect(screen.getByRole('heading', { name: 'Chats' })).toBeTruthy()
        expect(screen.getByRole('button', { name: 'Send' })).toBeTruthy()
        expect(screen.getByText('Всем привет!')).toBeTruthy()
        expect(input.value).toBe('Привет, Андрей')
        expect(input.selectionStart).toBe(3)
        expect(document.activeElement).toBe(input)
    })

    test('позволяет свернуть и вернуть список чатов', async () => {
        const { user, input } = renderHome()
        const navigation = screen.getByRole('navigation')
        await user.click(screen.getByRole('button', { name: 'Свернуть список чатов' }))
        expect(screen.queryByRole('navigation')).toBeNull()
        expect(document.activeElement).toBe(input)
        await user.click(screen.getByRole('button', { name: 'Открыть список чатов' }))
        expect(screen.getByRole('navigation')).toBe(navigation)
    })

    test('переносит выделение и историю к последнему выбранному чату', async () => {
        const { user } = renderHome()
        const chats = within(screen.getByRole('navigation'))
        await user.click(chats.getByRole('button', { name: /Рабочий созвон/ }))
        await user.click(chats.getByRole('button', { name: /Кооператив/ }))
        expect(chats.getByRole('button', { current: 'page' }).textContent).toContain('Кооператив')
        expect(screen.getByRole('heading', { name: 'Кооператив' })).toBeTruthy()
        expect(screen.getByRole('log').textContent).toContain('Я в лобби.')
    })

    test('после повтора можно остановить озвучку и сразу продолжить печатать', async () => {
        const { user, input } = renderHome()
        await nextTick()
        await user.click(screen.getAllByRole('button', { name: 'Озвучить повторно' })[0])
        expect(document.activeElement).toBe(input)
        await user.keyboard('{Escape}')
        expect(screen.queryByRole('button', { name: 'Остановить озвучку' })).toBeNull()
        expect(document.activeElement).toBe(input)
    })

    test('в узком окне Esc закрывает список чатов и возвращает фокус в поле', async () => {
        vi.stubGlobal('matchMedia', (media: string) => Object.assign(new EventTarget(), {
            media,
            matches: media.includes('width'),
        }))
        const { user, input } = renderHome()
        await user.click(screen.getByRole('button', { name: 'Открыть список чатов' }))
        expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Свернуть список чатов' }))
        await user.keyboard('{Escape}')
        expect(screen.queryByRole('navigation')).toBeNull()
        expect(document.activeElement).toBe(input)
    })
})

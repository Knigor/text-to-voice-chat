import { cleanup, render, screen } from '@testing-library/vue'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest'

import PageHeader from '@/components/PageHeader.vue'

import { createAppI18n } from '@/i18n'

function renderHeader() {
    render(PageHeader, { props: { title: 'Вечер с друзьями' }, global: { plugins: [createAppI18n()] } })
    return userEvent.setup()
}

describe('PageHeader', () => {
    const initialLang = document.documentElement.lang
    const initialClass = document.documentElement.className

    beforeEach(() => {
        vi.stubGlobal('matchMedia', (media: string) => Object.assign(new EventTarget(), {
            media,
            matches: false,
        }))
        vi.spyOn(navigator, 'language', 'get').mockReturnValue('ru-RU')
    })

    afterEach(() => {
        cleanup()
        vi.unstubAllGlobals()
        localStorage.clear()
        document.documentElement.lang = initialLang
        document.documentElement.className = initialClass
    })

    test('меняет язык интерфейса и запоминает выбор при следующем запуске', async () => {
        const user = renderHeader()
        expect(screen.getByRole('button', { name: 'Русский' }).getAttribute('aria-pressed')).toBe('true')

        await user.click(screen.getByRole('button', { name: 'English' }))
        expect(document.documentElement.lang).toBe('en-GB')
        expect(screen.getByRole('button', { name: 'Русский' }).getAttribute('aria-pressed')).toBe('false')
        expect(screen.getByRole('button', { name: 'English' }).getAttribute('aria-pressed')).toBe('true')

        cleanup()
        renderHeader()
        expect(screen.getByRole('group', { name: 'Interface language' })).toBeTruthy()
    })

    test('переключает темы и восстанавливает выбранную после перезапуска', async () => {
        const user = renderHeader()

        await user.click(screen.getByRole('button', { name: 'Включить тёмную тему' }))
        expect(document.documentElement.classList.contains('dark')).toBe(true)

        cleanup()
        document.documentElement.className = ''
        const returningUser = renderHeader()
        expect(document.documentElement.classList.contains('dark')).toBe(true)
        await returningUser.click(screen.getByRole('button', { name: 'Включить светлую тему' }))
        expect(document.documentElement.classList.contains('dark')).toBe(false)
    })
})

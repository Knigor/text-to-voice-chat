import { createI18n } from 'vue-i18n'

import en from './en-GB.json'
import ru from './ru-RU.json'

export function createAppI18n() {
    const language = localStorage.getItem('locale') ?? navigator.language

    return createI18n({
        legacy: false,
        locale: language.split('-')[0] === 'ru' ? 'ru-RU' : 'en-GB',
        fallbackLocale: 'en-GB',
        messages: {
            'en-GB': en,
            'ru-RU': ru,
        },
    })
}

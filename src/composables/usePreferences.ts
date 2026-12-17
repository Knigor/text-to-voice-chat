import { createSharedComposable } from '@vueuse/core'
import { computed, watch } from 'vue'

import { useColorMode } from '@vueuse/core'
import { useI18n } from 'vue-i18n'

export const languages = [
    {
        value: 'ru-RU',
        label: 'RU',
        name: 'Русский'
    },
    {
        value: 'en-GB',
        label: 'EN',
        name: 'English'
    },
]

export const usePreferences = createSharedComposable(() => {
    const { locale, t } = useI18n({ useScope: 'global' })
    const mode = useColorMode()
    const themeLabel = computed(() => t(mode.value === 'dark' ? 'lightTheme' : 'darkTheme'))

    watch(locale, (value, previous) => {
        document.documentElement.lang = value
        if (previous) localStorage.setItem('locale', value)
    }, { immediate: true })

    function toggleTheme() {
        mode.value = mode.value === 'dark' ? 'light' : 'dark'
    }

    return {
        locale,
        mode,
        themeLabel,
        toggleTheme
    }
})

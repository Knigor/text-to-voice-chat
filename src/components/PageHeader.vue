<template>
    <header class="flex shrink-0 items-center gap-3 pt-2 pr-6 pb-4 pl-5 max-sm:flex-wrap max-sm:gap-2 max-sm:px-3">
        <slot />
        <h1
            :title="title"
            class="min-w-0 flex-1 truncate text-[1.375rem] leading-tight font-bold tracking-[-0.015em] max-sm:order-last max-sm:basis-full"
        >
            {{ title }}
        </h1>

        <div
            :aria-label="t('language')"
            role="group"
            class="ml-auto flex rounded-lg border border-input text-muted-foreground"
        >
            <Button
                v-for="language in languages"
                :key="language.value"
                :variant="locale === language.value ? 'default' : 'ghost'"
                :lang="language.value"
                :aria-label="language.name"
                :aria-pressed="locale === language.value"
                type="button"
                size="sm"
                class="h-7.5 min-h-[28px] w-14 rounded-[calc(var(--radius)-1px)] text-[0.9375rem] font-semibold"
                @mousedown.prevent
                @click="locale = language.value"
            >
                {{ language.label }}
            </Button>
        </div>

        <Button
            :aria-label="themeLabel"
            :title="themeLabel"
            type="button"
            variant="ghost"
            size="icon"
            class="ml-4 w-10 rounded-lg border border-input max-sm:ml-0"
            @mousedown.prevent
            @click="toggleTheme"
        >
            <Sun v-if="mode === 'dark'" class="size-6 stroke-[1.5]" aria-hidden="true" />
            <Moon v-else class="size-6 stroke-[1.5]" aria-hidden="true" />
        </Button>
    </header>
</template>

<script setup lang="ts">
import { Moon, Sun } from '@lucide/vue'
import { Button } from '@/components/ui/button'

import { useI18n } from 'vue-i18n'
import { languages, usePreferences } from '@/composables/usePreferences'

defineProps<{ title: string }>()

const { t } = useI18n()
const {
    locale,
    mode,
    themeLabel,
    toggleTheme
} = usePreferences()
</script>

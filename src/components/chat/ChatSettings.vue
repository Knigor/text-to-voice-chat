<template>
    <DropdownMenu>
        <DropdownMenuTrigger as-child>
            <Button
                :aria-label="t('settings')"
                :title="t('settings')"
                type="button"
                variant="ghost"
                size="icon"
                class="rounded-lg border border-input"
            >
                <Settings class="size-5 stroke-[1.75]" aria-hidden="true" />
            </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
            :aria-label="t('settings')"
            align="end"
            side="top"
            class="min-w-48"
            @close-auto-focus.prevent="!managerOpen && emit('close')"
        >
            <DropdownMenuItem @select="managerOpen = true">
                <Volume2 aria-hidden="true" />
                {{ t('voices.title') }}
            </DropdownMenuItem>
            <DropdownMenuSeparator class="my-1 h-px bg-border" />
            <DropdownMenuLabel class="px-3 py-1.5 text-xs font-medium text-muted-foreground">
                {{ t('language') }}
            </DropdownMenuLabel>
            <DropdownMenuItem
                v-for="language in languages"
                :key="language.value"
                :lang="language.value"
                @select="locale = language.value"
            >
                {{ language.name }}
                <Check v-if="locale === language.value" class="ml-auto text-primary" aria-hidden="true" />
            </DropdownMenuItem>

            <DropdownMenuSeparator class="my-1 h-px bg-border" />
            <DropdownMenuItem @select="toggleTheme">
                <Sun v-if="mode === 'dark'" aria-hidden="true" />
                <Moon v-else aria-hidden="true" />
                {{ themeLabel }}
            </DropdownMenuItem>
        </DropdownMenuContent>
    </DropdownMenu>
    <VoiceManager @close="emit('close')" />
</template>

<script setup lang="ts">
import { Check, Moon, Settings, Sun, Volume2 } from '@lucide/vue'
import VoiceManager from '@/components/chat/VoiceManager.vue'
import { Button } from '@/components/ui/button'
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'

import { useI18n } from 'vue-i18n'
import { languages, usePreferences } from '@/composables/usePreferences'
import { useVoiceManager } from '@/composables/useVoiceManager'

const emit = defineEmits<{ close: [] }>()
const { open: managerOpen } = useVoiceManager()
const { t } = useI18n()
const {
    locale,
    mode,
    themeLabel,
    toggleTheme
} = usePreferences()
</script>

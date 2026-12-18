<template>
    <section class="mt-4 space-y-3 border-t pt-3">
        <div class="flex items-center justify-between">
            <h3 class="font-semibold">
                {{ t('audio.title') }}
            </h3>
            <Button
                :aria-label="t('audio.refresh')"
                :title="t('audio.refresh')"
                :disabled="busy || !!pending"
                type="button"
                variant="ghost"
                size="icon-sm"
                @click="refresh"
            >
                <RefreshCw :class="{ 'motion-safe:animate-spin': loading }" aria-hidden="true" />
            </Button>
        </div>
        <div class="grid gap-1.5 text-sm">
            <label for="playback" class="flex items-center gap-2 font-medium">
                <Headphones class="size-4 text-primary" aria-hidden="true" />
                {{ t('audio.playback') }}
            </label>
            <select
                :value="output.playback ?? ''"
                :disabled="busy"
                id="playback"
                class="h-9 w-full min-w-0 rounded-lg border border-input bg-background px-2 focus-visible:ring-2 focus-visible:ring-primary"
                @change="setPlayback"
            >
                <option :disabled="!settings.defaultDevice" value="">
                    {{ t('audio.system') }} · {{ settings.defaultDevice ?? t('audio.missing') }}
                </option>
                <option v-if="output.playback && !canPlay" :value="output.playback" disabled>
                    {{ output.playback }} · {{ t('audio.missing') }}
                </option>
                <option v-for="name in settings.devices" :key="name" :value="name">
                    {{ name }}
                </option>
            </select>
        </div>
        <div class="grid gap-1.5 text-sm">
            <label for="microphone" class="flex items-center gap-2 font-medium">
                <Mic class="size-4 text-primary" aria-hidden="true" />
                {{ t('audio.microphone') }}
            </label>
            <select
                :value="output.microphone ?? ''"
                :disabled="busy || (!settings.microphones.length && !output.microphone)"
                id="microphone"
                class="h-9 w-full min-w-0 rounded-lg border border-input bg-background px-2 focus-visible:ring-2 focus-visible:ring-primary"
                @change="setMicrophone"
            >
                <option value="">
                    {{ t('audio.off') }}
                </option>
                <option v-if="output.microphone && !selected" :value="output.microphone" disabled>
                    {{ output.microphone }} · {{ t('audio.missing') }}
                </option>
                <option v-for="mic in settings.microphones" :key="mic.name" :value="mic.name">
                    {{ mic.name }}
                </option>
            </select>
        </div>
        <label v-if="selected" class="flex items-center gap-2 text-sm">
            <input
                :checked="output.local"
                :disabled="busy || (!canPlay && !output.local)"
                type="checkbox"
                class="size-4 accent-primary"
                @change="toggleLocal"
            >
            {{ t('audio.monitor') }}
        </label>
        <p v-if="selected" class="text-xs leading-relaxed text-muted-foreground">
            {{ t('audio.cable', { name: selected.name }) }}
        </p>
        <p v-else-if="output.microphone" class="text-xs text-destructive">
            {{ t('errors.MICROPHONE_UNAVAILABLE') }}
        </p>
        <p v-if="!settings.microphones.length" class="text-xs leading-relaxed text-muted-foreground">
            {{ t(windows ? 'audio.setup' : 'audio.virtual') }}
        </p>
        <p class="text-xs leading-relaxed text-muted-foreground">
            {{ t('audio.credit') }}
            <a
                href="https://vb-audio.com/Cable/"
                target="_blank"
                rel="noopener noreferrer"
                class="text-primary underline underline-offset-2"
            >{{ t('audio.support') }}</a>
        </p>
    </section>
</template>

<script setup lang="ts">
import type { OutputSettings } from '@/lib/speech'

import { computed } from 'vue'

import { Headphones, Mic, RefreshCw } from '@lucide/vue'
import { Button } from '@/components/ui/button'

import { useI18n } from 'vue-i18n'
import { useVoiceManager } from '@/composables/useVoiceManager'

const props = defineProps<{ settings: OutputSettings }>()
const { t } = useI18n()
const {
    loading,
    saving,
    pending,
    refresh,
    configure
} = useVoiceManager()

const windows = ['windows', 'win32'].includes(import.meta.env.DESKTOP_PLATFORM)
const busy = computed(() => saving.value || loading.value)
const output = computed(() => props.settings.output)
const selected = computed(() => props.settings.microphones.find(mic => mic.name === output.value.microphone))
const canPlay = computed(() => props.settings.devices.includes(output.value.playback ?? props.settings.defaultDevice ?? ''))

function setPlayback(event: Event) {
    const select = event.target as HTMLSelectElement
    const playback = select.value || null
    select.value = output.value.playback ?? ''
    configure({
        playback,
        microphone: selected.value?.name ?? null,
        local: !selected.value || output.value.local
    })
}

function setMicrophone(event: Event) {
    const select = event.target as HTMLSelectElement
    const microphone = select.value || null
    select.value = output.value.microphone ?? ''
    configure({
        microphone,
        playback: canPlay.value || microphone ? output.value.playback : null,
        local: !microphone || (canPlay.value && output.value.local)
    })
}

function toggleLocal(event: Event) {
    const input = event.target as HTMLInputElement
    const local = input.checked
    input.checked = output.value.local
    configure({ ...output.value, local })
}
</script>

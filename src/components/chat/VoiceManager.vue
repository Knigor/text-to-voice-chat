<template>
    <DialogRoot v-model:open="open">
        <DialogPortal>
            <DialogOverlay class="fixed inset-0 z-40 bg-black/45 motion-safe:animate-in motion-safe:fade-in" />
            <DialogContent
                class="fixed top-1/2 left-1/2 z-50 max-h-[92dvh] w-[min(34rem,94vw)] -translate-x-1/2 -translate-y-1/2 overflow-y-auto rounded-2xl border bg-background p-5 shadow-xl outline-none motion-safe:animate-in motion-safe:fade-in motion-safe:zoom-in-95 max-sm:p-4"
                @close-auto-focus.prevent="emit('close')"
            >
                <div class="flex items-center justify-between gap-2">
                    <DialogTitle class="text-xl font-semibold tracking-tight">
                        {{ t('voices.title') }}
                    </DialogTitle>
                    <DialogClose as-child>
                        <Button
                            :aria-label="t('voices.close')"
                            type="button"
                            size="icon-sm"
                            variant="ghost"
                        >
                            <X aria-hidden="true" />
                        </Button>
                    </DialogClose>
                </div>
                <DialogDescription class="mt-1 mb-4 text-sm text-muted-foreground">
                    {{ t(native ? 'voices.hint' : 'voices.desktop') }}
                </DialogDescription>

                <div v-if="loading && !voices.length" class="grid h-32 place-items-center">
                    <Spinner :aria-label="t('voices.loading')" class="size-6 text-primary" />
                </div>
                <ul class="space-y-1">
                    <li
                        v-for="voice in voices"
                        :key="voice.id"
                        :class="voice.selected ? 'bg-accent' : 'hover:bg-muted/70'"
                        class="flex min-h-14 items-center gap-3 rounded-xl px-3 py-2 transition-colors max-sm:gap-2 max-sm:px-2"
                    >
                        <Button
                            :aria-label="t(previewing === voice.id ? 'voices.stop' : 'voices.preview', { name: t('voices.' + voice.id) })"
                            :variant="previewing === voice.id ? 'default' : 'outline'"
                            type="button"
                            size="icon"
                            class="rounded-full"
                            @click="preview(voice.id)"
                        >
                            <Square v-if="previewing === voice.id" class="size-3 fill-current" aria-hidden="true" />
                            <Play v-else class="size-4 fill-current" aria-hidden="true" />
                        </Button>
                        <div class="min-w-0 flex-1">
                            <div class="font-medium">
                                {{ t('voices.' + voice.id) }}
                            </div>
                            <div class="text-xs text-muted-foreground">
                                {{ description(voice) }}
                            </div>
                        </div>
                        <div v-if="voice.selected" class="flex items-center gap-1.5 pr-2 text-sm font-medium text-primary">
                            <Check class="size-4" aria-hidden="true" />
                            {{ t('voices.selected') }}
                        </div>
                        <div v-else-if="pending === voice.id" role="status" class="flex items-center gap-2 text-sm text-primary tabular-nums">
                            <Spinner />
                            {{ pendingStatus(voice) }}
                        </div>
                        <Button
                            v-else
                            :disabled="!!pending || loading"
                            :variant="voice.installed ? 'default' : 'outline'"
                            type="button"
                            size="sm"
                            @click="change(voice)"
                        >
                            <Download v-if="!voice.installed" aria-hidden="true" />
                            {{ t(voice.installed ? 'voices.choose' : 'voices.download') }}
                        </Button>
                    </li>
                </ul>
                <p v-if="voices.some(voice => voice.id === 'daniel')" class="mt-2 px-3 text-xs leading-relaxed text-muted-foreground">
                    {{ t('voices.danielLicense') }}
                    <a
                        href="https://huggingface.co/Supertone/supertonic-3/blob/main/LICENSE"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="text-primary underline underline-offset-2"
                    >OpenRAIL-M</a>.
                </p>

                <AudioSettings v-if="settings" :settings="settings" />
                <div v-if="error" role="alert" class="mt-3 flex items-center justify-between gap-3 text-sm text-destructive">
                    {{ t('errors.' + error) }}
                    <Button
                        :disabled="loading || !!pending"
                        type="button"
                        size="sm"
                        variant="ghost"
                        @click="refresh"
                    >
                        {{ t('voices.refresh') }}
                    </Button>
                </div>
            </DialogContent>
        </DialogPortal>
    </DialogRoot>
</template>

<script setup lang="ts">
import type { Voice } from '@/lib/speech'

import { DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle } from 'reka-ui'
import { Check, Download, Play, Square, X } from '@lucide/vue'
import AudioSettings from '@/components/chat/AudioSettings.vue'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'

import { useI18n } from 'vue-i18n'
import { useVoiceManager } from '@/composables/useVoiceManager'

const emit = defineEmits<{ close: [] }>()
const { t, locale } = useI18n()
const {
    open,
    native,
    voices,
    settings,
    loading,
    pending,
    previewing,
    progress,
    error,
    preview,
    change,
    refresh
} = useVoiceManager()

function pendingStatus(voice: Voice) {
    if (voice.installed) return t('voices.loading')
    if (progress.value.bytes >= voice.downloadBytes) return t('voices.verifying')
    return Math.floor(progress.value.bytes * 100 / voice.downloadBytes) + '%'
}

function megabytes(bytes: number) {
    return (bytes / 1_000_000).toLocaleString(locale.value, { maximumFractionDigits: 1 })
}

function transferStatus(downloadBytes: number) {
    const { bytes, bytesPerSecond } = progress.value
    const amount = t('voices.transferred', { downloaded: megabytes(bytes), total: megabytes(downloadBytes) })
    if (!bytesPerSecond) return amount
    const speed = bytesPerSecond < 1_000_000
        ? t('voices.kilobytesPerSecond', { speed: Math.round(bytesPerSecond / 1000) })
        : t('voices.megabytesPerSecond', { speed: megabytes(bytesPerSecond) })
    return `${amount} · ${speed}`
}

function description(voice: Voice) {
    if (pending.value === voice.id && !voice.installed && progress.value.bytes < voice.downloadBytes) {
        return transferStatus(voice.downloadBytes)
    }
    const status = voice.installed
        ? t('voices.installed')
        : t('voices.size', { size: Math.round(voice.downloadBytes / 1_000_000) })
    return voice.id === 'daniel' ? `Supertonic 3 · ${status}` : status
}
</script>

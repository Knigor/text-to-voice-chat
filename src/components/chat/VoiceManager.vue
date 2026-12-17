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
                            {{ voice.installed || progress === 100 ? t('voices.loading') : progress + '%' }}
                        </div>
                        <Button
                            v-else
                            :disabled="!!pending || loading || voice.id === 'denis' && !voice.installed"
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

                <section v-if="settings" class="mt-4 space-y-2 border-t pt-4">
                    <label class="flex flex-col gap-2 text-sm font-medium">
                        {{ t('audio.title') }}
                        <select
                            :key="String(saving)"
                            :value="settings.output.device ?? ''"
                            :disabled="saving || loading"
                            class="h-10 w-full rounded-lg border border-input bg-background px-2 font-normal focus-visible:ring-2 focus-visible:ring-primary"
                            @change="setDevice"
                        >
                            <option value="">{{ t('audio.local') }}</option>
                            <option v-if="missing" :value="settings.output.device" disabled>
                                {{ settings.output.device }} · {{ t('audio.missing') }}
                            </option>
                            <option v-for="device in settings.devices" :key="device" :value="device">
                                {{ device }}
                            </option>
                        </select>
                    </label>
                    <label v-if="settings.output.device" class="flex items-center gap-2 text-sm">
                        <input
                            :key="String(saving)"
                            :checked="settings.output.local"
                            :disabled="saving || missing || loading"
                            type="checkbox"
                            class="size-4 accent-primary"
                            @change="toggleLocal"
                        >
                        {{ t('audio.monitor') }}
                    </label>
                    <p class="text-xs leading-relaxed text-muted-foreground">
                        {{ t('audio.hint') }}
                    </p>
                </section>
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

import { computed } from 'vue'

import { DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle } from 'reka-ui'
import { Check, Download, Play, Square, X } from '@lucide/vue'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'

import { useI18n } from 'vue-i18n'
import { useVoiceManager } from '@/composables/useVoiceManager'

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const { native, voices, settings, loading, saving, pending, previewing, progress, error, preview, change, configure, refresh } = useVoiceManager(open)
const missing = computed(() => !!settings.value?.output.device && !settings.value.devices.includes(settings.value.output.device))

function description(voice: Voice) {
    if (voice.id === 'denis') return t(voice.installed ? 'voices.bundled' : 'errors.INVALID_MODEL')
    if (voice.installed) return t('voices.installed')
    return t('voices.size', { size: Math.round(voice.downloadBytes / 1_000_000) })
}

function setDevice(event: Event) {
    const device = (event.target as HTMLSelectElement).value || null
    configure({ device, local: !device })
}

function toggleLocal(event: Event) {
    if (settings.value) configure({ ...settings.value.output, local: (event.target as HTMLInputElement).checked })
}
</script>

import type { OutputRoute, OutputSettings, SpeechError, Voice, VoiceId } from '@/lib/speech'

import { isTauri } from '@tauri-apps/api/core'
import { createSharedComposable } from '@vueuse/core'
import { computed, onScopeDispose, ref, watch } from 'vue'

import { errorCode, speech } from '@/lib/speech'

export const useVoiceManager = createSharedComposable(() => {
    const native = isTauri()
    const open = ref(false)
    const voices = ref<Voice[]>([])
    const needsVoice = computed(() => native && !voices.value.some(voice => voice.installed && voice.selected))
    const hasDownloads = computed(() => voices.value.some(voice => voice.installed))
    const settings = ref<OutputSettings>()
    const loading = ref(false)
    const saving = ref(false)
    const previewing = ref<VoiceId>()
    const pending = ref<VoiceId>()
    const progress = ref({ bytes: 0, bytesPerSecond: 0 })
    const error = ref<SpeechError>()
    let previewId = 0

    function report(reason: unknown) {
        error.value = errorCode(reason)
    }

    async function refresh() {
        if (!native || loading.value || pending.value || saving.value) return
        loading.value = true
        error.value = undefined
        await Promise.all([
            speech.list().then(list => voices.value = list).catch(report),
            speech.output().then(output => settings.value = output).catch(report),
        ])
        loading.value = false
    }

    function stopPreview() {
        if (!previewing.value) return
        previewId++
        previewing.value = undefined
        speech.stopPreview().catch(report)
    }

    async function preview(id: VoiceId) {
        if (previewing.value === id) return stopPreview()
        const current = ++previewId
        previewing.value = id
        error.value = undefined
        try {
            await speech.preview(id)
        } catch (reason) {
            if (current === previewId) report(reason)
        } finally {
            if (current === previewId) previewing.value = undefined
        }
    }

    async function change(voice: Voice) {
        if (pending.value || voice.selected || loading.value) return
        pending.value = voice.id
        progress.value = { bytes: 0, bytesPerSecond: 0 }
        error.value = undefined
        try {
            if (voice.installed) {
                await speech.select(voice.id)
                for (const item of voices.value) item.selected = item.id === voice.id
            } else {
                const start = performance.now()
                await speech.install(voice.id, bytes => {
                    if (pending.value !== voice.id) return
                    const seconds = (performance.now() - start) / 1000
                    progress.value = { bytes, bytesPerSecond: seconds >= 1 ? bytes / seconds : 0 }
                })
                voice.installed = true
            }
        } catch (reason) {
            report(reason)
        } finally {
            pending.value = undefined
        }
    }

    async function configure(output: OutputRoute) {
        if (!settings.value || saving.value) return
        saving.value = true
        error.value = undefined
        try {
            await speech.configure(output)
            settings.value.output = output
        } catch (reason) {
            report(reason)
        } finally {
            saving.value = false
        }
    }

    refresh()
    watch(open, value => value ? refresh() : stopPreview())
    onScopeDispose(stopPreview)

    return {
        native,
        open,
        needsVoice,
        hasDownloads,
        voices,
        settings,
        loading,
        saving,
        pending,
        previewing,
        progress,
        error,
        preview,
        change,
        configure,
        refresh
    }
})

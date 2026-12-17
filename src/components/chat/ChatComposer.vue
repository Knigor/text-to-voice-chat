<template>
    <form
        class="mx-4 mt-3 mb-6 flex shrink-0 items-center gap-3 rounded-xl border-2 border-input py-2 pr-3 pl-6 transition-colors focus-within:border-primary max-sm:mx-2 max-sm:mb-3 max-sm:pl-3"
        @submit.prevent="submit"
    >
        <textarea
            ref="textarea"
            v-model="draft"
            :aria-label="t('message')"
            :aria-description="t('shortcuts')"
            :placeholder="t('placeholder')"
            rows="1"
            autocomplete="off"
            class="max-h-[min(8.75rem,25dvh)] min-h-7 min-w-0 flex-1 resize-none bg-transparent text-[1.3125rem] leading-7 wrap-anywhere placeholder:text-muted-foreground focus:outline-none max-sm:text-lg"
            @keydown.enter="handleEnter"
        />
        <Button
            :disabled="!draft.trim()"
            :aria-label="t('send')"
            :title="t('send') + ' (Enter)'"
            type="submit"
            size="icon"
            class="size-11 rounded-lg"
        >
            <Send class="size-7 stroke-[1.75]" aria-hidden="true" />
        </Button>
    </form>
</template>

<script setup lang="ts">
import { nextTick, onMounted } from 'vue'

import { Send } from '@lucide/vue'
import { Button } from '@/components/ui/button'

import { useTextareaAutosize } from '@vueuse/core'
import { useI18n } from 'vue-i18n'

const draft = defineModel<string>({ required: true })
const emit = defineEmits<{ send: [] }>()
const { t } = useI18n()
const { textarea } = useTextareaAutosize({ input: draft })

function focus() {
    textarea.value?.focus()
}

function submit() {
    if (!draft.value.trim()) return
    emit('send')
    focus()
}

function handleEnter(event: KeyboardEvent) {
    if (event.isComposing || event.keyCode === 229 || event.shiftKey) return
    event.preventDefault()
    if (!event.repeat && !event.ctrlKey && !event.altKey && !event.metaKey) submit()
}

onMounted(() => nextTick(focus))
defineExpose({ focus })
</script>

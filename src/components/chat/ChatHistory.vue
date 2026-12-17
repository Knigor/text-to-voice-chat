<template>
    <div class="relative min-h-0 flex-1">
        <div
            ref="history"
            :aria-label="t('history')"
            role="log"
            class="h-full overflow-y-auto overscroll-contain px-4 max-sm:px-2"
            @scroll="trackPosition"
        >
            <p v-if="!messages.length" class="grid h-full place-items-center text-center text-muted-foreground">
                {{ t('emptyHistory') }}
            </p>
            <ol v-else>
                <li
                    v-for="(message, index) in messages"
                    :key="index"
                    class="relative py-1"
                >
                    <div
                        :class="playing === message ? 'bg-accent font-semibold' : 'font-medium'"
                        class="flex min-h-[2.875rem] items-center gap-2 rounded-xl py-1 pr-3 pl-4.5 max-sm:px-2"
                    >
                        <time
                            :class="{ 'text-muted-foreground': playing !== message }"
                            class="w-[4.625rem] shrink-0 font-mono text-[0.9375rem] font-normal max-sm:w-12 max-sm:text-sm"
                        >
                            {{ message.time }}
                        </time>
                        <p class="min-w-0 flex-1 text-[1.3125rem] leading-snug wrap-anywhere whitespace-pre-wrap max-sm:text-lg">
                            {{ message.text }}
                        </p>
                        <span
                            v-if="queue.includes(message) && playing !== message"
                            :aria-label="t('queued')"
                            :title="t('queued')"
                            role="status"
                            class="grid size-9 place-items-center text-muted-foreground"
                        >
                            <Clock3 class="size-5" aria-hidden="true" />
                        </span>
                        <Button
                            v-else
                            :aria-label="t(playing === message ? 'stop' : 'replay')"
                            :title="t(playing === message ? 'stop' : 'replay')"
                            :class="playing === message ? 'text-primary hover:text-primary' : 'text-muted-foreground'"
                            type="button"
                            variant="ghost"
                            size="icon"
                            @mousedown.prevent
                            @click="playing === message ? emit('stop') : emit('play', message)"
                        >
                            <Spinner v-if="playing === message" :aria-label="t('speaking')" class="size-7" />
                            <RefreshCw v-else class="size-6 stroke-[1.5]" aria-hidden="true" />
                        </Button>
                    </div>
                    <div
                        v-if="index < messages.length - 1 && message !== playing"
                        class="absolute inset-x-3 bottom-0 border-b"
                    />
                </li>
            </ol>
        </div>

        <Button
            v-if="awayFromBottom"
            :aria-label="t('latest')"
            :title="t('latest')"
            type="button"
            size="icon"
            class="absolute right-6 bottom-2 rounded-full shadow-md"
            @click="scrollToLatest"
        >
            <ArrowDown aria-hidden="true" />
        </Button>
    </div>
</template>

<script setup lang="ts">
import type { Message } from '@/composables/useMockChats'

import { onMounted, ref, watch } from 'vue'

import { ArrowDown, Clock3, RefreshCw } from '@lucide/vue'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'

import { useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'

const props = defineProps<{
    messages: Message[]
    playing?: Message
    queue: Message[]
}>()
const emit = defineEmits<{ play: [message: Message], stop: [] }>()
const { t } = useI18n()
const history = useTemplateRef('history')
const awayFromBottom = ref(false)

function trackPosition() {
    const element = history.value
    if (element) {
        awayFromBottom.value = element.scrollHeight - element.scrollTop - element.clientHeight > 24
    }
}

function scrollToLatest() {
    const element = history.value
    if (element) element.scrollTop = element.scrollHeight
    awayFromBottom.value = false
}

onMounted(scrollToLatest)
watch(() => props.messages.length, () => {
    if (!awayFromBottom.value) scrollToLatest()
}, { flush: 'post' })
</script>

<template>
    <aside
        :aria-label="t('chats')"
        class="flex h-full w-(--sidebar-width) shrink-0 flex-col border-r bg-sidebar [--sidebar-width:16.125rem] aria-hidden:-ml-(--sidebar-width) motion-safe:transition-[margin-left] motion-safe:duration-200 motion-safe:ease-out max-sm:absolute max-sm:inset-y-0 max-sm:left-0 max-sm:z-20 max-sm:[--sidebar-width:min(20rem,90vw)]"
    >
        <div class="flex h-15 shrink-0 items-center justify-between pr-4 pb-2 pl-6">
            <h2 class="text-[1.375rem] leading-tight font-bold">
                {{ t('chats') }}
            </h2>
            <Button
                ref="collapseButton"
                :aria-label="t('collapse')"
                :title="t('collapse')"
                type="button"
                variant="ghost"
                size="icon"
                class="size-8 rounded-md border border-input"
                @click="emit('collapse')"
            >
                <ChevronLeft class="size-5 stroke-[1.75]" aria-hidden="true" />
            </Button>
        </div>

        <Button
            type="button"
            size="lg"
            class="mx-3 mb-3 h-10 gap-3 rounded-lg text-[1.0625rem] font-medium tracking-tight"
            @click="emit('create')"
        >
            <Plus class="size-6" aria-hidden="true" />
            {{ t('newChat') }}
        </Button>

        <nav :aria-label="t('chats')" class="min-h-0 flex-1 overflow-y-auto px-1.5">
            <div class="relative flex flex-col [--row-height:2.625rem]">
                <div
                    :style="{ transform: `translateY(${currentIndex * 100}%)` }"
                    aria-hidden="true"
                    class="pointer-events-none absolute inset-x-0 top-0 h-(--row-height) overflow-hidden rounded-md bg-accent motion-safe:transition-transform motion-safe:duration-200 motion-safe:ease-out"
                >
                    <div class="h-full w-1 bg-primary" />
                </div>
                <Button
                    v-for="chat in chats"
                    :key="chat.id"
                    :aria-current="chat.id === currentId ? 'page' : undefined"
                    :title="chat.title || t('newChat')"
                    :class="{ 'font-semibold': chat.id === currentId }"
                    type="button"
                    variant="ghost"
                    class="relative h-(--row-height) w-full justify-between gap-2 overflow-hidden rounded-md pr-2.5 pl-5.5 text-base transition-colors hover:bg-primary/5 focus-visible:ring-inset motion-reduce:transition-none dark:hover:bg-primary/5"
                    @click="emit('select', chat)"
                >
                    <span class="truncate">{{ chat.title || t('newChat') }}</span>
                    <time class="shrink-0 text-sm font-normal text-muted-foreground tabular-nums">
                        {{ chat.messages.at(-1)?.time }}
                    </time>
                </Button>
            </div>
        </nav>

        <div class="flex items-center justify-between py-6 pr-4 pl-6">
            <span class="text-base text-muted-foreground">v{{ version }}</span>
            <ChatSettings @close="emit('settingsClose')" />
        </div>
    </aside>
</template>

<script setup lang="ts">
import type { Chat } from '@/composables/useMockChats'

import { computed } from 'vue'

import { ChevronLeft, Plus } from '@lucide/vue'
import ChatSettings from '@/components/chat/ChatSettings.vue'
import { Button } from '@/components/ui/button'

import { useFocus } from '@vueuse/core'
import { useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'

import { version } from '../../../package.json'

const props = defineProps<{ chats: Chat[], currentId: number }>()
const emit = defineEmits<{
    create: []
    select: [chat: Chat]
    collapse: []
    settingsClose: []
}>()
const { t } = useI18n()
const currentIndex = computed(() => props.chats.findIndex(chat => chat.id === props.currentId))
const { focused } = useFocus(useTemplateRef('collapseButton'))

defineExpose({ focused })
</script>

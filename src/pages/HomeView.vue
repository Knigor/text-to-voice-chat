<template>
    <div class="relative flex min-h-0 flex-1 overflow-hidden">
        <div
            v-if="compact"
            :class="{ 'pointer-events-none opacity-0': !sidebarOpen }"
            class="absolute inset-0 z-10 bg-black/35 motion-safe:transition-opacity motion-safe:duration-200"
            aria-hidden="true"
            @click="collapse"
        />
        <ChatSidebar
            ref="sidebar"
            :inert="!sidebarOpen"
            :aria-hidden="!sidebarOpen"
            :chats="chats"
            :current-id="current.id"
            @select="selectChat"
            @create="createChat"
            @collapse="collapse"
            @settings-close="focusComposer"
        />

        <main :inert="compact && sidebarOpen" class="flex min-w-0 flex-1 flex-col">
            <PageHeader :title="current.title || t('newChat')">
                <div
                    :inert="sidebarOpen"
                    :aria-hidden="sidebarOpen"
                    class="-mr-3 w-12 shrink-0 aria-hidden:w-0 aria-hidden:opacity-0 motion-safe:transition-[width,opacity] motion-safe:duration-200 motion-safe:ease-out max-sm:-mr-2"
                >
                    <Button
                        :aria-label="t('expand')"
                        :title="t('expand')"
                        type="button"
                        variant="ghost"
                        size="icon"
                        class="border border-input"
                        @click="expand"
                    >
                        <PanelLeftOpen class="size-5 stroke-[1.75]" aria-hidden="true" />
                    </Button>
                </div>
            </PageHeader>

            <section
                v-if="needsVoice && !current.messages.length"
                class="flex min-h-0 flex-1 flex-col items-center justify-center gap-3 overflow-y-auto px-6 text-center"
            >
                <Spinner v-if="loading" :aria-label="t('voices.loading')" class="size-6 text-primary" />
                <template v-else>
                    <div class="grid size-12 place-items-center rounded-2xl bg-accent text-primary">
                        <Volume2 class="size-6" aria-hidden="true" />
                    </div>
                    <h2 class="text-xl font-semibold">
                        {{ t('voices.setup') }}
                    </h2>
                    <p class="max-w-xs text-sm text-muted-foreground">
                        {{ t(hasDownloads ? 'voices.chooseHint' : 'voices.downloadHint') }}
                    </p>
                    <Button type="button" class="mt-1" @click="managerOpen = true">
                        <Spinner v-if="pending" />
                        <Download v-else-if="!hasDownloads" aria-hidden="true" />
                        {{ t(hasDownloads || pending ? 'voices.title' : 'voices.getVoice') }}
                    </Button>
                </template>
            </section>
            <ChatHistory
                v-else
                :key="current.id"
                :messages="current.messages"
                :playing="playing"
                :queue="queue"
                class="motion-safe:animate-in motion-safe:fade-in motion-safe:slide-in-from-bottom-1 motion-safe:duration-150"
                @play="play"
                @stop="stopPlayback"
            />
            <p v-if="error" role="alert" class="mx-5 mt-2 text-sm text-destructive">
                {{ t('errors.' + error) }}
            </p>
            <ChatComposer
                ref="composer"
                v-model="current.draft"
                @send="submit"
            />
        </main>
    </div>
</template>

<script setup lang="ts">
import type { Chat } from '@/composables/useChats'

import { nextTick, ref, watch } from 'vue'
import { onKeyStroke } from '@vueuse/core'

import { Download, PanelLeftOpen, Volume2 } from '@lucide/vue'
import PageHeader from '@/components/PageHeader.vue'
import ChatComposer from '@/components/chat/ChatComposer.vue'
import ChatHistory from '@/components/chat/ChatHistory.vue'
import ChatSidebar from '@/components/chat/ChatSidebar.vue'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'

import { useMediaQuery } from '@vueuse/core'
import { useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useChats } from '@/composables/useChats'
import { useVoiceManager } from '@/composables/useVoiceManager'

const { t } = useI18n()
const {
    chats,
    current,
    newChat,
    send,
    queue,
    playing,
    play,
    stopPlayback,
    error
} = useChats()
const {
    open: managerOpen,
    needsVoice,
    hasDownloads,
    loading,
    pending
} = useVoiceManager()
const composer = useTemplateRef('composer')
const sidebar = useTemplateRef('sidebar')
const compact = useMediaQuery('(width < 40rem)')
const sidebarOpen = ref(!compact.value)

watch(compact, value => {
    sidebarOpen.value = !value
})

function submit() {
    if (needsVoice.value) {
        managerOpen.value = true
        return
    }
    send()
}

function focusComposer() {
    if (compact.value) sidebarOpen.value = false
    nextTick(() => composer.value?.focus())
}

function selectChat(chat: Chat) {
    current.value = chat
    focusComposer()
}

function createChat() {
    newChat()
    focusComposer()
}

function collapse() {
    sidebarOpen.value = false
    focusComposer()
}

async function expand() {
    sidebarOpen.value = true
    await nextTick()
    if (sidebar.value) sidebar.value.focused = true
}

onKeyStroke('Escape', event => {
    if (event.defaultPrevented || event.isComposing) return
    if (event.target instanceof Element && event.target.closest('[role="dialog"], [role="menu"]')) return
    if (compact.value && sidebarOpen.value) collapse()
    else stopPlayback()
})
</script>

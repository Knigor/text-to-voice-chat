<template>
    <div
        :class="windows ? 'h-[32px] pl-3' : 'h-[28px] justify-center px-[80px]'"
        data-tauri-drag-region
        class="flex shrink-0 items-center bg-linear-to-r from-primary/40 via-primary/15 to-primary/30 text-[13px] font-semibold select-none"
    >
        <span class="pointer-events-none truncate">{{ name }}</span>
        <template v-if="appWindow">
            <Button
                :aria-label="t('minimize')"
                :title="t('minimize')"
                type="button"
                variant="ghost"
                size="icon"
                class="ml-auto h-full w-[46px] rounded-none hover:bg-foreground/10 dark:hover:bg-foreground/10"
                @click="appWindow.minimize()"
            >
                <Minus class="size-[14px]" aria-hidden="true" />
            </Button>
            <Button
                :aria-label="maximizeLabel"
                :title="maximizeLabel"
                type="button"
                variant="ghost"
                size="icon"
                class="h-full w-[46px] rounded-none hover:bg-foreground/10 dark:hover:bg-foreground/10"
                @click="appWindow.toggleMaximize()"
            >
                <Copy v-if="maximized" class="size-[13px]" aria-hidden="true" />
                <Square v-else class="size-[13px]" aria-hidden="true" />
            </Button>
            <Button
                :aria-label="t('closeWindow')"
                :title="t('closeWindow')"
                type="button"
                variant="ghost"
                size="icon"
                class="h-full w-[46px] rounded-none hover:bg-red-600 hover:text-white dark:hover:bg-red-600"
                @click="appWindow.close()"
            >
                <X class="size-[16px]" aria-hidden="true" />
            </Button>
        </template>
    </div>
</template>

<script setup lang="ts">
import { getCurrentWindow } from '@tauri-apps/api/window'
import { computed, ref } from 'vue'

import { Copy, Minus, Square, X } from '@lucide/vue'
import { Button } from '@/components/ui/button'

import { useEventListener } from '@vueuse/core'
import { useI18n } from 'vue-i18n'

import { name } from '../../package.json'

const props = defineProps<{ windows: boolean }>()
const { t } = useI18n()
const appWindow = props.windows ? getCurrentWindow() : null
const maximized = ref(false)
const maximizeLabel = computed(() => t(maximized.value ? 'restore' : 'maximize'))

if (appWindow) {
    const syncMaximized = async () => {
        maximized.value = await appWindow.isMaximized()
    }

    syncMaximized()
    useEventListener('resize', syncMaximized)
}
</script>

<template>
    <div class="flex h-dvh flex-col overflow-hidden">
        <WindowTitleBar v-if="showTitleBar" :windows="windows" />

        <RouterView />
    </div>
</template>

<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'

import { RouterView } from 'vue-router'
import WindowTitleBar from '@/components/WindowTitleBar.vue'

const platform = import.meta.env.DESKTOP_PLATFORM
const windows = platform === 'windows' || platform === 'win32'
const showTitleBar = isTauri() && (windows || platform === 'macos' || platform === 'darwin')
</script>

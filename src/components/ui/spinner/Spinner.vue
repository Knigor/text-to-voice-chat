<template>
    <LoaderCircle
        :class="cn('size-4 motion-safe:animate-spin', props.class)"
        data-slot="spinner"
        role="status"
    />
</template>

<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import { LoaderCircle } from '@lucide/vue'

import { cn } from '@/lib/utils'

defineOptions({ name: 'UiSpinner' })
const props = defineProps<{ class?: HTMLAttributes['class'] }>()
</script>

<script setup lang="ts">
import type { MediaKind } from '@/types';

defineProps<{
    kind: MediaKind;
    url: string;
    label: string;
}>();
</script>

<template>
    <img
        v-if="kind === 'photo'"
        :src="url"
        :alt="label"
        loading="lazy"
        class="max-h-96 w-auto max-w-full rounded-lg border border-line object-contain"
    />
    <audio v-else-if="kind === 'audio'" :src="url" :aria-label="label" controls preload="none" class="w-full"></audio>
    <video
        v-else
        :src="url"
        :aria-label="label"
        controls
        playsinline
        preload="metadata"
        class="max-h-96 w-full rounded-lg border border-line bg-ink"
    ></video>
</template>

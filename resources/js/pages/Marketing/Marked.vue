<script setup lang="ts">
import { computed } from 'vue';

/* A line of a legal text, with each «[للمالك: …]» / "[owner: …]" still in it highlighted. A marker runs from its
   bracket to the closing one, whatever its case and the spaces after the bracket, as `legal:check` reads it. */
const props = defineProps<{ line: string }>();

const MARKER = /(\[\s*(?:للمالك|owner)[^\]]*\]?)/i;
// Odd parts are markers.
const parts = computed(() => props.line.split(MARKER));
</script>

<template>
    <template v-for="(part, n) in parts" :key="n">
        <mark v-if="n % 2" class="rounded bg-ui-warning-wash px-1 text-ui-text ring-1 ring-ui-warning">{{ part }}</mark>
        <template v-else>{{ part }}</template>
    </template>
</template>

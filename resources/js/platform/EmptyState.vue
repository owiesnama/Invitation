<script setup lang="ts">
/* What a page says when it has nothing to show yet, and the one thing to do about it. */
defineProps<{ title: string }>();
</script>

<template>
    <section class="grid justify-items-center gap-3 rounded-xl border border-ui-divider bg-ui-raised p-8 text-center">
        <h2 class="text-xl font-bold text-ui-text">{{ title }}</h2>
        <div class="max-w-prose text-ui-muted"><slot /></div>
        <div v-if="$slots.action" class="mt-2"><slot name="action" /></div>
    </section>
</template>

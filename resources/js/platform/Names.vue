<script setup lang="ts">
import type { InvitationSummary } from '@/types';

/* Whom an invitation is for: a couple's two names, or the one. */
defineProps<{ names: InvitationSummary['names'] }>();
</script>

<template>
    <span>{{ names[0] }}</span> <template v-if="names[1]"><span class="text-ui-accent">و</span> {{ names[1] }}</template>
</template>

<script setup lang="ts">
import type { InvitationState } from '@/types';

defineProps<{ state: InvitationState }>();

const labels: Record<InvitationState, string> = {
    draft: 'مسودة',
    published: 'منشورة',
    unpublished: 'غير منشورة',
    archived: 'مؤرشفة',
    expired: 'منتهية',
};

const colours: Record<InvitationState, string> = {
    draft: 'bg-gold-wash text-gold',
    published: 'bg-sage-wash text-sage',
    unpublished: 'bg-paper text-muted border border-line',
    archived: 'bg-paper text-muted border border-line',
    expired: 'bg-rose-wash text-rose',
};
</script>

<template>
    <span :class="['inline-block rounded-full px-2.5 py-0.5 text-xs font-medium', colours[state]]" data-testid="state">
        {{ labels[state] }}
    </span>
</template>

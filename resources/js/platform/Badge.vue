<script setup lang="ts">
import type { InvitationState } from '@/types';

/* An invitation's state, in words and colour. */
defineProps<{ state: InvitationState }>();

const labels: Record<InvitationState, string> = {
    draft: 'مسودة',
    published: 'منشورة',
    unpublished: 'غير منشورة',
    archived: 'مؤرشفة',
    expired: 'منتهية',
};

const colours: Record<InvitationState, string> = {
    draft: 'border-ui-control bg-ui-raised text-ui-text',
    published: 'border-transparent bg-ui-success-wash text-ui-success',
    unpublished: 'border-transparent bg-ui-warning-wash text-ui-warning',
    archived: 'border-ui-control bg-ui-raised text-ui-text',
    expired: 'border-transparent bg-ui-danger-wash text-ui-danger',
};
</script>

<template>
    <span :class="['inline-block rounded-full border px-2.5 py-0.5 text-sm font-medium', colours[state]]" data-testid="state">
        {{ labels[state] }}
    </span>
</template>

<script setup lang="ts">
import { computed } from 'vue';

import type { RsvpStatistics } from '@/types';

/* What the couple read as their answers near the package's limit, and once they reach it. */
const props = defineProps<{
    statistics: RsvpStatistics;
    /** Where the package panel is, to upgrade from. */
    packageHref: string;
    /** Only the limit reached, as the invitation's page shows it. */
    onlyFull?: boolean;
}>();

const state = computed(() => {
    const { answers, limit } = props.statistics;
    if (limit === null) return null;
    if (answers >= limit) return 'full';
    if (!props.onlyFull && answers * 10 >= limit * 9) return 'near';

    return null;
});
</script>

<template>
    <p v-if="state === 'full'" class="rounded-xl border border-rose/40 bg-rose-wash p-3 text-sm text-ink" role="status" data-testid="rsvps-full">
        اكتمل عدد الردود في باقتك (<span class="tabular-nums">{{ statistics.limit }}</span>). لن تُقبل ردود جديدة، ويستطيع من ردّ تعديل ردّه.
        <a :href="packageHref" class="font-medium text-gold underline underline-offset-2">رقِّ باقتك</a> لقبول المزيد.
    </p>
    <p v-else-if="state === 'near'" class="rounded-xl border border-line bg-gold-wash p-3 text-sm text-ink" role="status" data-testid="rsvps-near-limit">
        اقتربت الردود من حدّ باقتك: <span class="tabular-nums">{{ statistics.answers }}</span> من
        <span class="tabular-nums">{{ statistics.limit }}</span>.
    </p>
</template>

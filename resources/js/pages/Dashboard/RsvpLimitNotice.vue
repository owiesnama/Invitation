<script setup lang="ts">
import { computed } from 'vue';

import Notice from '@/platform/Notice.vue';
import type { RsvpStatistics } from '@/types';

/* What the couple read as their answers near the package's limit, and once they reach it. */
const props = defineProps<{
    statistics: RsvpStatistics;
    /** Where the package panel is, to upgrade from. */
    packageHref: string;
    /** Whether the invitation can ask for a package there now. */
    canUpgrade: boolean;
    /** Only the limit reached, as the invitation's page shows it. */
    onlyFull?: boolean;
}>();

const state = computed(() => {
    if (props.statistics.full) return 'full';
    if (!props.onlyFull && props.statistics.near_limit) return 'near';

    return null;
});
</script>

<template>
    <Notice v-if="state === 'full'" tone="error" role="status" data-testid="rsvps-full">
        اكتمل عدد الردود في باقتك (<span class="tabular-nums">{{ statistics.limit }}</span>). لن تُقبل ردود جديدة، ويستطيع من ردّ تعديل ردّه.
        <template v-if="canUpgrade">
            <a
                :href="packageHref"
                class="inline-flex min-h-11 items-center rounded-sm font-medium text-ui-danger underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                >رقِّ باقتك</a
            >
            لقبول المزيد.
        </template>
    </Notice>
    <Notice v-else-if="state === 'near'" tone="warning" data-testid="rsvps-near-limit">
        اقتربت الردود من حدّ باقتك: <span class="tabular-nums">{{ statistics.answers }}</span> من
        <span class="tabular-nums">{{ statistics.limit }}</span>.
    </Notice>
</template>

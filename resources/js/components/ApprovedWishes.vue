<script setup lang="ts">
import { computed } from 'vue';

import WishMedia from '@/components/WishMedia.vue';
import type { Translation } from '@/invitation/translations';
import type { ApprovedWish } from '@/types';

/* The wishes the couple approved, shared by every theme and coloured by the theme around it. */
const props = defineProps<{
    approvedWishes: ApprovedWish[];
    t: Translation;
    locale: string;
    timeZone: string;
}>();

const sentOn = computed(
    () => new Intl.DateTimeFormat(props.locale, { day: 'numeric', month: 'short', timeZone: props.timeZone }),
);
</script>

<template>
    <div class="grid gap-3.5" aria-live="polite" data-testid="approved-wishes">
        <div
            v-if="!approvedWishes.length"
            class="rounded-(--radius-field) border border-dashed border-line p-4.5 text-center text-muted"
        >
            {{ t.empty }}
        </div>
        <article
            v-for="(wish, index) in approvedWishes"
            :key="index"
            class="grid min-w-0 gap-1.5 border-s-2 border-gold-light px-3.5 pt-1.5 pb-2"
        >
            <p v-if="wish.message" class="wrap-anywhere whitespace-pre-wrap">{{ wish.message }}</p>
            <WishMedia v-if="wish.media" :kind="wish.media.kind" :url="wish.media.url" :label="t.mediaFrom(wish.name)" />
            <footer class="flex flex-wrap justify-between gap-2.5 text-[13px] text-muted">
                <span>— <b class="font-medium text-gold">{{ wish.name }}</b></span>
                <span>{{ sentOn.format(new Date(wish.created_at)) }}</span>
            </footer>
        </article>
    </div>
</template>

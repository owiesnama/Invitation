<script setup lang="ts">
import { computed } from 'vue';

import type { StorageUsage } from '@/types';

/* The space the invitation's photo and guests' attachments take, against the package's storage. */
const props = defineProps<{
    storage: StorageUsage;
    /** Whether a pricier package is on sale, to point to from the package panel. */
    canUpgrade: boolean;
}>();

const MEGABYTE = 1024 * 1024;
// Latin digits, as the rest of the dashboard writes its numbers and dates.
const number = new Intl.NumberFormat('ar-SA-u-nu-latn', { maximumFractionDigits: 1 });

/** Megabytes, with a decimal below ten, or gigabytes from a thousand megabytes. */
function size(bytes: number): string {
    const megabytes = bytes / MEGABYTE;
    if (megabytes >= 1000) return `${number.format(megabytes / 1024)} غ.ب`;

    return `${number.format(megabytes < 10 ? megabytes : Math.round(megabytes))} م.ب`;
}

const kinds = computed(() =>
    [
        { key: 'photos', label: 'الصور', bytes: props.storage.by_kind.photos, colour: 'bg-gold' },
        { key: 'audio', label: 'الرسائل الصوتية', bytes: props.storage.by_kind.audio, colour: 'bg-sage' },
        { key: 'video', label: 'الفيديو', bytes: props.storage.by_kind.video, colour: 'bg-rose' },
    ].map((kind) => ({
        ...kind,
        // A share of the limit, or of the usage itself without one; never past the end of the bar.
        width: `${Math.min(100, (kind.bytes / (props.storage.limit || props.storage.used || 1)) * 100)}%`,
    })),
);

const summary = computed(() =>
    props.storage.limit === null ? `${size(props.storage.used)} مستخدمة` : `${size(props.storage.used)} من ${size(props.storage.limit)}`,
);
</script>

<template>
    <section class="grid gap-3 rounded-xl border border-line bg-card p-5" aria-labelledby="storage-heading" data-testid="storage-panel">
        <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
            <h2 id="storage-heading" class="font-display-ar text-2xl leading-snug text-gold">مساحة الملفات</h2>
            <p class="text-sm font-bold text-ink tabular-nums" data-testid="storage-summary">{{ summary }}</p>
        </div>
        <div
            v-if="storage.limit !== null"
            class="flex h-3 overflow-hidden rounded-full bg-paper ring-1 ring-line"
            role="meter"
            :aria-valuenow="storage.used"
            aria-valuemin="0"
            :aria-valuemax="storage.limit"
            :aria-valuetext="summary"
            aria-label="المساحة المستخدمة"
        >
            <span v-for="kind in kinds" :key="kind.key" :class="kind.colour" :style="{ width: kind.width }" />
        </div>
        <ul class="flex flex-wrap gap-x-4 gap-y-1 text-sm text-muted">
            <li v-for="kind in kinds" :key="kind.key" class="inline-flex items-center gap-1.5">
                <span class="size-2.5 shrink-0 rounded-full" :class="kind.colour" aria-hidden="true" />
                {{ kind.label }} <b class="font-medium text-ink tabular-nums">{{ size(kind.bytes) }}</b>
            </li>
        </ul>
        <p class="text-xs text-muted">تحسب صورة الدعوة ومرفقات الضيوف من صور ورسائل صوتية وفيديو.</p>
        <p v-if="storage.full" class="rounded-xl border border-rose/40 bg-rose-wash p-3 text-sm text-ink" role="status" data-testid="storage-full">
            امتلأت مساحة باقتك.
            <template v-if="canUpgrade"><a href="#package" class="font-medium text-gold underline underline-offset-2">رقِّ باقتك</a> لمساحة أكبر.</template>
        </p>
        <p v-else-if="storage.near_limit" class="rounded-xl border border-line bg-gold-wash p-3 text-sm text-ink" role="status" data-testid="storage-near-limit">
            اقتربت الملفات من حدّ مساحة باقتك.
        </p>
    </section>
</template>

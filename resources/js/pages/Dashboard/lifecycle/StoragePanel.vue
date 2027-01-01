<script setup lang="ts">
import { computed } from 'vue';

import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
import type { StorageUsage } from '@/types';

/* The space the invitation's photo and guests' attachments take, against the package's storage. */
const props = defineProps<{
    storage: StorageUsage;
    /** Whether a pricier package is on sale, to ask for from the package panel. */
    canUpgrade: boolean;
    /** The wedding's time zone, so the removal day is the one the couple's email names. */
    timeZone: string;
}>();

const MEGABYTE = 1024 * 1024;
// Latin digits, as the rest of the dashboard writes its numbers and dates.
const number = new Intl.NumberFormat('ar-SA-u-nu-latn', { maximumFractionDigits: 1 });

/** Megabytes, with a decimal below ten; kilobytes below a tenth of one, so a few files never read as nothing; or
 * gigabytes from a thousand megabytes. */
function size(bytes: number): string {
    const megabytes = bytes / MEGABYTE;
    if (bytes > 0 && megabytes < 0.1) return `${number.format(Math.ceil(bytes / 1024))} ك.ب`;
    if (megabytes >= 1000) return `${number.format(megabytes / 1024)} غ.ب`;

    return `${number.format(megabytes < 10 ? megabytes : Math.round(megabytes))} م.ب`;
}

// The whole bar is the limit, or the usage once it is past the limit, so the segments always fit.
const scale = computed(() => Math.max(props.storage.limit ?? 0, props.storage.used, 1));

// The couple's photo is always counted; a kind the package excludes shows only if it holds files from before.
const kinds = computed(() =>
    [
        { key: 'photos', label: 'الصور', bytes: props.storage.by_kind.photos, colour: 'bg-ui-primary', shown: true },
        {
            key: 'audio',
            label: 'الرسائل الصوتية',
            bytes: props.storage.by_kind.audio,
            colour: 'bg-ui-accent',
            shown: props.storage.allowed_media.includes('audio'),
        },
        {
            key: 'video',
            label: 'الفيديو',
            bytes: props.storage.by_kind.video,
            colour: 'bg-ui-warning',
            shown: props.storage.allowed_media.includes('video'),
        },
    ]
        .filter((kind) => kind.shown || kind.bytes > 0)
        .map((kind) => ({ ...kind, width: `${(kind.bytes / scale.value) * 100}%` })),
);

const day = computed(() => new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'long', timeZone: props.timeZone }));
const removedFrom = computed(() => (props.storage.removal?.removed_from ? day.value.format(new Date(props.storage.removal.removed_from)) : null));
const removedAt = computed(() => (props.storage.removal?.removed_at ? day.value.format(new Date(props.storage.removal.removed_at)) : null));

const summary = computed(() =>
    props.storage.limit === null ? `${size(props.storage.used)} مستخدمة` : `${size(props.storage.used)} من ${size(props.storage.limit)}`,
);
</script>

<template>
    <Card aria-labelledby="storage-heading" data-testid="storage-panel">
        <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
            <h2 id="storage-heading" class="text-xl leading-snug font-bold">مساحة الملفات</h2>
            <p class="text-sm font-bold text-ui-text tabular-nums" data-testid="storage-summary">{{ summary }}</p>
        </div>
        <div
            v-if="storage.limit !== null"
            class="flex h-3 overflow-hidden rounded-full bg-ui-surface ring-1 ring-ui-control"
            role="meter"
            :aria-valuenow="Math.min(storage.used, storage.limit)"
            aria-valuemin="0"
            :aria-valuemax="storage.limit"
            :aria-valuetext="summary"
            aria-label="المساحة المستخدمة"
        >
            <span v-for="kind in kinds" :key="kind.key" :class="kind.colour" :style="{ width: kind.width }" />
        </div>
        <ul class="flex flex-wrap gap-x-4 gap-y-1 text-sm text-ui-muted">
            <li v-for="kind in kinds" :key="kind.key" class="inline-flex items-center gap-1.5">
                <span class="size-2.5 shrink-0 rounded-full" :class="kind.colour" aria-hidden="true" />
                {{ kind.label }} <b class="font-medium text-ui-text tabular-nums">{{ size(kind.bytes) }}</b>
            </li>
        </ul>
        <p class="text-xs text-ui-muted">تُحسب صورة الدعوة ومرفقات الضيوف.</p>
        <Notice v-if="removedAt" data-testid="storage-removed">
            حُذفت مرفقات الضيوف في {{ removedAt }}، بعد انتهاء مدة الدعوة. بقيت أسماؤهم ورسائلهم وصورة الدعوة.
        </Notice>
        <Notice v-else-if="removedFrom" tone="warning" data-testid="storage-removal">
            انتهت مدة الدعوة، وستُحذف مرفقات الضيوف ابتداءً من {{ removedFrom }}. نزّل ما تريد الاحتفاظ به من رسائل الضيوف قبل ذلك؛ وتبقى أسماؤهم ورسائلهم وصورة الدعوة.
        </Notice>
        <Notice v-if="storage.full" tone="error" role="status" class="grid gap-1" data-testid="storage-full">
            <p>امتلأت مساحة باقتك، فلا يستطيع الضيوف إرفاق ملفات جديدة، ويبقى كل ما أُرسل.</p>
            <a
                v-if="canUpgrade"
                href="#packages"
                class="inline-flex min-h-11 items-center justify-self-start rounded-lg font-medium text-ui-danger underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                data-testid="storage-upgrade"
            >
                رقِّ باقتك لمساحة أكبر
            </a>
        </Notice>
        <Notice v-else-if="storage.near_limit" tone="warning" data-testid="storage-near-limit">
            اقتربت الملفات من حدّ مساحة باقتك.
        </Notice>
    </Card>
</template>

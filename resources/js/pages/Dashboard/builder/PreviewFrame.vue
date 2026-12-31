<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';

import { PREVIEW_DRAFT, PREVIEW_READY } from '@/invitation/preview';
import type { Wedding } from '@/types';

const props = defineProps<{
    /** The invitation in the theme being looked at. */
    url: string;
    /** The details to show, sent to the frame as they change. */
    wedding: Wedding;
    themeName: string;
    /** Whether guests see another theme. */
    otherThanGuests: boolean;
}>();

const device = defineModel<'phone' | 'desktop'>('device', { required: true });

/* A desktop is drawn at a desktop's width and scaled down to the space there is, so its layout is the real one. */
const DESKTOP = { width: 1280, height: 800 };

const frame = ref<HTMLIFrameElement | null>(null);
const stage = ref<HTMLElement | null>(null);
const scale = ref(1);

function send() {
    frame.value?.contentWindow?.postMessage({ type: PREVIEW_DRAFT, wedding: JSON.parse(JSON.stringify(props.wedding)) }, window.location.origin);
}

function answer(message: MessageEvent) {
    if (message.origin !== window.location.origin || message.source !== frame.value?.contentWindow) return;
    if (message.data?.type === PREVIEW_READY) send();
}

watch(() => props.wedding, send, { deep: true });

const resized = new ResizeObserver(([entry]) => {
    if (entry) scale.value = Math.min(1, entry.contentRect.width / DESKTOP.width);
});

/* The stage exists only while the desktop is shown. */
watch(stage, (shown, hidden) => {
    if (hidden) resized.unobserve(hidden);
    if (shown) resized.observe(shown);
});

onMounted(() => window.addEventListener('message', answer));

onBeforeUnmount(() => {
    window.removeEventListener('message', answer);
    resized.disconnect();
});

const toggle =
    'inline-flex min-h-11 cursor-pointer items-center rounded-full px-4 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <div class="grid gap-2">
        <div class="flex flex-wrap items-center justify-between gap-2 text-sm">
            <p class="text-ui-muted">
                معاينة: <strong class="text-ui-text">{{ themeName }}</strong>
                <span v-if="otherThanGuests" class="text-xs"> (ليس المظهر الحالي)</span>
            </p>
            <div class="flex gap-1 rounded-full border border-ui-control bg-ui-raised p-0.5" role="group" aria-label="حجم المعاينة">
                <button type="button" :class="[toggle, device === 'phone' ? 'bg-ui-primary text-ui-on-primary' : 'text-ui-text hover:bg-ui-primary-wash']" :aria-pressed="device === 'phone'" @click="device = 'phone'">
                    جوال
                </button>
                <button
                    type="button"
                    :class="[toggle, device === 'desktop' ? 'bg-ui-primary text-ui-on-primary' : 'text-ui-text hover:bg-ui-primary-wash']"
                    :aria-pressed="device === 'desktop'"
                    @click="device = 'desktop'"
                >
                    حاسوب
                </button>
            </div>
        </div>

        <div v-if="device === 'phone'" class="mx-auto w-full max-w-[390px] overflow-hidden rounded-[2rem] border-8 border-ui-text bg-ui-text shadow-xl">
            <iframe
                ref="frame"
                :key="`phone:${url}`"
                :src="url"
                title="معاينة الدعوة على الجوال"
                class="block h-[min(780px,calc(100dvh-9rem))] w-full rounded-[1.4rem] bg-ui-surface"
            ></iframe>
        </div>

        <div v-else ref="stage" dir="ltr" class="w-full overflow-hidden rounded-lg border-4 border-ui-text bg-ui-text shadow-xl" :style="{ height: `${DESKTOP.height * scale}px` }">
            <iframe
                ref="frame"
                :key="`desktop:${url}`"
                :src="url"
                title="معاينة الدعوة على الحاسوب"
                class="block origin-top-left bg-ui-surface"
                :style="{ width: `${DESKTOP.width}px`, height: `${DESKTOP.height}px`, transform: `scale(${scale})` }"
            ></iframe>
        </div>

        <a class="inline-flex min-h-11 items-center justify-self-start rounded-lg text-sm text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary" :href="url" target="_blank" rel="noopener">افتح النسخة المحفوظة في نافذة</a>
    </div>
</template>

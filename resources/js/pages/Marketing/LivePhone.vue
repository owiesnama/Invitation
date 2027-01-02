<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';

import { DEMO_DETAILS, PREVIEW_READY, type DemoDetails } from '@/invitation/preview';
import type { Lang } from '@/types';

/* A phone showing a theme's demo, live, with the names and day a visitor types. Until the demo is asked for and ready
   its picture stands in its place. A wide screen loads it by itself once the page is done; a phone, or a visitor
   saving data, only when they ask (`load`). What is typed goes to the frame alone, never to the server. */
const props = defineProps<{
    lang: Lang;
    /** The demo, as drawn inside a frame. */
    src: string;
    /** The demo's first screen, shown until it is live. */
    picture: string;
    details: DemoDetails;
}>();

const words = {
    ar: { frame: 'دعوة حيّة بتصميم تجريبي', open: 'افتحوا الدعوة', loading: 'تُفتح الدعوة…' },
    en: { frame: 'A live demo invitation', open: 'Open the invitation', loading: 'Opening the invitation…' },
};

const frame = ref<HTMLIFrameElement | null>(null);
const asked = ref(false);
const ready = ref(false);

function load() {
    asked.value = true;
}

defineExpose({ load });

function send() {
    frame.value?.contentWindow?.postMessage({ type: DEMO_DETAILS, details: { ...props.details } }, window.location.origin);
}

function answer(message: MessageEvent) {
    if (message.origin !== window.location.origin || message.source !== frame.value?.contentWindow) return;
    if (message.data?.type !== PREVIEW_READY) return;
    ready.value = true;
    send();
}

watch(() => props.details, send, { deep: true });

function loadOnWideScreens() {
    const { connection } = navigator as Navigator & { connection?: { saveData?: boolean } };
    if (window.matchMedia('(min-width: 64rem)').matches && !connection?.saveData) load();
}

onMounted(() => {
    window.addEventListener('message', answer);
    if (document.readyState === 'complete') loadOnWideScreens();
    else window.addEventListener('load', loadOnWideScreens, { once: true });
});

onBeforeUnmount(() => {
    window.removeEventListener('message', answer);
    window.removeEventListener('load', loadOnWideScreens);
});
</script>

<template>
    <!-- Drawn at a phone's width and scaled down, so the layout is a real phone's. -->
    <div
        dir="ltr"
        class="relative box-content h-[calc(780px*var(--phone))] w-[calc(390px*var(--phone))] overflow-hidden rounded-[2.25rem] border-6 border-ui-text bg-ui-text shadow-xl [--phone:0.7] lg:[--phone:0.8]"
        data-testid="live-phone"
    >
        <iframe
            v-if="asked"
            ref="frame"
            :src="src"
            :title="words[lang].frame"
            class="block h-[780px] w-[390px] origin-top-left scale-(--phone) bg-ui-surface"
        ></iframe>
        <template v-if="!ready">
            <img :src="picture" width="780" height="1560" alt="" fetchpriority="high" class="absolute inset-0 size-full object-cover object-top" />
            <button
                type="button"
                :disabled="asked"
                :lang="lang"
                :dir="lang === 'ar' ? 'rtl' : 'ltr'"
                class="absolute inset-0 flex cursor-pointer items-end justify-center rounded-[1.9rem] pb-6 focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-ui-primary disabled:cursor-default"
                data-testid="open-live"
                @click="load"
            >
                <span class="inline-flex min-h-11 items-center rounded-full bg-ui-primary px-5 font-medium text-ui-on-primary shadow-lg">{{
                    asked ? words[lang].loading : words[lang].open
                }}</span>
            </button>
        </template>
    </div>
</template>

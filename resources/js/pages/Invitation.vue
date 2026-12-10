<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

import { PREVIEW_DRAFT, PREVIEW_READY } from '@/invitation/preview';
import { themeComponent } from '@/themes';
import type { ThemeProps, Wedding } from '@/types';

const props = defineProps<ThemeProps & { theme: string; previewing: boolean }>();

const Theme = computed(() => themeComponent(props.theme));

/* While the couple edit their details in the admin panel, this page sits in a frame there and shows what they have
   typed before they save it. Guests never get a draft: only a signed-in preview listens for one. */
const draft = ref<Wedding | null>(null);
const wedding = computed(() => draft.value ?? props.wedding);

function receiveDraft(message: MessageEvent) {
    if (message.origin !== window.location.origin || message.source !== window.parent) return;
    if (message.data?.type === PREVIEW_DRAFT) draft.value = message.data.wedding;
}

onMounted(() => {
    if (!props.previewing || window.parent === window) return;

    window.addEventListener('message', receiveDraft);
    window.parent.postMessage({ type: PREVIEW_READY }, window.location.origin);
});

onBeforeUnmount(() => window.removeEventListener('message', receiveDraft));

const title = computed(() => {
    const { groom, bride } = wedding.value;

    return `دعوة زفاف ${groom.ar} و${bride.ar} · ${groom.en} & ${bride.en}'s Wedding`;
});
</script>

<template>
    <Head>
        <title>{{ title }}</title>
    </Head>

    <component :is="Theme" :wedding="wedding" :approved_wishes="approved_wishes" :own_wish="own_wish" />
</template>

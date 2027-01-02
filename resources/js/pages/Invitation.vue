<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, provide, ref, watchEffect } from 'vue';

import { fitNames } from '@/invitation/fitNames';
import {
    OWN_RSVP,
    OWN_WISH_NAME,
    PREVIEW_DRAFT,
    PREVIEW_READY,
    PREVIEWING,
    RSVPS_FULL,
    RSVPS_OPEN,
    WISH_MEDIA,
    WISHES_FULL,
    WISHES_OPEN,
} from '@/invitation/preview';
import { pageTitle } from '@/occasions';
import { themeComponent } from '@/themes';
import type { Look, MediaKind, OwnRsvp, ThemeProps, Wedding } from '@/types';

const props = defineProps<ThemeProps & { theme: string; look: Look; previewing: boolean; hidden_from_guests: boolean; waiting_for_update: boolean; wishes_open: boolean; wishes_full: boolean; wish_media: MediaKind[]; rsvps_open: boolean; rsvps_full: boolean; own_rsvp: OwnRsvp | null }>();

const Theme = computed(() => themeComponent(props.theme));

// Every theme's wish and RSVP forms read these, so none of them has to pass them along.
provide(PREVIEWING, props.previewing);
provide(WISHES_OPEN, props.wishes_open);
provide(WISHES_FULL, props.wishes_full);
provide(WISH_MEDIA, computed(() => props.wish_media));
provide(RSVPS_OPEN, computed(() => props.rsvps_open));
provide(RSVPS_FULL, computed(() => props.rsvps_full));
provide(OWN_RSVP, computed(() => props.own_rsvp));
provide(OWN_WISH_NAME, computed(() => props.own_wish?.name ?? null));

/* While the couple edit their details in the dashboard, this page sits in a frame there and shows what they have
   typed before they save it. Guests never get a draft: only a signed-in preview listens for one. */
const draft = ref<Wedding | null>(null);
const wedding = computed(() => draft.value ?? props.wedding);

function receiveDraft(message: MessageEvent) {
    if (message.origin !== window.location.origin || message.source !== window.parent) return;
    if (message.data?.type === PREVIEW_DRAFT) draft.value = message.data.wedding;
}

/* Opened on its own from the dashboard, the preview says whether guests can see it; inside the builder's frames the
   builder says enough. */
const standalonePreview = ref(false);

onMounted(() => {
    standalonePreview.value = props.previewing && window.parent === window;
    if (!props.previewing || window.parent === window) return;

    window.addEventListener('message', receiveDraft);
    window.parent.postMessage({ type: PREVIEW_READY }, window.location.origin);
});

/* The palette and font the couple picked. A theme sets its own tokens on its root class in a layer, so a rule outside
   any layer wins over them. It also sets them on the page and its body, whose background the themes colour too. */
const look = document.createElement('style');
watchEffect(() => {
    const tokens = Object.entries(props.look.tokens).map(([token, value]) => `${token}: ${value};`);
    look.textContent = tokens.length ? `:root, body, .theme-${props.theme} { ${tokens.join(' ')} }` : '';
});

onMounted(() => document.head.append(look));

fitNames(wedding);

onBeforeUnmount(() => {
    window.removeEventListener('message', receiveDraft);
    look.remove();
});

const title = computed(() => pageTitle(props.occasion, wedding.value));
</script>

<template>
    <Head>
        <title>{{ title }}</title>
    </Head>

    <p
        v-if="standalonePreview"
        class="sticky top-0 z-50 bg-ui-primary px-4 py-2 text-center font-ui text-sm text-ui-on-primary"
        dir="rtl"
        lang="ar"
        role="status"
        data-testid="preview-bar"
    >
        {{ hidden_from_guests ? 'معاينة خاصة: لا يراها الضيوف الآن.' : waiting_for_update ? 'معاينة المسودة: لم تصل تعديلاتك إلى ضيوفك بعد.' : 'معاينة: هكذا يرى الضيوف دعوتك.' }}
    </p>

    <component :is="Theme" :occasion="occasion" :wedding="wedding" :approved_wishes="approved_wishes" :own_wish="own_wish" :photo="photo" :music="music" />
</template>

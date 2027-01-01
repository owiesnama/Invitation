<script setup lang="ts">
import { computed, ref } from 'vue';

import { buttonClass, fieldClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';

const props = defineProps<{
    url: string;
    /** The message WhatsApp opens with: the invitation's title and names, then its address. */
    message: string;
}>();

const copied = ref(false);
let copiedTimer: number | undefined;
// Some browsers refuse the clipboard, outside a secure page or without permission; the address is then selected
// for copying by hand.
const refused = ref(false);
const field = ref<HTMLInputElement | null>(null);
const whatsapp = computed(() => `https://wa.me/?text=${encodeURIComponent(props.message)}`);

async function copy() {
    try {
        await navigator.clipboard.writeText(props.url);
        copied.value = true;
        refused.value = false;
        window.clearTimeout(copiedTimer);
        copiedTimer = window.setTimeout(() => (copied.value = false), 2500);
    } catch {
        refused.value = true;
        selectAddress();
    }
}

// select() alone doesn't select a read-only field on iOS.
function selectAddress() {
    field.value?.focus();
    field.value?.setSelectionRange(0, props.url.length);
}

const announcement = computed(() =>
    copied.value ? 'نُسخ الرابط. ألصقه حيث تشاء.' : refused.value ? 'لم يسمح المتصفح بالنسخ. الرابط محدد في الحقل أعلاه، فانسخه يدوياً.' : '',
);
</script>

<template>
    <Card id="share" class="scroll-mt-4" aria-labelledby="share-heading" data-testid="share-panel">
        <h2 id="share-heading" class="text-xl leading-snug font-bold">شارك الدعوة</h2>
        <label class="grid gap-1.5 text-sm font-medium" for="share_url">
            رابط الدعوة
            <input id="share_url" ref="field" :value="url" dir="ltr" readonly :class="fieldClass" @focus="selectAddress" />
        </label>
        <div class="flex flex-wrap gap-2">
            <Button @click="copy">{{ copied ? 'نُسخ الرابط' : 'انسخ الرابط' }}</Button>
            <a :href="whatsapp" target="_blank" rel="noopener noreferrer" :class="buttonClass('secondary')" data-testid="share-whatsapp">أرسلها عبر واتساب</a>
        </div>
        <!-- Always there, so screen readers announce what changes in it. -->
        <p class="text-sm" :class="copied ? 'text-ui-success' : 'text-ui-muted'" role="status" aria-live="polite">{{ announcement }}</p>
    </Card>
</template>

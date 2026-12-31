<script setup lang="ts">
import { computed, ref } from 'vue';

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

const button =
    'inline-flex min-h-11 cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <section class="mt-6 grid gap-3 rounded-xl border border-line bg-card p-5" aria-labelledby="share-heading" data-testid="share-panel">
        <h2 id="share-heading" class="font-display-ar text-2xl leading-snug text-gold">شارك الدعوة</h2>
        <label class="grid gap-1 text-sm text-muted" for="share_url">
            رابط الدعوة
            <input
                id="share_url"
                ref="field"
                :value="url"
                dir="ltr"
                readonly
                class="w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light"
                @focus="selectAddress"
            />
        </label>
        <div class="flex flex-wrap gap-2">
            <button type="button" :class="[button, 'bg-gold text-paper']" @click="copy">
                {{ copied ? 'نُسخ الرابط' : 'انسخ الرابط' }}
            </button>
            <a :href="whatsapp" target="_blank" rel="noopener noreferrer" :class="[button, 'text-gold']" data-testid="share-whatsapp">أرسلها عبر واتساب</a>
        </div>
        <!-- Always there, so screen readers announce what changes in it. -->
        <p class="text-sm" :class="copied ? 'text-sage' : 'text-muted'" role="status" aria-live="polite">{{ announcement }}</p>
    </section>
</template>

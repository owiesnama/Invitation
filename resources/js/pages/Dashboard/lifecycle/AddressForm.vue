<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import { slugErrorMessage, wellFormedSlug } from '@/pages/Dashboard/slug';
import type { InvitationSummary } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    /** Where an invitation would be served, with `{slug}` for its address. */
    address: string;
}>();

const form = useForm({ slug: '' });
const newAddress = computed(() => props.address.replace('{slug}', form.slug || 'your-names'));
const error = computed(() => slugErrorMessage(form.errors.slug));
const changed = computed(() => usePage().flash?.address === 'changed');

// Only an invitation guests have opened has links out there, and guests who may want to edit their wish.
const seenByGuests = computed(() => props.invitation.state !== 'draft');

function submit() {
    const question =
        'يتغيّر عنوان الدعوة، وتوصل روابطها القديمة إلى العنوان الجديد. من أرسل رسالة لن يستطيع تعديلها من العنوان الجديد. هل تريد المتابعة؟';
    if (seenByGuests.value && !window.confirm(question)) return;
    form.patch(`/dashboard/invitations/${props.invitation.slug}/slug`, { preserveScroll: true, onSuccess: () => form.reset() });
}
</script>

<template>
    <form class="mt-8 grid gap-3 rounded-xl border border-line bg-card p-5" data-testid="address-form" @submit.prevent="submit">
        <h2 class="font-display-ar text-2xl leading-snug text-gold">عنوان الدعوة</h2>
        <p v-if="changed" class="text-sm text-sage" role="status">تغيّر عنوان الدعوة. الروابط القديمة توصل الضيوف إلى العنوان الجديد.</p>
        <p class="text-sm text-ink">
            عنوانها الآن:
            <span dir="ltr" class="font-medium">{{ invitation.url.replace(/^https?:\/\//, '') }}</span>
        </p>
        <p class="text-sm text-muted">
            يبقى العنوان القديم محجوزاً لدعوتك، وتوصل روابطه إلى العنوان الجديد، ويمكنك العودة إليه.
            <template v-if="seenByGuests">من أرسل رسالة من العنوان القديم لن يستطيع تعديلها من الجديد.</template>
        </p>
        <label class="grid gap-1 text-sm text-muted" for="new_slug">
            العنوان الجديد
            <input
                id="new_slug"
                v-model.trim="form.slug"
                dir="ltr"
                autocomplete="off"
                autocapitalize="none"
                spellcheck="false"
                maxlength="63"
                required
                :aria-invalid="error ? 'true' : undefined"
                class="w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light"
                @input="(form.slug = form.slug.toLowerCase()), form.clearErrors('slug')"
            />
        </label>
        <p class="text-sm text-muted">
            الرابط الجديد:
            <span dir="ltr" class="text-ink">{{ newAddress }}</span>
        </p>
        <p v-if="form.slug && !wellFormedSlug(form.slug)" class="-mt-1 text-sm text-rose" role="alert">
            استخدم حروفاً إنجليزية صغيرة وأرقاماً وشرطات فقط، من ٣ إلى ٦٣ حرفاً.
        </p>
        <p v-if="error" class="-mt-1 text-sm text-rose" role="alert">{{ error }}</p>
        <button
            type="submit"
            :disabled="form.processing || !wellFormedSlug(form.slug) || form.slug === invitation.slug"
            class="min-h-11 cursor-pointer justify-self-start rounded-full border border-gold px-5 py-2 text-sm font-medium text-gold disabled:cursor-not-allowed disabled:opacity-50"
        >
            غيّر العنوان
        </button>
    </form>
</template>

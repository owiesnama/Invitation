<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import { slugErrorMessage, wellFormedSlug } from '@/pages/Dashboard/slug';
import { fieldClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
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
    <Card as="form" class="mt-8" data-testid="address-form" @submit.prevent="submit">
        <h2 class="text-xl leading-snug font-bold">عنوان الدعوة</h2>
        <Notice v-if="changed" tone="success">تغيّر عنوان الدعوة. الروابط القديمة توصل الضيوف إلى العنوان الجديد.</Notice>
        <p>
            عنوانها الآن:
            <span dir="ltr" class="font-medium">{{ invitation.url.replace(/^https?:\/\//, '') }}</span>
        </p>
        <p class="text-sm text-ui-muted">
            يبقى العنوان القديم محجوزاً لدعوتك، وتوصل روابطه إلى العنوان الجديد، ويمكنك العودة إليه.
            <template v-if="seenByGuests">من أرسل رسالة من العنوان القديم لن يستطيع تعديلها من الجديد.</template>
        </p>
        <label class="grid gap-1.5 text-sm font-medium" for="new_slug">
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
                :class="fieldClass"
                @input="(form.slug = form.slug.toLowerCase()), form.clearErrors('slug')"
            />
        </label>
        <p class="text-sm text-ui-muted">
            الرابط الجديد:
            <span dir="ltr" class="text-ui-text">{{ newAddress }}</span>
        </p>
        <p v-if="form.slug && !wellFormedSlug(form.slug)" class="-mt-1 text-sm text-ui-danger" role="alert">
            استخدم حروفاً إنجليزية صغيرة وأرقاماً وشرطات فقط، من ٣ إلى ٦٣ حرفاً.
        </p>
        <p v-if="error" class="-mt-1 text-sm text-ui-danger" role="alert">{{ error }}</p>
        <Button
            type="submit"
            variant="secondary"
            class="justify-self-start"
            :disabled="form.processing || !wellFormedSlug(form.slug) || form.slug === invitation.slug"
        >
            غيّر العنوان
        </Button>
    </Card>
</template>

<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import InvitationLayout from '@/layouts/InvitationLayout.vue';
import { occasions } from '@/occasions';
import AddressForm from '@/pages/Dashboard/lifecycle/AddressForm.vue';
import ArchivePanel from '@/pages/Dashboard/lifecycle/ArchivePanel.vue';
import { slugErrorMessage, wellFormedSlug } from '@/pages/Dashboard/slug';
import { fieldClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import type { InvitationSummary } from '@/types';

const props = defineProps<{
    customer: string;
    invitation: InvitationSummary;
    /** False for an invitation served at a domain of its own, which only the operator renames, archives or deletes. */
    can_change_address: boolean;
    can_archive: boolean;
    can_delete: boolean;
    /** Whether it can't be published again without a package. */
    needs_package: boolean;
    /** Where an invitation would be served, with `{slug}` for its address. */
    address: string;
    can_copy: boolean;
    has_package: boolean;
}>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);

const deletion = useForm({ slug: '' });
const deletionError = computed(() => (deletion.errors.slug ? 'اكتب عنوان الدعوة كما هو.' : null));
const copying = useForm({ slug: '' });
const copyAddress = computed(() => props.address.replace('{slug}', copying.slug || 'your-names'));
const copyError = computed(() => slugErrorMessage(copying.errors.slug));
</script>

<template>
    <InvitationLayout :invitation="invitation" :customer="customer" tab="settings">
        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <AddressForm v-if="can_change_address" :invitation="invitation" :address="address" />

            <Card data-testid="occasion">
                <h2 class="text-xl leading-snug font-bold">نوع المناسبة</h2>
                <p>{{ occasions[invitation.occasion].name }}</p>
                <p v-if="invitation.state === 'draft'" class="text-sm text-ui-muted">يمكنك تغييره من «التصميم» حتى تنشر الدعوة أول مرة.</p>
                <p v-else class="text-sm text-ui-muted">
                    لا يتغيّر بعد نشر الدعوة أول مرة، فقد قرأها ضيوفك. لمناسبة أخرى، انسخ الدعوة وغيّر نوع النسخة قبل نشرها.
                </p>
            </Card>

            <Card as="form" @submit.prevent="copying.post(`${base}/copies`, { preserveScroll: true })">
                <h2 class="text-xl leading-snug font-bold">نسخ الدعوة</h2>
                <template v-if="can_copy">
                    <p>تبدأ النسخة بمظهر هذه الدعوة وألوانها وتفاصيلها ومسودتها وصورتها وموسيقاها، دون رسائل الضيوف. اختر لها عنواناً جديداً:</p>
                    <label class="grid gap-1.5 text-sm font-medium" for="copy_slug">
                        عنوان النسخة
                        <input
                            id="copy_slug"
                            v-model.trim="copying.slug"
                            dir="ltr"
                            autocomplete="off"
                            autocapitalize="none"
                            spellcheck="false"
                            maxlength="63"
                            required
                            :aria-invalid="copyError ? 'true' : undefined"
                            :class="fieldClass"
                            @input="(copying.slug = copying.slug.toLowerCase()), copying.clearErrors('slug')"
                        />
                    </label>
                    <p class="text-sm text-ui-muted">
                        رابط النسخة:
                        <span dir="ltr" class="text-ui-text">{{ copyAddress }}</span>
                    </p>
                    <p v-if="copying.slug && !wellFormedSlug(copying.slug)" class="-mt-1 text-sm text-ui-danger" role="alert">
                        استخدم حروفاً إنجليزية صغيرة وأرقاماً وشرطات فقط، من ٣ إلى ٦٣ حرفاً.
                    </p>
                    <p v-if="copyError" class="-mt-1 text-sm text-ui-danger" role="alert">{{ copyError }}</p>
                    <Button type="submit" variant="secondary" class="justify-self-start" :disabled="copying.processing || !wellFormedSlug(copying.slug)">
                        انسخ الدعوة
                    </Button>
                </template>
                <p v-else class="text-ui-muted">وصلت إلى أكبر عدد من الدعوات المتاح لحسابك. احذف دعوة لا تحتاجها لتنسخ هذه.</p>
            </Card>

            <ArchivePanel v-if="can_archive" :invitation="invitation" :needs-package="needs_package" />

            <Card v-if="can_delete" as="form" danger class="mt-8" @submit.prevent="deletion.delete(base, { preserveScroll: true })">
                <h2 class="text-xl leading-snug font-bold text-ui-danger">حذف الدعوة</h2>
                <p>
                    تُحذف الدعوة مع كل رسائل ضيوفها ومرفقاتهم، ويتوقف رابطها عن العمل، ولا يمكن التراجع. للتأكيد اكتب عنوانها:
                    <span dir="ltr" class="font-medium">{{ invitation.slug }}</span>
                </p>
                <p v-if="has_package" class="text-ui-danger">باقتها تُحذف معها ولا تُسترد، ولا تنتقل إلى دعوة أخرى.</p>
                <label class="grid gap-1.5 text-sm font-medium" for="delete_slug">
                    عنوان الدعوة
                    <input
                        id="delete_slug"
                        v-model.trim="deletion.slug"
                        dir="ltr"
                        autocomplete="off"
                        autocapitalize="none"
                        spellcheck="false"
                        required
                        :aria-invalid="deletionError ? 'true' : undefined"
                        :class="fieldClass"
                    />
                </label>
                <p v-if="deletionError" class="-mt-1 text-sm text-ui-danger" role="alert">{{ deletionError }}</p>
                <Button type="submit" variant="danger" class="justify-self-start" :disabled="deletion.processing">حذف الدعوة نهائياً</Button>
            </Card>
        </main>
    </InvitationLayout>
</template>

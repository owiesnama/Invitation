<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import { slugErrorMessage, wellFormedSlug } from '@/pages/Dashboard/slug';
import { fieldClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';

const props = defineProps<{ customer: string; address: string; limit_reached: boolean }>();

const form = useForm({ slug: '' });

const wellFormed = computed(() => wellFormedSlug(form.slug));
const preview = computed(() => props.address.replace('{slug}', form.slug || 'your-names'));

function onInput() {
    form.slug = form.slug.toLowerCase();
    form.clearErrors('slug');
}

const slugError = computed(() => slugErrorMessage(form.errors.slug));
</script>

<template>
    <PlatformLayout title="دعوة جديدة" :customer="customer">
        <main class="mx-auto grid max-w-3xl gap-4 px-4 pt-6 pb-16">
            <h1 class="text-3xl leading-snug font-bold">دعوة جديدة</h1>

            <Card v-if="limit_reached">
                <h2 class="text-xl leading-snug font-bold">لا يمكن إنشاء دعوة أخرى الآن</h2>
                <p class="text-ui-muted">وصلت إلى أكبر عدد من الدعوات المتاح لحسابك. احذف دعوة لا تحتاجها لتنشئ غيرها.</p>
            </Card>

            <Card v-else as="form" @submit.prevent="form.post('/dashboard/invitations')">
                <p>
                    اختر عنوان دعوتك، وهو ما يكتبه ضيوفك أو يفتحونه من الرابط، مثلاً اسماكما بالإنجليزية. يمكنك تغييره لاحقاً من
                    «الإعدادات» في صفحة الدعوة، وتبقى الروابط القديمة توصل ضيوفك إليها.
                </p>
                <label class="grid gap-1.5 text-sm font-medium" for="slug">
                    عنوان الدعوة
                    <input
                        id="slug"
                        v-model.trim="form.slug"
                        dir="ltr"
                        autocomplete="off"
                        autocapitalize="none"
                        spellcheck="false"
                        maxlength="63"
                        required
                        :class="fieldClass"
                        :aria-invalid="slugError ? 'true' : undefined"
                        aria-describedby="slug_help"
                        @input="onInput"
                    />
                </label>
                <p id="slug_help" class="-mt-2 text-sm text-ui-muted">
                    من ٣ إلى ٦٣ حرفاً إنجليزياً صغيراً أو رقماً أو شرطة (-)، لا تبدأ ولا تنتهي بشرطة.
                </p>
                <p class="text-sm text-ui-muted">
                    رابط الدعوة:
                    <span dir="ltr" class="text-ui-text">{{ preview }}</span>
                </p>
                <p v-if="form.slug && !wellFormed" class="-mt-2 text-sm text-ui-danger" role="alert">
                    استخدم حروفاً إنجليزية صغيرة وأرقاماً وشرطات فقط، من ٣ إلى ٦٣ حرفاً.
                </p>
                <p v-if="slugError" class="-mt-2 text-sm text-ui-danger" role="alert">{{ slugError }}</p>
                <Button type="submit" :disabled="form.processing || !wellFormed" class="justify-self-start">إنشاء الدعوة</Button>
            </Card>
        </main>
    </PlatformLayout>
</template>

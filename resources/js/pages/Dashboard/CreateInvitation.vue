<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import { slugErrorMessage, wellFormedSlug } from '@/pages/Dashboard/slug';

const props = defineProps<{ address: string; limit_reached: boolean }>();

const form = useForm({ slug: '' });

const wellFormed = computed(() => wellFormedSlug(form.slug));
const preview = computed(() => props.address.replace('{slug}', form.slug || 'your-names'));

function onInput() {
    form.slug = form.slug.toLowerCase();
    form.clearErrors('slug');
}

const slugError = computed(() => slugErrorMessage(form.errors.slug));

const button =
    'rounded-full border border-line bg-card px-4 py-1.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const field =
    'w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light';
</script>

<template>
    <PlatformLayout bare title="دعوة جديدة">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <h1 class="font-display-ar text-3xl leading-snug text-gold">دعوة جديدة</h1>
                <Link :class="[button, 'text-gold']" href="/dashboard">دعواتي</Link>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-4 px-4 pt-5 pb-16">
            <section v-if="limit_reached" class="grid gap-2 rounded-xl border border-line bg-card p-6">
                <h2 class="font-display-ar text-2xl text-gold">لا يمكن إنشاء دعوة أخرى الآن</h2>
                <p class="text-muted">وصلت إلى أكبر عدد من الدعوات المتاح لحسابك. احذف دعوة لا تحتاجها لتنشئ غيرها.</p>
            </section>

            <form v-else class="grid gap-4 rounded-xl border border-line bg-card p-6" @submit.prevent="form.post('/dashboard/invitations')">
                <p class="text-ink">
                    اختر عنوان دعوتك، وهو ما يكتبه ضيوفك أو يفتحونه من الرابط، مثلاً اسماكما بالإنجليزية. يمكنك تغييره لاحقاً من صفحة
                    الدعوة، وتبقى الروابط القديمة توصل ضيوفك إليها.
                </p>
                <label class="grid gap-1 text-sm text-muted" for="slug">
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
                        :class="field"
                        :aria-invalid="slugError ? 'true' : undefined"
                        aria-describedby="slug_help"
                        @input="onInput"
                    />
                </label>
                <p id="slug_help" class="-mt-2 text-sm text-muted">
                    من ٣ إلى ٦٣ حرفاً إنجليزياً صغيراً أو رقماً أو شرطة (-)، لا تبدأ ولا تنتهي بشرطة.
                </p>
                <p class="text-sm text-muted">
                    رابط الدعوة:
                    <span dir="ltr" class="text-ink">{{ preview }}</span>
                </p>
                <p v-if="form.slug && !wellFormed" class="-mt-2 text-sm text-rose" role="alert">
                    استخدم حروفاً إنجليزية صغيرة وأرقاماً وشرطات فقط، من ٣ إلى ٦٣ حرفاً.
                </p>
                <p v-if="slugError" class="-mt-2 text-sm text-rose" role="alert">{{ slugError }}</p>
                <button
                    type="submit"
                    :disabled="form.processing || !wellFormed"
                    class="cursor-pointer justify-self-start rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card disabled:cursor-not-allowed disabled:opacity-50"
                >
                    إنشاء الدعوة
                </button>
            </form>
        </main>
    </PlatformLayout>
</template>

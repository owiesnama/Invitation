<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import { slugErrorMessage, wellFormedSlug } from '@/pages/Dashboard/slug';
import { fieldClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';
import OccasionPicker from '@/platform/OccasionPicker.vue';
import { occasions } from '@/occasions';
import { forgetTried, recallTried } from '@/tried';
import type { Occasion } from '@/types';

const props = defineProps<{
    customer: string;
    address: string;
    limit_reached: boolean;
    themes: { slug: string; name: string; swatches: string[] }[];
    /** Preselected: the one a demo chose, or the default. */
    theme: string;
    /** Preselected: what the demo they chose was for, or a wedding. */
    occasion: Occasion;
}>();

/* What they tried an invitation with on the landing page, to start this one from; with nothing tried, it isn't asked. */
const tried = recallTried();
const hasTried = Boolean(tried.groom || tried.bride || tried.day);

const form = useForm({ occasion: props.occasion, slug: '', theme: props.theme, ...tried });

/* An occasion with one name takes only the day. */
const forCouple = computed(() => !occasions[form.occasion].honoree);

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

            <Card v-else as="form" @submit.prevent="form.post('/dashboard/invitations', { onSuccess: forgetTried })">
                <OccasionPicker v-model="form.occasion" describedby="occasion_help">
                    <p id="occasion_help" class="-mt-1 text-sm text-ui-muted">تبدأ الدعوة بنص يناسبها، ويمكنك تغييرها حتى تنشر الدعوة أول مرة.</p>
                </OccasionPicker>
                <fieldset v-if="hasTried && (forCouple || tried.day)" class="grid gap-3" aria-describedby="tried_help" data-testid="tried">
                    <legend class="text-sm font-medium">{{ forCouple ? 'الأسماء واليوم' : 'اليوم' }}</legend>
                    <p id="tried_help" class="-mt-1 text-sm text-ui-muted">ما كتبته حين جرّبت الدعوة. تبدأ به مسودتها، وتكمله في «التصميم».</p>
                    <div class="grid gap-3 sm:grid-cols-3">
                        <Field v-if="forCouple" id="groom" v-model="form.groom" label="اسم العريس" maxlength="120" autocomplete="off" :error="form.errors.groom" />
                        <Field v-if="forCouple" id="bride" v-model="form.bride" label="اسم العروس" maxlength="120" autocomplete="off" :error="form.errors.bride" />
                        <Field id="day" v-model="form.day" type="date" :label="occasions[form.occasion].day" :error="form.errors.day" />
                    </div>
                </fieldset>
                <p>
                    اختر عنوان دعوتك، وهو ما يكتبه ضيوفك أو يفتحونه من الرابط، مثلاً الاسم بالإنجليزية. يمكنك تغييره لاحقاً من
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
                <fieldset class="grid gap-3" aria-describedby="theme_help">
                    <legend class="text-sm font-medium">التصميم</legend>
                    <p id="theme_help" class="-mt-1 text-sm text-ui-muted">تبدأ الدعوة به، ويمكنك تغييره متى شئت من «التصميم».</p>
                    <div class="grid grid-cols-1 gap-2 min-[25rem]:grid-cols-2 sm:grid-cols-3 lg:grid-cols-4" data-testid="theme-picker">
                        <label
                            v-for="choice in themes"
                            :key="choice.slug"
                            class="flex min-h-11 cursor-pointer items-center gap-2 rounded-lg border border-ui-control bg-ui-raised px-3 py-2 text-sm hover:bg-ui-primary-wash has-checked:border-ui-primary has-checked:bg-ui-primary-wash has-checked:font-bold has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-ui-primary"
                        >
                            <input v-model="form.theme" type="radio" name="theme" :value="choice.slug" class="size-4 flex-none accent-ui-primary" />
                            <span class="flex flex-none -space-x-1.5 rtl:space-x-reverse" aria-hidden="true">
                                <span
                                    v-for="swatch in choice.swatches.slice(0, 3)"
                                    :key="swatch"
                                    class="size-4 rounded-full border border-ui-control"
                                    :style="{ backgroundColor: swatch }"
                                />
                            </span>
                            <span class="min-w-0 wrap-break-word">{{ choice.name }}</span>
                        </label>
                    </div>
                </fieldset>
                <Button type="submit" :disabled="form.processing || !wellFormed" class="justify-self-start">إنشاء الدعوة</Button>
            </Card>
        </main>
    </PlatformLayout>
</template>

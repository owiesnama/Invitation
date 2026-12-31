<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';
import Notice from '@/platform/Notice.vue';
import type { ShownCurrency } from '@/types';

const props = defineProps<{
    name: string;
    email: string;
    verified: boolean;
    can_delete: boolean;
    packages_owned: number;
    status: string | null;
    /** The currency prices are also shown in beside SAR, or null for SAR alone. */
    currency: string | null;
    currencies: ShownCurrency[];
}>();

const profile = useForm({ name: props.name });
const currency = useForm({ currency: props.currency ?? '' });
const email = useForm({ email: props.email, current_password: '' });
const password = useForm({ current_password: '', password: '', password_confirmation: '' });
const sessions = useForm({ password: '' });
const deletion = useForm({ password: '', email: '' });

const notices: Record<string, string> = {
    'profile-updated': 'حُفظ الاسم.',
    'currency-updated': 'حُفظت العملة.',
    'email-updated': 'تغيّر بريدك. أرسلنا إلى العنوان الجديد رابطاً لتأكيده.',
    'password-updated': 'تغيّرت كلمة المرور، وسُجّل خروج حسابك من الأجهزة الأخرى.',
    'other-sessions-ended': 'سُجّل خروج حسابك من الأجهزة الأخرى.',
};
const notice = computed(() => (props.status ? (notices[props.status] ?? null) : null));

function deleteError(error: string | undefined) {
    if (error === 'mismatch') {
        return 'اكتب بريد حسابك كما هو.';
    }
    if (error === 'kept') {
        return 'لا يُحذف الحساب وإحدى دعواتك تعمل على نطاق خاص بها أو كصفحة المنصة الرئيسية؛ تواصل معنا لتحرّرها المنصة أولاً.';
    }

    return error;
}

const heading = 'text-xl leading-snug font-bold';
</script>

<template>
    <PlatformLayout title="حسابي">
        <template #nav>
            <Button v-if="verified" variant="tertiary" href="/dashboard">لوحة التحكم</Button>
            <Button v-else variant="tertiary" href="/verify-email">تأكيد البريد</Button>
            <Button variant="secondary" href="/session" method="delete" as="button">خروج</Button>
        </template>

        <main class="mx-auto grid max-w-2xl gap-5 px-4 pt-5 pb-16 text-start">
            <h1 class="text-3xl leading-snug font-bold">حسابي</h1>

            <Notice v-if="notice" tone="success">{{ notice }}</Notice>

            <Card as="form" @submit.prevent="profile.patch('/account/profile', { preserveScroll: true })">
                <h2 :class="heading">الاسم</h2>
                <Field id="name" v-model="profile.name" label="الاسم" :error="profile.errors.name" type="text" autocomplete="name" required />
                <Button type="submit" :disabled="profile.processing" class="justify-self-start">حفظ</Button>
            </Card>

            <Card as="form" @submit.prevent="currency.patch('/account/currency', { preserveScroll: true })">
                <h2 :class="heading">العملة</h2>
                <Field
                    id="currency"
                    label="العملة"
                    hint="تُسعّر الباقات وتُدفع بالريال السعودي. اختر عملة لترى الأسعار بها أيضاً، تقريباً، بجانب الريال، حين يتوفر لها سعر صرف حديث."
                    :error="currency.errors.currency ? 'اختر عملة من القائمة.' : null"
                >
                    <template #default="{ control }">
                        <select v-model="currency.currency" v-bind="control">
                            <option value="">الريال السعودي وحده</option>
                            <option v-for="shown in currencies" :key="shown.code" :value="shown.code">{{ shown.ar }} ({{ shown.code }})</option>
                        </select>
                    </template>
                </Field>
                <Button type="submit" :disabled="currency.processing" class="justify-self-start">حفظ</Button>
            </Card>

            <Card
                as="form"
                @submit.prevent="email.patch('/account/email', { preserveScroll: true, onFinish: () => email.reset('current_password') })"
            >
                <h2 :class="heading">البريد الإلكتروني</h2>
                <p class="text-sm text-ui-muted">بعد تغييره نرسل رابط تأكيد إلى العنوان الجديد، ولا تفتح لوحة التحكم حتى تؤكده.</p>
                <Field
                    id="email"
                    v-model="email.email"
                    label="البريد الإلكتروني"
                    :error="email.errors.email"
                    type="email"
                    dir="ltr"
                    autocomplete="email"
                    required
                />
                <Field
                    id="email_current_password"
                    v-model="email.current_password"
                    label="كلمة المرور الحالية"
                    :error="email.errors.current_password"
                    type="password"
                    dir="ltr"
                    autocomplete="current-password"
                    required
                />
                <Button type="submit" :disabled="email.processing" class="justify-self-start">تغيير البريد</Button>
            </Card>

            <Card as="form" @submit.prevent="password.patch('/account/password', { preserveScroll: true, onFinish: () => password.reset() })">
                <h2 :class="heading">كلمة المرور</h2>
                <p class="text-sm text-ui-muted">تغييرها يسجّل خروج حسابك من كل الأجهزة الأخرى.</p>
                <Field
                    id="current_password"
                    v-model="password.current_password"
                    label="كلمة المرور الحالية"
                    :error="password.errors.current_password"
                    type="password"
                    dir="ltr"
                    autocomplete="current-password"
                    required
                />
                <Field
                    id="password"
                    v-model="password.password"
                    label="كلمة المرور الجديدة"
                    :error="password.errors.password"
                    type="password"
                    dir="ltr"
                    autocomplete="new-password"
                    minlength="8"
                    required
                />
                <Field
                    id="password_confirmation"
                    v-model="password.password_confirmation"
                    label="تأكيد كلمة المرور"
                    type="password"
                    dir="ltr"
                    autocomplete="new-password"
                    required
                />
                <Button type="submit" :disabled="password.processing" class="justify-self-start">تغيير كلمة المرور</Button>
            </Card>

            <Card as="form" @submit.prevent="sessions.delete('/account/sessions', { preserveScroll: true, onFinish: () => sessions.reset() })">
                <h2 :class="heading">الأجهزة الأخرى</h2>
                <p class="text-sm text-ui-muted">سجّل خروج حسابك من كل جهاز آخر، ويبقى هذا الجهاز مسجّلاً.</p>
                <Field
                    id="sessions_password"
                    v-model="sessions.password"
                    label="كلمة المرور الحالية"
                    :error="sessions.errors.password"
                    type="password"
                    dir="ltr"
                    autocomplete="current-password"
                    required
                />
                <Button type="submit" :disabled="sessions.processing" class="justify-self-start">خروج من الأجهزة الأخرى</Button>
            </Card>

            <Card
                v-if="can_delete"
                as="form"
                danger
                @submit.prevent="deletion.delete('/account', { preserveScroll: true, onFinish: () => deletion.reset('password') })"
            >
                <h2 :class="[heading, 'text-ui-danger']">حذف الحساب</h2>
                <p class="text-sm">
                    يُحذف حسابك مع كل دعواتك ورسائل ضيوفك ومرفقاتهم، ولا يمكن التراجع. للتأكيد اكتب بريد حسابك وكلمة المرور.
                </p>
                <p v-if="packages_owned > 0" class="text-sm text-ui-danger">باقات دعواتك تُحذف معها ولا تُسترد.</p>
                <Field
                    id="delete_email"
                    v-model="deletion.email"
                    label="بريد الحساب"
                    :error="deleteError(deletion.errors.email)"
                    type="email"
                    dir="ltr"
                    autocomplete="off"
                    required
                />
                <Field
                    id="delete_password"
                    v-model="deletion.password"
                    label="كلمة المرور الحالية"
                    :error="deletion.errors.password"
                    type="password"
                    dir="ltr"
                    autocomplete="current-password"
                    required
                />
                <Button type="submit" variant="danger" :disabled="deletion.processing" class="justify-self-start">حذف الحساب نهائياً</Button>
            </Card>
        </main>
    </PlatformLayout>
</template>

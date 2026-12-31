<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import AdminLayout from '@/layouts/AdminLayout.vue';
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

const field =
    'w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light';
const label = 'grid gap-1 text-sm text-muted';
const error = '-mt-2 text-sm text-rose';
const section = 'grid gap-3.5 rounded-xl border border-line bg-card p-6';
const heading = 'font-display-ar text-2xl leading-snug text-gold';
const button =
    'cursor-pointer justify-self-start rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
</script>

<template>
    <AdminLayout title="حسابي">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-2xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <h1 class="font-display-ar text-3xl leading-snug text-gold">حسابي</h1>
                <nav class="flex items-center gap-4 text-sm">
                    <Link v-if="verified" href="/dashboard" class="text-gold underline underline-offset-4">لوحة التحكم</Link>
                    <Link v-else href="/verify-email" class="text-gold underline underline-offset-4">تأكيد البريد</Link>
                    <Link href="/session" method="delete" as="button" class="cursor-pointer text-muted underline underline-offset-4">خروج</Link>
                </nav>
            </div>
        </header>

        <main class="mx-auto grid max-w-2xl gap-5 px-4 pt-5 pb-16 text-start">
            <p v-if="notice" class="rounded-xl border border-line bg-card p-3 text-sm text-gold" role="status">{{ notice }}</p>

            <form :class="section" @submit.prevent="profile.patch('/account/profile', { preserveScroll: true })">
                <h2 :class="heading">الاسم</h2>
                <label :class="label" for="name">
                    الاسم
                    <input id="name" v-model="profile.name" type="text" autocomplete="name" required :class="field" />
                </label>
                <p v-if="profile.errors.name" :class="error" role="alert">{{ profile.errors.name }}</p>
                <button type="submit" :disabled="profile.processing" :class="button">حفظ</button>
            </form>

            <form :class="section" @submit.prevent="currency.patch('/account/currency', { preserveScroll: true })">
                <h2 :class="heading">العملة</h2>
                <p class="text-sm text-muted">
                    تُسعّر الباقات وتُدفع بالريال السعودي. اختر عملة لترى الأسعار بها أيضاً، تقريباً، بجانب الريال، حين يتوفر لها سعر صرف حديث.
                </p>
                <label :class="label" for="currency">
                    العملة
                    <select id="currency" v-model="currency.currency" :class="field">
                        <option value="">الريال السعودي وحده</option>
                        <option v-for="shown in currencies" :key="shown.code" :value="shown.code">{{ shown.ar }} ({{ shown.code }})</option>
                    </select>
                </label>
                <p v-if="currency.errors.currency" :class="error" role="alert">اختر عملة من القائمة.</p>
                <button type="submit" :disabled="currency.processing" :class="button">حفظ</button>
            </form>

            <form
                :class="section"
                @submit.prevent="email.patch('/account/email', { preserveScroll: true, onFinish: () => email.reset('current_password') })"
            >
                <h2 :class="heading">البريد الإلكتروني</h2>
                <p class="text-sm text-muted">بعد تغييره نرسل رابط تأكيد إلى العنوان الجديد، ولا تفتح لوحة التحكم حتى تؤكده.</p>
                <label :class="label" for="email">
                    البريد الإلكتروني
                    <input id="email" v-model="email.email" type="email" dir="ltr" autocomplete="email" required :class="field" />
                </label>
                <p v-if="email.errors.email" :class="error" role="alert">{{ email.errors.email }}</p>
                <label :class="label" for="email_current_password">
                    كلمة المرور الحالية
                    <input
                        id="email_current_password"
                        v-model="email.current_password"
                        type="password"
                        dir="ltr"
                        autocomplete="current-password"
                        required
                        :class="field"
                    />
                </label>
                <p v-if="email.errors.current_password" :class="error" role="alert">{{ email.errors.current_password }}</p>
                <button type="submit" :disabled="email.processing" :class="button">تغيير البريد</button>
            </form>

            <form :class="section" @submit.prevent="password.patch('/account/password', { preserveScroll: true, onFinish: () => password.reset() })">
                <h2 :class="heading">كلمة المرور</h2>
                <p class="text-sm text-muted">تغييرها يسجّل خروج حسابك من كل الأجهزة الأخرى.</p>
                <label :class="label" for="current_password">
                    كلمة المرور الحالية
                    <input
                        id="current_password"
                        v-model="password.current_password"
                        type="password"
                        dir="ltr"
                        autocomplete="current-password"
                        required
                        :class="field"
                    />
                </label>
                <p v-if="password.errors.current_password" :class="error" role="alert">{{ password.errors.current_password }}</p>
                <label :class="label" for="password">
                    كلمة المرور الجديدة
                    <input
                        id="password"
                        v-model="password.password"
                        type="password"
                        dir="ltr"
                        autocomplete="new-password"
                        minlength="8"
                        required
                        :class="field"
                    />
                </label>
                <p v-if="password.errors.password" :class="error" role="alert">{{ password.errors.password }}</p>
                <label :class="label" for="password_confirmation">
                    تأكيد كلمة المرور
                    <input
                        id="password_confirmation"
                        v-model="password.password_confirmation"
                        type="password"
                        dir="ltr"
                        autocomplete="new-password"
                        required
                        :class="field"
                    />
                </label>
                <button type="submit" :disabled="password.processing" :class="button">تغيير كلمة المرور</button>
            </form>

            <form :class="section" @submit.prevent="sessions.delete('/account/sessions', { preserveScroll: true, onFinish: () => sessions.reset() })">
                <h2 :class="heading">الأجهزة الأخرى</h2>
                <p class="text-sm text-muted">سجّل خروج حسابك من كل جهاز آخر، ويبقى هذا الجهاز مسجّلاً.</p>
                <label :class="label" for="sessions_password">
                    كلمة المرور الحالية
                    <input
                        id="sessions_password"
                        v-model="sessions.password"
                        type="password"
                        dir="ltr"
                        autocomplete="current-password"
                        required
                        :class="field"
                    />
                </label>
                <p v-if="sessions.errors.password" :class="error" role="alert">{{ sessions.errors.password }}</p>
                <button type="submit" :disabled="sessions.processing" :class="button">خروج من الأجهزة الأخرى</button>
            </form>

            <form v-if="can_delete" :class="[section, 'border-rose/40']" @submit.prevent="deletion.delete('/account', { preserveScroll: true, onFinish: () => deletion.reset('password') })">
                <h2 class="font-display-ar text-2xl leading-snug text-rose">حذف الحساب</h2>
                <p class="text-sm text-ink">
                    يُحذف حسابك مع كل دعواتك ورسائل ضيوفك ومرفقاتهم، ولا يمكن التراجع. للتأكيد اكتب بريد حسابك وكلمة المرور.
                </p>
                <p v-if="packages_owned > 0" class="text-sm text-rose">باقات دعواتك تُحذف معها ولا تُسترد.</p>
                <label :class="label" for="delete_email">
                    بريد الحساب
                    <input id="delete_email" v-model="deletion.email" type="email" dir="ltr" autocomplete="off" required :class="field" />
                </label>
                <p v-if="deletion.errors.email" :class="error" role="alert">{{ deleteError(deletion.errors.email) }}</p>
                <label :class="label" for="delete_password">
                    كلمة المرور الحالية
                    <input
                        id="delete_password"
                        v-model="deletion.password"
                        type="password"
                        dir="ltr"
                        autocomplete="current-password"
                        required
                        :class="field"
                    />
                </label>
                <p v-if="deletion.errors.password" :class="error" role="alert">{{ deletion.errors.password }}</p>
                <button
                    type="submit"
                    :disabled="deletion.processing"
                    class="cursor-pointer justify-self-start rounded-full border border-rose bg-rose px-5 py-2 text-sm font-medium text-card disabled:cursor-not-allowed disabled:opacity-50"
                >
                    حذف الحساب نهائياً
                </button>
            </form>
        </main>
    </AdminLayout>
</template>

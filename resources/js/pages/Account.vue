<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import { buttonClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';
import Notice from '@/platform/Notice.vue';
import type { InvitationSummary, ShownCurrency } from '@/types';

const props = defineProps<{
    /** The dashboard's header, once the dashboard opens for the account; null for administrators and before the address is confirmed. */
    customer: string | null;
    /** A customer's invitations, each with its package on its Package tab; none until the dashboard opens for them. */
    invitations: InvitationSummary[];
    name: string;
    email: string;
    verified: boolean;
    can_delete: boolean;
    packages_owned: number;
    status: string | null;
    /** The currency prices are also shown in beside the dollar, or null for dollars alone. */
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
// Each form says it worked in its own card, where the page stays once it is sent.
function noticeOf(status: string): string | null {
    return props.status === status ? notices[status] : null;
}

function deleteError(error: string | undefined) {
    if (error === 'mismatch') {
        return 'اكتب بريد حسابك كما هو.';
    }
    if (error === 'kept') {
        return 'لا يُحذف الحساب وإحدى دعواتك تعمل على نطاق خاص بها أو كصفحة المنصة الرئيسية؛ تواصل معنا لتحرّرها المنصة أولاً.';
    }

    return error;
}

const sections = computed(() => [
    { id: 'profile', label: 'الملف الشخصي' },
    { id: 'security', label: 'الأمان' },
    ...(props.customer !== null ? [{ id: 'packages', label: 'الباقات والمدفوعات' }] : []),
    ...(props.can_delete ? [{ id: 'danger', label: 'منطقة الخطر' }] : []),
]);

const section = 'grid scroll-mt-4 gap-4';
const sectionHeading = 'text-2xl leading-snug font-bold';
const heading = 'text-xl leading-snug font-bold';
</script>

<template>
    <PlatformLayout title="حسابي" :customer="customer ?? undefined">
        <template v-if="customer === null" #nav>
            <Button v-if="verified" variant="tertiary" href="/dashboard">لوحة التحكم</Button>
            <Button v-else variant="tertiary" href="/verify-email">تأكيد البريد</Button>
            <Button variant="secondary" href="/session" method="delete" as="button">خروج</Button>
        </template>

        <main class="mx-auto grid max-w-2xl gap-5 px-4 pt-5 pb-16 text-start">
            <h1 class="text-3xl leading-snug font-bold">حسابي</h1>

            <nav aria-label="أقسام الحساب" class="-mx-2 flex flex-wrap gap-1" data-testid="account-sections">
                <a v-for="link in sections" :key="link.id" :href="`#${link.id}`" :class="buttonClass('tertiary')">{{ link.label }}</a>
            </nav>

            <section id="profile" :class="section" aria-labelledby="profile-heading">
                <h2 id="profile-heading" :class="sectionHeading">الملف الشخصي</h2>
                <Card as="form" @submit.prevent="profile.patch('/account/profile', { preserveScroll: true })">
                    <h3 :class="heading">الاسم</h3>
                    <Notice v-if="noticeOf('profile-updated')" tone="success">{{ noticeOf('profile-updated') }}</Notice>
                    <Field id="name" v-model="profile.name" label="الاسم" :error="profile.errors.name" type="text" autocomplete="name" required />
                    <Button type="submit" :disabled="profile.processing" class="justify-self-start">حفظ</Button>
                </Card>

                <Card as="form" @submit.prevent="currency.patch('/account/currency', { preserveScroll: true })">
                    <h3 :class="heading">العملة</h3>
                    <Notice v-if="noticeOf('currency-updated')" tone="success">{{ noticeOf('currency-updated') }}</Notice>
                    <Field
                        id="currency"
                        label="العملة"
                        hint="تُسعّر الباقات وتُدفع بالدولار الأمريكي. اختر عملة لترى الأسعار بها أيضاً، تقريباً، بجانب الدولار، حين يتوفر لها سعر صرف حديث."
                        :error="currency.errors.currency ? 'اختر عملة من القائمة.' : null"
                    >
                        <template #default="{ control }">
                            <select v-model="currency.currency" v-bind="control">
                                <option value="">الدولار الأمريكي وحده</option>
                                <option v-for="shown in currencies" :key="shown.code" :value="shown.code">{{ shown.ar }} ({{ shown.code }})</option>
                            </select>
                        </template>
                    </Field>
                    <Button type="submit" :disabled="currency.processing" class="justify-self-start">حفظ</Button>
                </Card>
            </section>

            <section id="security" :class="section" aria-labelledby="security-heading">
                <h2 id="security-heading" :class="sectionHeading">الأمان</h2>
                <Card
                    as="form"
                    @submit.prevent="email.patch('/account/email', { preserveScroll: true, onFinish: () => email.reset('current_password') })"
                >
                    <h3 :class="heading">البريد الإلكتروني</h3>
                    <Notice v-if="noticeOf('email-updated')" tone="success">{{ noticeOf('email-updated') }}</Notice>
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
                    <h3 :class="heading">كلمة المرور</h3>
                    <Notice v-if="noticeOf('password-updated')" tone="success">{{ noticeOf('password-updated') }}</Notice>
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
                    <h3 :class="heading">الأجهزة الأخرى</h3>
                    <Notice v-if="noticeOf('other-sessions-ended')" tone="success">{{ noticeOf('other-sessions-ended') }}</Notice>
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
            </section>

            <section v-if="customer !== null" id="packages" :class="section" aria-labelledby="packages-heading">
                <h2 id="packages-heading" :class="sectionHeading">الباقات والمدفوعات</h2>
                <Card>
                    <p>باقة كل دعوة، ما تشمله ومدتها وطلبها، في تبويب «الباقة» منها.</p>
                    <ul v-if="invitations.length" class="grid" data-testid="account-packages">
                        <li v-for="invitation in invitations" :key="invitation.slug">
                            <a
                                :href="`/dashboard/invitations/${invitation.slug}/package`"
                                class="inline-flex min-h-11 items-center rounded-lg text-ui-primary underline underline-offset-4 wrap-anywhere focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                                >باقة دعوة {{ invitation.names.join(' و') }}</a
                            >
                        </li>
                    </ul>
                    <p v-else class="text-sm text-ui-muted">لا دعوات في حسابك بعد.</p>
                </Card>
            </section>

            <section v-if="can_delete" id="danger" :class="[section, 'mt-6 border-t border-ui-divider pt-8']" aria-labelledby="danger-heading">
                <h2 id="danger-heading" :class="[sectionHeading, 'text-ui-danger']">منطقة الخطر</h2>
                <Card
                    as="form"
                    danger
                    @submit.prevent="deletion.delete('/account', { preserveScroll: true, onFinish: () => deletion.reset('password') })"
                >
                    <h3 :class="[heading, 'text-ui-danger']">حذف الحساب</h3>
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
            </section>
        </main>
    </PlatformLayout>
</template>

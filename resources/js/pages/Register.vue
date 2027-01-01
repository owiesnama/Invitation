<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';

const form = useForm({
    name: '',
    email: '',
    password: '',
    password_confirmation: '',
});

function register() {
    form.post('/register', { onFinish: () => form.reset('password', 'password_confirmation') });
}

const link =
    'inline-flex min-h-11 items-center rounded-lg px-1 text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <PlatformLayout title="إنشاء حساب">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[6vh] pb-12 text-center">
            <h1 class="text-3xl leading-snug font-bold">إنشاء حساب</h1>
            <p class="text-sm text-ui-muted">حساب واحد لدعواتك ورسائل ضيوفك</p>

            <Card as="form" class="mt-5 text-start" @submit.prevent="register">
                <Field id="name" v-model="form.name" label="الاسم" :error="form.errors.name" type="text" autocomplete="name" required autofocus />
                <Field
                    id="email"
                    v-model="form.email"
                    label="البريد الإلكتروني"
                    :error="form.errors.email"
                    type="email"
                    dir="ltr"
                    autocomplete="email"
                    required
                />
                <Field
                    id="password"
                    v-model="form.password"
                    label="كلمة المرور"
                    :error="form.errors.password"
                    type="password"
                    dir="ltr"
                    autocomplete="new-password"
                    minlength="8"
                    required
                />
                <Field
                    id="password_confirmation"
                    v-model="form.password_confirmation"
                    label="تأكيد كلمة المرور"
                    type="password"
                    dir="ltr"
                    autocomplete="new-password"
                    required
                />

                <p id="register-terms" class="text-sm text-ui-muted">
                    بإنشاء الحساب توافق على
                    <a href="/terms" target="_blank" rel="noopener" :class="link" data-testid="terms-link">شروط الاستخدام<span class="sr-only"> (تفتح في نافذة جديدة)</span></a>
                    و<a href="/privacy" target="_blank" rel="noopener" :class="link" data-testid="privacy-link">سياسة الخصوصية<span class="sr-only"> (تفتح في نافذة جديدة)</span></a>.
                </p>

                <Button type="submit" :disabled="form.processing" aria-describedby="register-terms">إنشاء الحساب</Button>
            </Card>

            <p class="mt-3 text-sm text-ui-muted">
                لديك حساب؟
                <Link href="/login" :class="link">سجّل الدخول</Link>
            </p>
        </main>
    </PlatformLayout>
</template>

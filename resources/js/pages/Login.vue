<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';
import Notice from '@/platform/Notice.vue';

defineProps<{ registration_open: boolean; status: string | null }>();

const form = useForm({
    email: '',
    password: '',
    remember: false,
});

function signIn() {
    form.post('/login', { onFinish: () => form.reset('password') });
}

const link =
    'inline-flex min-h-11 items-center rounded-lg px-1 text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <PlatformLayout title="تسجيل الدخول">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[8vh] pb-12 text-center">
            <h1 class="text-3xl leading-snug font-bold">تسجيل الدخول</h1>
            <p class="text-sm text-ui-muted">لوحة التحكم بدعواتك ورسائل ضيوفك</p>

            <Notice v-if="status === 'password-reset'" tone="success" class="mt-4">تغيّرت كلمة المرور. سجّل الدخول بكلمة المرور الجديدة.</Notice>

            <Card as="form" class="mt-5 text-start" @submit.prevent="signIn">
                <Field
                    id="email"
                    v-model="form.email"
                    label="البريد الإلكتروني"
                    :error="form.errors.email"
                    type="email"
                    dir="ltr"
                    autocomplete="username"
                    required
                    autofocus
                />
                <Field
                    id="password"
                    v-model="form.password"
                    label="كلمة المرور"
                    :error="form.errors.password"
                    type="password"
                    dir="ltr"
                    autocomplete="current-password"
                    required
                />

                <label class="flex min-h-11 items-center gap-2 text-sm">
                    <input
                        v-model="form.remember"
                        type="checkbox"
                        class="size-5 accent-ui-primary focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                    />
                    تذكّرني على هذا الجهاز
                </label>

                <Link href="/forgot-password" :class="[link, '-mt-2 justify-self-start text-sm']">نسيت كلمة المرور؟</Link>

                <Button type="submit" :disabled="form.processing">دخول</Button>
            </Card>

            <p v-if="registration_open" class="mt-3 text-sm text-ui-muted">
                ليس لديك حساب؟
                <Link href="/register" :class="link">أنشئ حساباً</Link>
            </p>
        </main>
    </PlatformLayout>
</template>

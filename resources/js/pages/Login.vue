<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';

defineProps<{ registration_open: boolean; status: string | null }>();

const form = useForm({
    email: '',
    password: '',
    remember: false,
});

function signIn() {
    form.post('/login', { onFinish: () => form.reset('password') });
}
</script>

<template>
    <AdminLayout title="تسجيل الدخول">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[12vh] pb-12 text-center">
            <h1 class="font-display-ar text-5xl leading-snug text-gold">تسجيل الدخول</h1>
            <p class="text-sm text-muted">لوحة التحكم بدعواتك ورسائل ضيوفك</p>

            <p v-if="status === 'password-reset'" class="mt-4 rounded-xl border border-line bg-card p-3 text-sm text-gold" role="status">
                تغيّرت كلمة المرور. سجّل الدخول بكلمة المرور الجديدة.
            </p>

            <form class="mt-5 grid gap-3.5 rounded-xl border border-line bg-card p-6 text-start" @submit.prevent="signIn">
                <label class="grid gap-1 text-sm text-muted" for="email">
                    البريد الإلكتروني
                    <input
                        id="email"
                        v-model="form.email"
                        type="email"
                        dir="ltr"
                        autocomplete="username"
                        required
                        autofocus
                        class="w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light"
                    />
                </label>
                <p v-if="form.errors.email" class="-mt-2 text-sm text-rose" role="alert">{{ form.errors.email }}</p>

                <label class="grid gap-1 text-sm text-muted" for="password">
                    كلمة المرور
                    <input
                        id="password"
                        v-model="form.password"
                        type="password"
                        dir="ltr"
                        autocomplete="current-password"
                        required
                        class="w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light"
                    />
                </label>
                <p v-if="form.errors.password" class="-mt-2 text-sm text-rose" role="alert">{{ form.errors.password }}</p>

                <label class="flex items-center gap-2 text-sm text-muted">
                    <input v-model="form.remember" type="checkbox" class="size-4 accent-gold" />
                    تذكّرني على هذا الجهاز
                </label>

                <Link href="/forgot-password" class="-mt-1 text-sm text-gold underline underline-offset-4">نسيت كلمة المرور؟</Link>

                <button
                    type="submit"
                    :disabled="form.processing"
                    class="cursor-pointer rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50"
                >
                    دخول
                </button>
            </form>

            <p v-if="registration_open" class="mt-3 text-sm text-muted">
                ليس لديك حساب؟
                <Link href="/register" class="text-gold underline underline-offset-4">أنشئ حساباً</Link>
            </p>
        </main>
    </AdminLayout>
</template>

<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';

const form = useForm({
    name: '',
    email: '',
    password: '',
    password_confirmation: '',
});

function register() {
    form.post('/register', { onFinish: () => form.reset('password', 'password_confirmation') });
}

const field =
    'w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light';
</script>

<template>
    <AdminLayout title="إنشاء حساب">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[10vh] pb-12 text-center">
            <h1 class="font-display-ar text-5xl leading-snug text-gold">إنشاء حساب</h1>
            <p class="text-sm text-muted">حساب واحد لدعواتك ورسائل ضيوفك</p>

            <form class="mt-5 grid gap-3.5 rounded-xl border border-line bg-card p-6 text-start" @submit.prevent="register">
                <label class="grid gap-1 text-sm text-muted" for="name">
                    الاسم
                    <input id="name" v-model="form.name" type="text" autocomplete="name" required autofocus :class="field" />
                </label>
                <p v-if="form.errors.name" class="-mt-2 text-sm text-rose" role="alert">{{ form.errors.name }}</p>

                <label class="grid gap-1 text-sm text-muted" for="email">
                    البريد الإلكتروني
                    <input id="email" v-model="form.email" type="email" dir="ltr" autocomplete="email" required :class="field" />
                </label>
                <p v-if="form.errors.email" class="-mt-2 text-sm text-rose" role="alert">{{ form.errors.email }}</p>

                <label class="grid gap-1 text-sm text-muted" for="password">
                    كلمة المرور
                    <input
                        id="password"
                        v-model="form.password"
                        type="password"
                        dir="ltr"
                        autocomplete="new-password"
                        minlength="8"
                        required
                        :class="field"
                    />
                </label>
                <p v-if="form.errors.password" class="-mt-2 text-sm text-rose" role="alert">{{ form.errors.password }}</p>

                <label class="grid gap-1 text-sm text-muted" for="password_confirmation">
                    تأكيد كلمة المرور
                    <input
                        id="password_confirmation"
                        v-model="form.password_confirmation"
                        type="password"
                        dir="ltr"
                        autocomplete="new-password"
                        required
                        :class="field"
                    />
                </label>

                <button
                    type="submit"
                    :disabled="form.processing"
                    class="cursor-pointer rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50"
                >
                    إنشاء الحساب
                </button>
            </form>

            <p class="mt-3 text-sm text-muted">
                لديك حساب؟
                <Link href="/login" class="text-gold underline underline-offset-4">سجّل الدخول</Link>
            </p>
        </main>
    </AdminLayout>
</template>

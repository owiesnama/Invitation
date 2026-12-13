<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';

defineProps<{ status: string | null }>();

const form = useForm({ email: '' });
</script>

<template>
    <AdminLayout title="نسيت كلمة المرور">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[12vh] pb-12 text-center">
            <h1 class="font-display-ar text-4xl leading-snug text-gold">نسيت كلمة المرور</h1>
            <p class="text-sm text-muted">اكتب بريدك الإلكتروني وسنرسل إليه رابطاً لاختيار كلمة مرور جديدة.</p>

            <p v-if="status === 'reset-link-sent'" class="mt-4 rounded-xl border border-line bg-card p-3 text-sm text-gold" role="status">
                إن كان لهذا البريد حساب، فقد أرسلنا إليه الرابط.
            </p>

            <form class="mt-5 grid gap-3.5 rounded-xl border border-line bg-card p-6 text-start" @submit.prevent="form.post('/forgot-password')">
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

                <button
                    type="submit"
                    :disabled="form.processing"
                    class="cursor-pointer rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50"
                >
                    أرسل الرابط
                </button>
            </form>

            <Link href="/login" class="mt-3 text-sm text-gold underline underline-offset-4">العودة لتسجيل الدخول</Link>
        </main>
    </AdminLayout>
</template>

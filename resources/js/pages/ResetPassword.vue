<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';

const props = defineProps<{ token: string; email: string }>();

const form = useForm({
    token: props.token,
    email: props.email,
    password: '',
    password_confirmation: '',
});

function reset() {
    form.post('/reset-password', { onFinish: () => form.reset('password', 'password_confirmation') });
}

const field =
    'w-full rounded-md border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light';
</script>

<template>
    <AdminLayout title="كلمة مرور جديدة">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[12vh] pb-12 text-center">
            <h1 class="font-display-ar text-4xl leading-snug text-gold">كلمة مرور جديدة</h1>
            <p class="text-sm text-muted">بعد حفظها، يُسجَّل خروج حسابك من كل الأجهزة.</p>

            <form class="mt-5 grid gap-3.5 rounded-xl border border-line bg-card p-6 text-start" @submit.prevent="reset">
                <label class="grid gap-1 text-sm text-muted" for="email">
                    البريد الإلكتروني
                    <input id="email" :value="form.email" type="email" dir="ltr" autocomplete="username" readonly :class="[field, 'text-muted']" />
                </label>
                <p v-if="form.errors.email" class="-mt-2 text-sm text-rose" role="alert">{{ form.errors.email }}</p>

                <label class="grid gap-1 text-sm text-muted" for="password">
                    كلمة المرور الجديدة
                    <input
                        id="password"
                        v-model="form.password"
                        type="password"
                        dir="ltr"
                        autocomplete="new-password"
                        minlength="8"
                        required
                        autofocus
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
                    حفظ كلمة المرور
                </button>
            </form>
        </main>
    </AdminLayout>
</template>

<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import AdminLayout from '@/layouts/AdminLayout.vue';

const props = defineProps<{ email: string; status: string | null }>();

const form = useForm({});

const message = computed(() => {
    if (props.status === 'verification-sent') return 'أرسلنا رابطاً جديداً إلى بريدك.';
    if (props.status === 'verification-invalid') return 'انتهت صلاحية الرابط أو لم يعد صالحاً. اطلب رابطاً جديداً.';
    return null;
});

const button =
    'cursor-pointer rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
</script>

<template>
    <AdminLayout title="تأكيد البريد الإلكتروني">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[12vh] pb-12 text-center">
            <h1 class="font-display-ar text-4xl leading-snug text-gold">تأكيد البريد الإلكتروني</h1>

            <div class="mt-5 grid gap-4 rounded-xl border border-line bg-card p-6">
                <p class="text-ink">
                    أرسلنا رابط التأكيد إلى
                    <bdi dir="ltr" class="font-medium">{{ email }}</bdi>.
                    افتحه لتصل إلى لوحة التحكم.
                </p>
                <p v-if="message" class="text-sm text-gold" role="status">{{ message }}</p>

                <form @submit.prevent="form.post('/verify-email')">
                    <button type="submit" :disabled="form.processing" :class="button">أرسل رابطاً جديداً</button>
                </form>
            </div>

            <p class="mt-3 text-sm text-muted">
                كتبت البريد خطأً؟
                <Link href="/account" class="text-gold underline underline-offset-4">صحّحه من حسابك</Link>
            </p>

            <Link href="/session" method="delete" as="button" class="mt-1 cursor-pointer text-sm text-muted underline underline-offset-4">
                خروج
            </Link>
        </main>
    </AdminLayout>
</template>

<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';
import Notice from '@/platform/Notice.vue';

defineProps<{ status: string | null }>();

const form = useForm({ email: '' });
</script>

<template>
    <PlatformLayout title="نسيت كلمة المرور">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[8vh] pb-12 text-center">
            <h1 class="text-3xl leading-snug font-bold">نسيت كلمة المرور</h1>
            <p class="text-sm text-ui-muted">اكتب بريدك الإلكتروني وسنرسل إليه رابطاً لاختيار كلمة مرور جديدة.</p>

            <Notice v-if="status === 'reset-link-sent'" tone="success" class="mt-4">إن كان لهذا البريد حساب، فقد أرسلنا إليه الرابط.</Notice>

            <Card as="form" class="mt-5 text-start" @submit.prevent="form.post('/forgot-password')">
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

                <Button type="submit" :disabled="form.processing">أرسل الرابط</Button>
            </Card>

            <Link
                href="/login"
                class="mt-3 inline-flex min-h-11 items-center justify-self-center rounded-lg px-1 text-sm text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
            >
                العودة لتسجيل الدخول
            </Link>
        </main>
    </PlatformLayout>
</template>

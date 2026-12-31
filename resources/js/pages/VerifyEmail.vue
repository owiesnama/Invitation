<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';

const props = defineProps<{ email: string; status: string | null }>();

const form = useForm({});

const message = computed(() => {
    if (props.status === 'verification-sent') return { tone: 'success' as const, text: 'أرسلنا رابطاً جديداً إلى بريدك.' };
    if (props.status === 'verification-invalid') return { tone: 'warning' as const, text: 'انتهت صلاحية الرابط أو لم يعد صالحاً. اطلب رابطاً جديداً.' };
    return null;
});

const link =
    'inline-flex min-h-11 items-center rounded-lg px-1 text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <PlatformLayout title="تأكيد البريد الإلكتروني">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[8vh] pb-12 text-center">
            <h1 class="text-3xl leading-snug font-bold">تأكيد البريد الإلكتروني</h1>

            <Card class="mt-5">
                <p>
                    أرسلنا رابط التأكيد إلى
                    <bdi dir="ltr" class="font-medium">{{ email }}</bdi>.
                    افتحه لتصل إلى لوحة التحكم.
                </p>
                <Notice v-if="message" :tone="message.tone">{{ message.text }}</Notice>

                <form @submit.prevent="form.post('/verify-email')">
                    <Button type="submit" :disabled="form.processing">أرسل رابطاً جديداً</Button>
                </form>
            </Card>

            <p class="mt-3 text-sm text-ui-muted">
                كتبت البريد خطأً؟
                <Link href="/account" :class="link">صحّحه من حسابك</Link>
            </p>

            <Button href="/session" method="delete" as="button" variant="tertiary" class="justify-self-center text-sm">خروج</Button>
        </main>
    </PlatformLayout>
</template>

<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';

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
</script>

<template>
    <PlatformLayout title="كلمة مرور جديدة">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[8vh] pb-12 text-center">
            <h1 class="text-3xl leading-snug font-bold">كلمة مرور جديدة</h1>
            <p class="text-sm text-ui-muted">بعد حفظها، يُسجَّل خروج حسابك من كل الأجهزة.</p>

            <Card as="form" class="mt-5 text-start" @submit.prevent="reset">
                <Field
                    id="email"
                    :model-value="form.email"
                    label="البريد الإلكتروني"
                    :error="form.errors.email"
                    type="email"
                    dir="ltr"
                    autocomplete="username"
                    readonly
                />
                <Field
                    id="password"
                    v-model="form.password"
                    label="كلمة المرور الجديدة"
                    :error="form.errors.password"
                    type="password"
                    dir="ltr"
                    autocomplete="new-password"
                    minlength="8"
                    required
                    autofocus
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

                <Button type="submit" :disabled="form.processing">حفظ كلمة المرور</Button>
            </Card>
        </main>
    </PlatformLayout>
</template>

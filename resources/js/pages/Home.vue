<script setup lang="ts">
import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import Wordmark from '@/platform/Wordmark.vue';

defineProps<{ signed_in: boolean }>();
</script>

<template>
    <PlatformLayout title="الرئيسية" plain>
        <main class="mx-auto grid max-w-md justify-items-center gap-3 px-4 pt-[18vh] pb-12 text-center">
            <h1><Wordmark size="hero" latin /></h1>
            <p class="text-ui-muted">دعوات زفاف إلكترونية بالعربية والإنجليزية، يشاركها العروسان برابط واحد.</p>

            <Button v-if="signed_in" class="mt-4" href="/dashboard">لوحة التحكم</Button>
            <Button v-else class="mt-4" href="/login">تسجيل الدخول</Button>
        </main>
    </PlatformLayout>
</template>

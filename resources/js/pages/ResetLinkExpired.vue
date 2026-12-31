<script setup lang="ts">
import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
</script>

<template>
    <PlatformLayout title="انتهت صلاحية الرابط">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[8vh] pb-12 text-center">
            <h1 class="text-3xl leading-snug font-bold">انتهت صلاحية الرابط</h1>
            <p class="mt-3">يعمل رابط إعادة التعيين مرة واحدة خلال ساعة من إرساله. اطلب رابطاً جديداً.</p>
            <Button href="/forgot-password" class="mt-5 justify-self-center">اطلب رابطاً جديداً</Button>
        </main>
    </PlatformLayout>
</template>

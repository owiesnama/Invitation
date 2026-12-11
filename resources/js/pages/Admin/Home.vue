<script setup lang="ts">
import AdminLayout from '@/layouts/AdminLayout.vue';

defineProps<{ name: string }>();
</script>

<template>
    <AdminLayout title="الإدارة">
        <main class="mx-auto grid max-w-md justify-items-center gap-3 px-4 pt-[18vh] pb-12 text-center">
            <h1 class="font-display-ar text-4xl leading-snug text-gold">الإدارة</h1>
            <p class="text-muted">أهلاً {{ name }}. أدوات الإدارة قادمة في مرحلة لاحقة.</p>
        </main>
    </AdminLayout>
</template>

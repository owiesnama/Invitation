<script setup lang="ts">
import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Button from '@/platform/Button.vue';
import EmptyState from '@/platform/EmptyState.vue';

defineProps<{ name: string }>();
</script>

<template>
    <PlatformLayout title="الإدارة">
        <template #nav>
            <Button variant="secondary" href="/session" method="delete" as="button">خروج</Button>
        </template>

        <main class="mx-auto grid max-w-3xl gap-3 px-4 pt-5 pb-16">
            <h1 class="text-3xl leading-snug font-bold">الإدارة</h1>
            <EmptyState :title="`أهلاً ${name}`">أدوات الإدارة قادمة في مرحلة لاحقة.</EmptyState>
        </main>
    </PlatformLayout>
</template>

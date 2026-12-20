<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';

defineProps<{ name: string }>();

const button =
    'rounded-full border border-line bg-card px-4 py-1.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <AdminLayout title="الإدارة">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <h1 class="font-display-ar text-3xl leading-snug text-gold">الإدارة</h1>
                <Link :class="[button, 'text-gold']" href="/session" method="delete" as="button">خروج</Link>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-3 px-4 pt-5 pb-16">
            <p class="rounded-xl border border-line bg-card p-6 text-center text-muted">
                أهلاً {{ name }}. أدوات الإدارة قادمة في مرحلة لاحقة.
            </p>
        </main>
    </AdminLayout>
</template>

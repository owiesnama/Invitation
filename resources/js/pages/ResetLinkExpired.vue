<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';
</script>

<template>
    <AdminLayout title="انتهت صلاحية الرابط">
        <main class="mx-auto grid max-w-sm gap-1.5 px-4 pt-[12vh] pb-12 text-center">
            <h1 class="font-display-ar text-4xl leading-snug text-gold">انتهت صلاحية الرابط</h1>
            <p class="mt-3 text-ink">يعمل رابط إعادة التعيين مرة واحدة خلال ساعة من إرساله. اطلب رابطاً جديداً.</p>
            <Link
                href="/forgot-password"
                class="mx-auto mt-5 rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
            >
                اطلب رابطاً جديداً
            </Link>
        </main>
    </AdminLayout>
</template>

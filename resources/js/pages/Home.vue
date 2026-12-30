<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';

defineProps<{ signed_in: boolean }>();

const button =
    'rounded-full border border-gold bg-gold px-6 py-2.5 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <AdminLayout title="الرئيسية">
        <main class="mx-auto grid max-w-md justify-items-center gap-3 px-4 pt-[18vh] pb-12 text-center">
            <h1 class="grid justify-items-center gap-1">
                <span class="font-display-ar text-5xl leading-snug text-gold">مرحب</span>
                <span class="text-sm tracking-[0.3em] text-muted uppercase" lang="en" dir="ltr">Marhab</span>
            </h1>
            <p class="text-muted">دعوات زفاف إلكترونية بالعربية والإنجليزية، يشاركها العروسان برابط واحد.</p>

            <Link v-if="signed_in" :class="[button, 'mt-4']" href="/dashboard">لوحة التحكم</Link>
            <Link v-else :class="[button, 'mt-4']" href="/login">تسجيل الدخول</Link>
        </main>
    </AdminLayout>
</template>

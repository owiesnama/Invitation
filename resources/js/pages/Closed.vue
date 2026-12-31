<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

import type { Bilingual } from '@/types';

/* What guests find at an invitation once its lifetime is over: whose it was, and that it has ended. The platform
   writes it, not the invitation's theme, so it is in the platform's look. */
defineProps<{
    groom: Bilingual;
    bride: Bilingual;
}>();
</script>

<template>
    <Head>
        <title>دعوة زفاف {{ groom.ar }} و{{ bride.ar }}</title>
    </Head>

    <div class="flex min-h-screen items-center justify-center bg-ui-surface px-6 py-16 font-ui text-ui-text">
        <main class="grid max-w-md gap-8 text-center" data-testid="closed">
            <section class="grid gap-3" lang="ar" dir="rtl">
                <h1 class="text-3xl leading-relaxed font-bold text-ui-primary">{{ groom.ar }} و{{ bride.ar }}</h1>
                <p class="text-ui-muted">انتهت هذه الدعوة. شكراً لكل من شاركنا فرحتنا.</p>
            </section>
            <section class="grid gap-3 border-t border-ui-divider pt-8" lang="en" dir="ltr">
                <p class="text-xl font-bold text-ui-primary">{{ groom.en }} &amp; {{ bride.en }}</p>
                <p class="text-ui-muted">This invitation has ended. Thank you to everyone who shared our joy.</p>
            </section>
        </main>
    </div>
</template>

<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

import type { Bilingual } from '@/types';

/* What guests find at an invitation once its lifetime is over: whose it was, and that it has ended. */
defineProps<{
    groom: Bilingual;
    bride: Bilingual;
}>();
</script>

<template>
    <Head>
        <title>دعوة زفاف {{ groom.ar }} و{{ bride.ar }}</title>
    </Head>

    <div class="flex min-h-screen items-center justify-center bg-paper px-6 py-16 font-sans text-ink">
        <main class="grid max-w-md gap-8 text-center" data-testid="closed">
            <section class="grid gap-3" lang="ar" dir="rtl">
                <h1 class="font-display-ar text-3xl leading-relaxed text-gold">{{ groom.ar }} و{{ bride.ar }}</h1>
                <p class="text-muted">انتهت هذه الدعوة. شكراً لكل من شاركنا فرحتنا.</p>
            </section>
            <section class="grid gap-3 border-t border-line pt-8" lang="en" dir="ltr">
                <p class="text-xl text-gold">{{ groom.en }} &amp; {{ bride.en }}</p>
                <p class="text-muted">This invitation has ended. Thank you to everyone who shared our joy.</p>
            </section>
        </main>
    </div>
</template>

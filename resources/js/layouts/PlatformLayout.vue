<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { onMounted } from 'vue';

import Wordmark from '@/platform/Wordmark.vue';

/* The platform's frame: its colours, typeface and language around a page, with a header holding the wordmark and,
   in the `nav` slot, the page's own links. `plain` leaves the header out, for a page whose title is the wordmark.
   `bare` gives only the title and language, to the dashboard's pages, which still draw their own header in the
   page's default colours and type until they move to the platform's look. */
withDefaults(defineProps<{ title: string; bare?: boolean; plain?: boolean }>(), { bare: false, plain: false });

onMounted(() => {
    document.documentElement.lang = 'ar';
    document.documentElement.dir = 'rtl';
});
</script>

<template>
    <Head>
        <title>{{ title }} · لوحة التحكم</title>
    </Head>

    <div v-if="bare" class="min-h-screen text-base leading-relaxed">
        <slot />
    </div>
    <div v-else class="min-h-screen bg-ui-surface font-ui text-base leading-relaxed text-ui-text">
        <header v-if="!plain" class="border-b border-ui-divider bg-ui-raised">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-2 px-4 py-2">
                <Link
                    href="/"
                    class="inline-flex min-h-11 items-center rounded-lg px-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                    aria-label="مرحب، الصفحة الرئيسية"
                >
                    <Wordmark />
                </Link>
                <nav v-if="$slots.nav" class="flex flex-wrap items-center gap-2" aria-label="الحساب">
                    <slot name="nav" />
                </nav>
            </div>
        </header>
        <slot />
    </div>
</template>

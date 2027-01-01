<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { computed, onMounted } from 'vue';

import Button from '@/platform/Button.vue';
import Wordmark from '@/platform/Wordmark.vue';

/* The platform's frame: its colours, typeface and language around a page, with a header holding the wordmark. Given
   the `customer`, the header is the dashboard's: their name, their invitations, their account and signing out;
   otherwise the `nav` slot holds the page's own links. `plain` leaves the header out, for a page whose title is the
   wordmark. `wide` gives the header the builder's width. */
const props = withDefaults(defineProps<{ title: string; customer?: string; plain?: boolean; wide?: boolean }>(), {
    customer: undefined,
    plain: false,
    wide: false,
});

const page = usePage();
const onList = computed(() => page.url === '/dashboard' || page.url.startsWith('/dashboard?'));
const onAccount = computed(() => page.url === '/account' || page.url.startsWith('/account?') || page.url.startsWith('/account#'));
const width = computed(() => (props.wide ? 'max-w-6xl' : 'max-w-3xl'));

onMounted(() => {
    document.documentElement.lang = 'ar';
    document.documentElement.dir = 'rtl';
});
</script>

<template>
    <Head>
        <title>{{ title }} · لوحة التحكم</title>
    </Head>

    <div class="min-h-screen bg-ui-surface font-ui text-base leading-relaxed text-ui-text">
        <header v-if="!plain" class="border-b border-ui-divider bg-ui-raised">
            <div :class="['mx-auto flex flex-wrap items-center justify-between gap-x-5 gap-y-2 px-4 py-2', width]">
                <Link
                    href="/"
                    class="inline-flex min-h-11 items-center rounded-lg px-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                    aria-label="مرحب، الصفحة الرئيسية"
                >
                    <Wordmark />
                </Link>
                <nav v-if="customer !== undefined" class="flex min-w-0 flex-wrap items-center gap-x-1 gap-y-1" aria-label="الحساب">
                    <span class="max-w-48 truncate px-2 text-sm text-ui-muted" dir="auto" data-testid="customer">{{ customer }}</span>
                    <Button
                        variant="tertiary"
                        href="/dashboard"
                        class="aria-[current=page]:bg-ui-primary-wash aria-[current=page]:font-bold"
                        :aria-current="onList ? 'page' : undefined"
                        >دعواتي</Button>
                    <Button
                        variant="tertiary"
                        href="/account"
                        class="aria-[current=page]:bg-ui-primary-wash aria-[current=page]:font-bold"
                        :aria-current="onAccount ? 'page' : undefined"
                        >حسابي</Button>
                    <Button variant="secondary" href="/session" method="delete" as="button">خروج</Button>
                </nav>
                <nav v-else-if="$slots.nav" class="flex flex-wrap items-center gap-2" aria-label="الحساب">
                    <slot name="nav" />
                </nav>
            </div>
        </header>
        <slot />
    </div>
</template>

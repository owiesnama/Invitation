<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { watchEffect } from 'vue';

import Button from '@/platform/Button.vue';
import Wordmark from '@/platform/Wordmark.vue';
import type { Lang } from '@/types';

/* The marketing site's frame, in the page's language: the header with the wordmark, the other language and signing in
   or the dashboard, and the footer. The title and the rest of the head are the server's (`laravel::head`). The other
   language is a plain link, a full load, so the server's head and `<html lang dir>` come fresh with it; client-side
   visits between pages set them here. */
const props = defineProps<{
    lang: Lang;
    signedIn: boolean;
    /** The same page in the other language, if it has an address. */
    otherLanguage: string | null;
    /** The section the page is in, marked in the header. */
    current?: 'templates' | 'pricing' | 'help' | 'terms' | 'privacy' | 'refunds';
}>();

watchEffect(() => {
    document.documentElement.lang = props.lang;
    document.documentElement.dir = props.lang === 'ar' ? 'rtl' : 'ltr';
});

const words = {
    ar: {
        skip: 'انتقل إلى المحتوى',
        home: 'مرحب، الصفحة الرئيسية',
        site: 'الموقع',
        templates: 'التصاميم',
        pricing: 'الأسعار',
        help: 'المساعدة',
        footer: 'روابط أخرى',
        contact: 'تواصل معنا',
        terms: 'شروط الاستخدام',
        privacy: 'سياسة الخصوصية',
        refunds: 'سياسة الاسترداد',
        other: 'English',
        otherLang: 'en',
        signIn: 'تسجيل الدخول',
        dashboard: 'لوحة التحكم',
        tagline: 'دعوات إلكترونية للزفاف وكل مناسبة، بالعربية والإنجليزية.',
    },
    en: {
        skip: 'Skip to content',
        home: 'Marhab, home',
        site: 'Site',
        templates: 'Designs',
        pricing: 'Pricing',
        help: 'Help',
        footer: 'More',
        contact: 'Contact us',
        terms: 'Terms of use',
        privacy: 'Privacy policy',
        refunds: 'Refund policy',
        other: 'العربية',
        otherLang: 'ar',
        signIn: 'Sign in',
        dashboard: 'Dashboard',
        tagline: 'Invitations for weddings and every occasion, in Arabic and English.',
    },
};
const home = { ar: '/', en: '/en' };
const templates = { ar: '/templates', en: '/en/templates' };
const pricing = { ar: '/pricing', en: '/en/pricing' };
const help = { ar: '/help', en: '/en/help' };
const footerLinks = [
    { page: 'help', href: help, word: 'help' },
    { page: 'contact', href: { ar: '/help#contact', en: '/en/help#contact' }, word: 'contact' },
    { page: 'terms', href: { ar: '/terms', en: '/en/terms' }, word: 'terms' },
    { page: 'privacy', href: { ar: '/privacy', en: '/en/privacy' }, word: 'privacy' },
    { page: 'refunds', href: { ar: '/refunds', en: '/en/refunds' }, word: 'refunds' },
] as const;
const link =
    'inline-flex min-h-11 items-center rounded-lg px-2 text-ui-primary underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <div :lang="lang" :dir="lang === 'ar' ? 'rtl' : 'ltr'" class="flex min-h-screen flex-col bg-ui-surface font-ui text-base leading-relaxed text-ui-text">
        <a
            href="#main"
            class="sr-only rounded-lg bg-ui-raised text-ui-primary focus:not-sr-only focus:absolute focus:start-4 focus:top-4 focus:z-10 focus:inline-flex focus:min-h-11 focus:items-center focus:px-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
            >{{ words[lang].skip }}</a
        >

        <header class="border-b border-ui-divider bg-ui-raised">
            <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2">
                <Link
                    :href="home[lang]"
                    class="inline-flex min-h-11 items-center rounded-lg px-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                    :aria-label="words[lang].home"
                >
                    <Wordmark />
                </Link>
                <nav class="flex flex-wrap items-center gap-x-1 gap-y-1" :aria-label="words[lang].site">
                    <Link
                        :href="templates[lang]"
                        :class="[link, current === 'templates' && 'font-bold underline decoration-2']"
                        :aria-current="current === 'templates' ? 'page' : undefined"
                        >{{ words[lang].templates }}</Link
                    >
                    <Link
                        :href="pricing[lang]"
                        :class="[link, current === 'pricing' && 'font-bold underline decoration-2']"
                        :aria-current="current === 'pricing' ? 'page' : undefined"
                        >{{ words[lang].pricing }}</Link
                    >
                    <Link
                        :href="help[lang]"
                        :class="[link, current === 'help' && 'font-bold underline decoration-2']"
                        :aria-current="current === 'help' ? 'page' : undefined"
                        >{{ words[lang].help }}</Link
                    >
                    <a v-if="otherLanguage" :href="otherLanguage" :hreflang="words[lang].otherLang" :lang="words[lang].otherLang" :class="link">{{
                        words[lang].other
                    }}</a>
                    <Button v-if="signedIn" variant="secondary" href="/dashboard" hreflang="ar">{{ words[lang].dashboard }}</Button>
                    <Button v-else variant="secondary" href="/login" hreflang="ar">{{ words[lang].signIn }}</Button>
                </nav>
            </div>
        </header>

        <main id="main" class="flex-1">
            <slot />
        </main>

        <footer class="border-t border-ui-divider bg-ui-raised">
            <div class="mx-auto grid max-w-6xl gap-4 px-4 py-6 text-sm text-ui-muted">
                <p class="flex flex-wrap items-center gap-x-3 gap-y-1">
                    <Wordmark />
                    <span>{{ words[lang].tagline }}</span>
                </p>
                <nav :aria-label="words[lang].footer">
                    <ul class="flex flex-wrap gap-x-4 gap-y-1" data-testid="footer-links">
                        <li v-for="item in footerLinks" :key="item.page">
                            <Link
                                :href="item.href[lang]"
                                :class="[link, current === item.page && 'font-bold underline decoration-2']"
                                :aria-current="current === item.page ? 'page' : undefined"
                                >{{ words[lang][item.word] }}</Link
                            >
                        </li>
                    </ul>
                </nav>
                <a
                    v-if="otherLanguage"
                    :href="otherLanguage"
                    :hreflang="words[lang].otherLang"
                    :lang="words[lang].otherLang"
                    :class="[link, 'justify-self-start']"
                    >{{ words[lang].other }}</a
                >
            </div>
        </footer>
    </div>
</template>

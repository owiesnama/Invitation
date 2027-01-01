<script setup lang="ts">
import { computed } from 'vue';

import MarketingLayout from '@/layouts/MarketingLayout.vue';
import Faq from '@/pages/Marketing/Faq.vue';
import { questions, type FaqFacts } from '@/pages/Marketing/faq';
import { buttonClass } from '@/platform/button';
import type { Lang } from '@/types';

/* The FAQ, written from what the platform does, and how to reach it: WhatsApp and email, each shown only while its
   setting is. There is no contact form. */
const props = defineProps<{
    lang: Lang;
    visitor: 'guest' | 'customer' | 'administrator';
    /** Signed out while sign-up is closed: told about the closed beta, and the contact asks to join. */
    asks_to_join: boolean;
    start: string;
    other_language: string;
    contact: { whatsapp: string | null; email_link: string | null; email: string | null };
    facts: FaqFacts;
}>();

const words = {
    ar: {
        title: 'المساعدة',
        lead: 'أجوبة عن دعوات مرحب، وكيف تتواصلان معنا.',
        beta: 'مرحب في مرحلة تجريبية: نفتح الحسابات بدعوة.',
        faq: 'الأسئلة الشائعة',
        contact: 'تواصل معنا',
        channel: { both: 'على واتساب أو بالبريد', whatsapp: 'على واتساب', email: 'بالبريد' },
        contactText: (by: string) => `لسؤال لم تجدا جوابه هنا، أو لطلب باقة أو استرداد، راسلانا ${by}.`,
        joinText: (by: string) => `مرحب في مرحلة تجريبية، ونفتح الحسابات بدعوة. لطلب الانضمام أو لأي سؤال، راسلنا ${by}.`,
        noForm: (by: string) => `لا نموذج تواصل في الموقع: تصلنا رسالتك ${by} مباشرة.`,
        whatsapp: 'راسلنا على واتساب',
        newTab: '(يفتح في نافذة جديدة)',
        email: 'راسلنا بالبريد',
        emailIs: 'أو على البريد:',
        soon: 'سنضيف وسيلة التواصل قريباً.',
        start: { free: 'ابدأ مجاناً', customer: 'أنشئ دعوة', administrator: 'لوحة التحكم' },
    },
    en: {
        title: 'Help',
        lead: 'Answers about Marhab’s invitations, and how to reach us.',
        beta: 'Marhab is in a closed beta: accounts are opened by invitation.',
        faq: 'Frequently asked questions',
        contact: 'Contact us',
        channel: { both: 'on WhatsApp or by email', whatsapp: 'on WhatsApp', email: 'by email' },
        contactText: (by: string) => `For a question not answered here, or to ask for a package or a refund, message us ${by}.`,
        joinText: (by: string) => `Marhab is in a closed beta, and accounts are opened by invitation. To ask to join, or for anything else, message us ${by}.`,
        noForm: (by: string) => `There is no contact form on the site: your message reaches us directly ${by}.`,
        whatsapp: 'Message us on WhatsApp',
        newTab: '(opens in a new tab)',
        email: 'Email us',
        emailIs: 'Or write to:',
        soon: 'Contact details are coming soon.',
        start: { free: 'Start free', customer: 'Create an invitation', administrator: 'Dashboard' },
    },
};

const t = computed(() => words[props.lang]);
const faq = computed(() => questions(props.lang, props.facts, '#contact'));
// Only the channels that are set are named.
const by = computed(() =>
    props.contact.whatsapp && props.contact.email_link
        ? t.value.channel.both
        : props.contact.whatsapp
          ? t.value.channel.whatsapp
          : t.value.channel.email,
);
const hasContact = computed(() => props.contact.whatsapp !== null || props.contact.email_link !== null);
const callToAction = computed(() => (props.visitor === 'guest' ? t.value.start.free : t.value.start[props.visitor]));
</script>

<template>
    <MarketingLayout :lang="lang" :signed-in="visitor !== 'guest'" :other-language="other_language" current="help">
        <div class="mx-auto grid max-w-3xl grid-cols-1 gap-10 px-4 pt-12 pb-16">
            <header class="grid gap-3">
                <h1 class="text-3xl leading-snug font-bold sm:text-4xl">{{ t.title }}</h1>
                <p class="text-lg text-ui-muted">{{ t.lead }}</p>
                <p v-if="asks_to_join" class="justify-self-start rounded-full border border-ui-control bg-ui-raised px-4 py-1.5 text-sm font-medium" data-testid="beta">
                    {{ t.beta }}
                </p>
            </header>

            <section aria-labelledby="faq-title" class="grid gap-4">
                <h2 id="faq-title" class="text-2xl font-bold">{{ t.faq }}</h2>
                <Faq :questions="faq" />
            </section>

            <section id="contact" aria-labelledby="contact-title" class="grid scroll-mt-4 gap-4 rounded-xl border-s-4 border-ui-primary bg-ui-primary-wash p-6" data-testid="contact">
                <h2 id="contact-title" class="text-2xl font-bold">{{ t.contact }}</h2>
                <template v-if="hasContact">
                    <p data-testid="contact-text">{{ asks_to_join ? t.joinText(by) : t.contactText(by) }}</p>
                    <div class="flex flex-wrap gap-3">
                        <a
                            v-if="contact.whatsapp"
                            :href="contact.whatsapp"
                            target="_blank"
                            rel="noopener noreferrer"
                            :class="buttonClass('primary')"
                            data-testid="contact-whatsapp"
                            >{{ t.whatsapp }} <span class="sr-only">{{ t.newTab }}</span></a
                        >
                        <a
                            v-if="contact.email_link"
                            :href="contact.email_link"
                            :class="buttonClass(contact.whatsapp ? 'secondary' : 'primary')"
                            data-testid="contact-email"
                            >{{ t.email }}</a
                        >
                    </div>
                    <p v-if="contact.email" class="text-sm">
                        {{ t.emailIs }} <span dir="ltr" class="font-medium wrap-anywhere">{{ contact.email }}</span>
                    </p>
                    <p class="text-sm">{{ t.noForm(by) }}</p>
                </template>
                <p v-else data-testid="contact-soon">{{ t.soon }}</p>
            </section>

            <a v-if="!asks_to_join" :href="start" rel="nofollow" :class="[buttonClass('primary'), 'justify-self-start']" data-testid="start">{{ callToAction }}</a>
        </div>
    </MarketingLayout>
</template>

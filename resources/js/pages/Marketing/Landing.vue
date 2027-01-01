<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import MarketingLayout from '@/layouts/MarketingLayout.vue';
import Faq from '@/pages/Marketing/Faq.vue';
import { LANDING_QUESTIONS, questions, type FaqFacts } from '@/pages/Marketing/faq';
import ThemeCard from '@/pages/Marketing/ThemeCard.vue';
import { buttonClass } from '@/platform/button';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
import Wordmark from '@/platform/Wordmark.vue';
import { features } from '@/packages';
import type { Lang, PackagePrice, ThemeCard as Theme } from '@/types';

const props = defineProps<{
    lang: Lang;
    visitor: 'guest' | 'customer' | 'administrator';
    registration_open: boolean;
    /** Signed out while sign-up is closed: told about the closed beta and asked to join. */
    asks_to_join: boolean;
    /** Where the call to action leads: `/start`, which sends each visitor on. */
    start: string;
    other_language: string | null;
    /** An invitation's address as guests are given it, with made-up names. */
    example_address: string;
    /** How to reach the platform, each link missing while its setting isn't. */
    join: { whatsapp: string | null; email_link: string | null; email: string | null };
    status: string | null;
    /** The first of the library's themes, each opening its demo. */
    themes: Theme[];
    theme_count: number;
    gallery: string;
    /** The packages sold now, cheapest first, priced as the pricing page prices them. */
    packages: PackagePrice[];
    pricing: string;
    /** What the FAQ's first questions answer from. */
    faq: FaqFacts;
}>();

const words = {
    ar: {
        beta: 'مرحب في مرحلة تجريبية: نفتح الحسابات بدعوة.',
        title: 'دعوة زفافكما، برابط واحد',
        lead: 'صمّما دعوة زفاف إلكترونية بالعربية والإنجليزية، وشاركاها مع ضيوفكما على واتساب. يفتحها الضيوف من هواتفهم، ويتركون لكما تهانيهم، ويردّون على الدعوة.',
        start: { join: 'اطلب الانضمام', free: 'ابدأ مجاناً', customer: 'أنشئ دعوة', administrator: 'لوحة التحكم' },
        how: 'كيف يعمل',
        steps: [
            { title: 'اختارا تصميماً', text: 'من مكتبة تصاميم، كلٌّ منها بالعربية والإنجليزية.' },
            { title: 'اكتبا تفاصيلكما', text: 'الأسماء والموعد والقاعة وبرنامج الحفل وكلمة للضيوف، باللغتين، ومعها صورتكما إن أردتما.' },
            { title: 'شاركا رابطاً واحداً', text: 'أرسلا رابط الدعوة على واتساب، فيظهر في المحادثة بصورتها وأسمائكما.' },
        ],
        addressIs: 'رابط دعوتكما مثل:',
        designs: 'تصاميم للاختيار',
        designsText: 'افتحا عرض أي تصميم لتريا الدعوة كما يراها الضيوف، بأسماء وتفاصيل افتراضية.',
        allDesigns: (count: number) => `كل التصاميم (${count})`,
        prices: 'الباقات والأسعار',
        pricesText: 'التصميم والمعاينة مجانيان. وحين تنشران الدعوة تختاران باقة، تُدفع مرة واحدة لكل دعوة.',
        comparePackages: 'قارن الباقات',
        questions: 'أسئلة شائعة',
        allQuestions: 'كل الأسئلة والمساعدة',
        preview: 'معاينة خاصة قبل النشر',
        previewText: [
            'تريان الدعوة كما سيراها ضيوفكما، في معاينة خاصة لا يفتحها غيركما، وتعدّلانها حتى تكون جاهزة.',
            'التصميم والمعاينة مجانيان. وحين تصبح الدعوة جاهزة تطلبان باقة، ثم تنشرانها لضيوفكما.',
        ],
        guests: 'ما يفعله ضيوفكما',
        guestsList: [
            'يفتحون الدعوة من هواتفهم، بلا تطبيق ولا حساب.',
            'يقرؤونها بالعربية أو الإنجليزية، مع عدّ تنازلي إلى يوم الزفاف.',
            'يضيفون الموعد إلى تقويمهم، ويجدون الطريق إلى القاعة.',
            'يتركون لكما تهنئة، ومعها صورة أو رسالة صوتية أو فيديو إن شملتها باقتكما، ولا يظهر منها شيء على الدعوة قبل موافقتكما.',
            'يردّون بالحضور أو الاعتذار وعدد القادمين، حين تفتحان الردود.',
        ],
        join: 'اطلب الانضمام',
        joinText: 'مرحب في مرحلة تجريبية، ونفتح الحسابات بدعوة. راسلنا على واتساب أو بالبريد، وسنرد عليك.',
        contact: 'تواصل معنا',
        contactText: 'لسؤال عن مرحب، قبل أن تبدأ أو بعده، راسلنا على واتساب أو بالبريد.',
        whatsapp: 'راسلنا على واتساب',
        newTab: '(يفتح في نافذة جديدة)',
        email: 'راسلنا بالبريد',
        emailIs: 'أو على البريد:',
        soon: 'سنضيف وسيلة التواصل قريباً.',
        deleted: 'حُذف حسابك وكل ما فيه.',
    },
    en: {
        beta: 'Marhab is in a closed beta: accounts are opened by invitation.',
        title: 'Your wedding invitation, in one link',
        lead: 'Design a wedding invitation in Arabic and English and share it with your guests on WhatsApp. They open it on their phones, leave you their wishes and tell you whether they are coming.',
        start: { join: 'Ask to join', free: 'Start free', customer: 'Create an invitation', administrator: 'Dashboard' },
        how: 'How it works',
        steps: [
            { title: 'Choose a design', text: 'Pick one from a library of designs, each in Arabic and English.' },
            { title: 'Write your details', text: 'Your names, the date, the venue, the programme and a word for your guests, in both languages, with a photo of you if you like.' },
            { title: 'Share one link', text: 'Send the invitation’s link on WhatsApp, where it shows with its picture and your names.' },
        ],
        addressIs: 'Your invitation’s address, such as:',
        designs: 'Designs to choose from',
        designsText: 'Open the demo of any design to see the invitation as guests do, with made-up names and details.',
        allDesigns: (count: number) => `All designs (${count})`,
        prices: 'Packages and prices',
        pricesText: 'Designing and previewing are free. When you publish the invitation, you choose a package, paid once per invitation.',
        comparePackages: 'Compare the packages',
        questions: 'Questions',
        allQuestions: 'All questions and help',
        preview: 'A private preview before you publish',
        previewText: [
            'You see the invitation as your guests will, in a private preview only you can open, and change it until it is ready.',
            'Designing and previewing are free. When the invitation is ready, you ask for a package, then publish it to your guests.',
        ],
        guests: 'What your guests can do',
        guestsList: [
            'Open the invitation on their phones, with no app and no account.',
            'Read it in Arabic or English, with a countdown to the wedding day.',
            'Add the date to their calendar and find the way to the venue.',
            'Leave you a wish, with a photo, voice note or video where your package includes them; none of it shows on the invitation until you approve it.',
            'Tell you whether they are coming and how many they will be, once you open replies.',
        ],
        join: 'Ask to join',
        joinText: 'Marhab is in a closed beta and accounts are opened by invitation. Message us on WhatsApp or by email and we will get back to you.',
        contact: 'Contact us',
        contactText: 'A question about Marhab, before you start or after? Message us on WhatsApp or by email.',
        whatsapp: 'Message us on WhatsApp',
        newTab: '(opens in a new tab)',
        email: 'Email us',
        emailIs: 'Or write to:',
        soon: 'Contact details are coming soon.',
        deleted: 'Your account and everything in it were deleted.',
    },
};

const t = computed(() => words[props.lang]);
const closed = computed(() => props.asks_to_join);
const callToAction = computed(() => {
    if (props.visitor !== 'guest') return t.value.start[props.visitor];
    return closed.value ? t.value.start.join : t.value.start.free;
});
// The two lines that tell the packages apart at a glance; the pricing page compares the rest.
const highlights = (offer: PackagePrice) =>
    features(offer, props.lang)
        .filter(({ feature }) => feature === 'themes' || feature === 'days')
        .map(({ text }) => text);
const firstQuestions = computed(() => questions(props.lang, props.faq, '#join').slice(0, LANDING_QUESTIONS));
const hasContact = computed(() => props.join.whatsapp !== null || props.join.email_link !== null);
</script>

<template>
    <MarketingLayout :lang="lang" :signed-in="visitor !== 'guest'" :other-language="other_language">
        <section class="mx-auto grid max-w-3xl justify-items-center gap-5 px-4 pt-14 pb-16 text-center sm:pt-20">
            <Notice v-if="status === 'account-deleted'" tone="success" class="w-full">{{ t.deleted }}</Notice>

            <Wordmark size="hero" latin />
            <h1 class="text-3xl leading-snug font-bold text-balance sm:text-4xl">{{ t.title }}</h1>
            <p class="max-w-prose text-lg text-ui-muted">{{ t.lead }}</p>

            <p v-if="closed" class="rounded-full border border-ui-control bg-ui-raised px-4 py-1.5 text-sm font-medium" data-testid="beta">
                {{ t.beta }}
            </p>

            <div class="mt-2 flex flex-wrap justify-center gap-3">
                <a :href="start" rel="nofollow" :class="buttonClass('primary')" data-testid="start">{{ callToAction }}</a>
                <a href="#how" :class="buttonClass('secondary')">{{ t.how }}</a>
            </div>
        </section>

        <section id="how" aria-labelledby="how-title" class="scroll-mt-4 border-t border-ui-divider bg-ui-raised">
            <div class="mx-auto grid max-w-6xl gap-8 px-4 py-14">
                <h2 id="how-title" class="text-center text-2xl font-bold">{{ t.how }}</h2>
                <ol class="grid gap-4 md:grid-cols-3">
                    <li v-for="(step, index) in t.steps" :key="index" class="grid content-start gap-2 rounded-xl bg-ui-surface p-6">
                        <span class="grid size-10 place-items-center rounded-full bg-ui-primary font-bold text-ui-on-primary" aria-hidden="true">{{ index + 1 }}</span>
                        <h3 class="text-lg font-bold">{{ step.title }}</h3>
                        <p class="text-ui-muted">{{ step.text }}</p>
                    </li>
                </ol>
                <p class="text-center text-ui-muted">
                    {{ t.addressIs }}
                    <span dir="ltr" class="font-medium wrap-anywhere text-ui-text">{{ example_address }}</span>
                </p>
            </div>
        </section>

        <section aria-labelledby="designs-title" class="mx-auto grid max-w-6xl gap-8 px-4 py-14">
            <div class="grid justify-items-center gap-3 text-center">
                <h2 id="designs-title" class="text-2xl font-bold">{{ t.designs }}</h2>
                <p class="max-w-prose text-ui-muted">{{ t.designsText }}</p>
            </div>
            <ul class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3" data-testid="landing-themes">
                <li v-for="theme in themes" :key="theme.slug" class="grid">
                    <ThemeCard :theme="theme" :lang="lang" heading="h3" />
                </li>
            </ul>
            <Link :href="gallery" :class="[buttonClass('primary'), 'justify-self-center']" data-testid="gallery-link">{{
                t.allDesigns(theme_count)
            }}</Link>
        </section>

        <section v-if="packages.length" aria-labelledby="prices-title" class="border-t border-ui-divider bg-ui-raised" data-testid="landing-prices">
            <div class="mx-auto grid max-w-6xl gap-8 px-4 py-14">
                <div class="grid justify-items-center gap-3 text-center">
                    <h2 id="prices-title" class="text-2xl font-bold">{{ t.prices }}</h2>
                    <p class="max-w-prose text-ui-muted">{{ t.pricesText }}</p>
                </div>
                <ul class="grid gap-4 md:grid-cols-3">
                    <li v-for="offer in packages" :key="offer.slug" class="grid content-start gap-2 rounded-xl bg-ui-surface p-6">
                        <h3 class="text-lg font-bold">{{ offer.name }}</h3>
                        <p>
                            <span class="block text-2xl font-bold tabular-nums">{{ offer.price }}</span>
                            <span v-if="offer.approximately" class="block text-sm text-ui-muted tabular-nums">{{ offer.approximately }}</span>
                        </p>
                        <ul class="grid gap-1 text-sm text-ui-muted">
                            <li v-for="line in highlights(offer)" :key="line">{{ line }}</li>
                        </ul>
                    </li>
                </ul>
                <Link :href="pricing" :class="[buttonClass('primary'), 'justify-self-center']" data-testid="pricing-link">{{ t.comparePackages }}</Link>
            </div>
        </section>

        <div class="mx-auto grid max-w-6xl gap-6 px-4 py-14 md:grid-cols-2">
            <Card aria-labelledby="preview-title" class="content-start">
                <h2 id="preview-title" class="text-2xl font-bold">{{ t.preview }}</h2>
                <p v-for="(paragraph, index) in t.previewText" :key="index" class="text-ui-muted">{{ paragraph }}</p>
            </Card>
            <Card aria-labelledby="guests-title" class="content-start">
                <h2 id="guests-title" class="text-2xl font-bold">{{ t.guests }}</h2>
                <ul class="grid gap-2">
                    <li v-for="(item, index) in t.guestsList" :key="index" class="flex gap-3">
                        <span class="mt-2.5 size-2 shrink-0 rounded-full bg-ui-accent" aria-hidden="true" />
                        <span>{{ item }}</span>
                    </li>
                </ul>
            </Card>
        </div>

        <section aria-labelledby="questions-title" class="mx-auto grid max-w-3xl gap-6 px-4 pb-14" data-testid="landing-faq">
            <h2 id="questions-title" class="text-center text-2xl font-bold">{{ t.questions }}</h2>
            <Faq :questions="firstQuestions" />
            <Link :href="faq.help" :class="[buttonClass('secondary'), 'justify-self-center']" data-testid="help-link">{{ t.allQuestions }}</Link>
        </section>

        <section id="join" aria-labelledby="join-title" class="scroll-mt-4 border-t border-ui-divider bg-ui-raised">
            <div class="mx-auto grid max-w-3xl justify-items-center gap-4 px-4 py-14 text-center">
                <h2 id="join-title" class="text-2xl font-bold">{{ closed ? t.join : t.contact }}</h2>
                <template v-if="hasContact">
                    <p class="max-w-prose text-ui-muted">{{ closed ? t.joinText : t.contactText }}</p>
                    <div class="flex flex-wrap justify-center gap-3">
                        <a
                            v-if="join.whatsapp"
                            :href="join.whatsapp"
                            target="_blank"
                            rel="noopener noreferrer"
                            :class="buttonClass('primary')"
                            data-testid="join-whatsapp"
                            >{{ t.whatsapp }} <span class="sr-only">{{ t.newTab }}</span></a
                        >
                        <a
                            v-if="join.email_link"
                            :href="join.email_link"
                            :class="buttonClass(join.whatsapp ? 'secondary' : 'primary')"
                            data-testid="join-email"
                            >{{ t.email }}</a
                        >
                    </div>
                    <p v-if="join.email" class="text-sm text-ui-muted">
                        {{ t.emailIs }} <span dir="ltr" class="font-medium wrap-anywhere text-ui-text">{{ join.email }}</span>
                    </p>
                </template>
                <p v-else class="text-ui-muted" data-testid="contact-soon">{{ t.soon }}</p>
            </div>
        </section>
    </MarketingLayout>
</template>

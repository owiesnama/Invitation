<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, reactive, ref, watch } from 'vue';

import MarketingLayout from '@/layouts/MarketingLayout.vue';
import Faq from '@/pages/Marketing/Faq.vue';
import LivePhone from '@/pages/Marketing/LivePhone.vue';
import SharedLinkExample from '@/pages/Marketing/SharedLink.vue';
import ThemeCard from '@/pages/Marketing/ThemeCard.vue';
import { buttonClass } from '@/platform/button';
import Card from '@/platform/Card.vue';
import Field from '@/platform/Field.vue';
import Notice from '@/platform/Notice.vue';
import { features, type Feature } from '@/packages';
import { keepTried, recallTried } from '@/tried';
import type { Lang, PackagePrice, Question, SharedLink, ThemeCard as Theme } from '@/types';

const props = defineProps<{
    lang: Lang;
    visitor: 'guest' | 'customer' | 'administrator';
    registration_open: boolean;
    /** Signed out while sign-up is closed: told about the closed beta and asked to join. */
    asks_to_join: boolean;
    /** Where the call to action leads: `/start`, which sends each visitor on. */
    start: string;
    other_language: string | null;
    /** The invitation live in the hero, its picture until it loads, and its demo's own page. */
    live: { src: string; picture: string; demo: string };
    shared_link: SharedLink;
    privacy: string;
    /** An invitation's address as guests are given it, with made-up names. */
    example_address: string;
    /** How to reach the platform, each link missing while its setting isn't. */
    join: { whatsapp: string | null; email_link: string | null; email: string | null };
    status: string | null;
    /** A demo for an occasion with one name. */
    one_name_demo: string;
    /** The first of the library's themes, each opening its demo. */
    themes: Theme[];
    theme_count: number;
    gallery: string;
    /** The packages sold now, cheapest first, priced as the pricing page prices them. */
    packages: PackagePrice[];
    pricing: string;
    /** The FAQ's first questions, and the help page that has them all. */
    questions: Question[];
    help: string;
}>();

const words = {
    ar: {
        beta: 'مرحب في مرحلة تجريبية: نفتح الحسابات بدعوة.',
        title: 'فرحتكم تبدأ من الدعوة',
        lead: 'صمّموا دعوة إلكترونية تعبّر عنكم، لزفافكم أو لأي مناسبة، بالعربية والإنجليزية، وشاركوها مع أحبابكم برابط واحد على واتساب.',
        tryIt: 'اكتبوا اسمي العروسين لتروا دعوتكم',
        groom: 'اسم العريس',
        bride: 'اسم العروس',
        day: 'يوم الزفاف',
        kept: 'يبقى ما تكتبونه في متصفحكم 30 يوماً لتبدؤوا به دعوتكم، ولا يصل إلينا إلا إن أنشأتم الدعوة أو أرسلتم طلب الانضمام.',
        tryNow: 'جرّبوا دعوتكم الآن',
        explore: 'استكشفوا التصاميم',
        whole: 'افتحوا العرض في صفحة كاملة',
        start: { join: 'اطلب الانضمام', free: 'ابدأ مجاناً', customer: 'أنشئ دعوة', administrator: 'لوحة التحكم' },
        how: 'كيف يعمل',
        steps: [
            { title: 'اختاروا تصميماً', text: 'من مكتبة تصاميم، كلٌّ منها بالعربية والإنجليزية.' },
            { title: 'اكتبوا تفاصيلكم', text: 'الأسماء والموعد والقاعة وبرنامج الحفل وكلمة للضيوف، باللغتين، ومعها صورتكم إن أردتم.' },
            { title: 'شاركوا رابطاً واحداً', text: 'أرسلوا رابط الدعوة على واتساب، فيظهر في المحادثة بصورتها وأسمائكم.' },
        ],
        addressIs: 'رابط دعوتكم مثل:',
        occasions: 'لكل مناسبة دعوتها',
        occasionsText: 'باسمي العروسين أو باسم واحد. اختاروا نوع المناسبة، فيتبعه نص الدعوة وما يقرؤه ضيوفكم.',
        occasionNames: ['زفاف', 'خطوبة', 'عقد قران', 'تخرج', 'عيد ميلاد', 'مولود / عقيقة', 'مناسبة أخرى'],
        oneName: 'شاهدوا دعوة تخرج',
        designs: 'تصاميم للاختيار',
        designsText: 'افتحوا عرض أي تصميم لتروا الدعوة كما يراها الضيوف، بأسماء وتفاصيل افتراضية.',
        allDesigns: (count: number) => `كل التصاميم (${count})`,
        trust: 'خصوصية ضيوفكم بأيديكم',
        trustList: [
            'لا يظهر شيء من تهاني الضيوف على الدعوة قبل موافقتكم.',
            'يختار الضيف أن تُعرض تهنئته ومرفقها على الدعوة، أو أن تصل إليكم وحدكم.',
            'ردود الحضور وأعداد القادمين لا تظهر على الدعوة.',
            'لا إعلانات على الدعوة، ولا أدوات تتبّع لضيوفكم.',
        ],
        trustMore: 'سياسة الخصوصية',
        prices: 'الباقات والأسعار',
        pricesText: 'التصميم والمعاينة مجانيان. وحين تنشرون الدعوة تختارون باقة، تُدفع مرة واحدة لكل دعوة.',
        comparePackages: 'قارن الباقات',
        questions: 'أسئلة شائعة',
        allQuestions: 'كل الأسئلة والمساعدة',
        preview: 'معاينة خاصة قبل النشر',
        previewText: [
            'ترون الدعوة كما سيراها ضيوفكم، في معاينة خاصة لا يفتحها غيركم، وتعدّلونها حتى تكون جاهزة.',
            'التصميم والمعاينة مجانيان. وحين تصبح الدعوة جاهزة تطلبون باقة، ثم تنشرونها لضيوفكم.',
        ],
        guests: 'ما يفعله ضيوفكم',
        guestsList: [
            'يفتحون الدعوة من هواتفهم، بلا تطبيق ولا حساب.',
            'يقرؤونها بالعربية أو الإنجليزية، مع عدّ تنازلي إلى يوم المناسبة.',
            'يضيفون الموعد إلى تقويمهم، ويجدون الطريق إلى القاعة.',
            'يتركون لكم تهنئة، ومعها صورة أو رسالة صوتية أو فيديو إن شملتها باقتكم، ولا يظهر منها شيء على الدعوة قبل موافقتكم.',
            'يردّون بالحضور أو الاعتذار وعدد القادمين، حين تفتحون الردود.',
        ],
        join: 'اطلب الانضمام',
        joinText: 'مرحب في مرحلة تجريبية، ونفتح الحسابات بدعوة. راسلنا على واتساب أو بالبريد، وسنرد عليك.',
        joinNames: 'كتبنا في الرسالة ما جرّبتم به الدعوة، ويمكنكم تعديله قبل إرسالها:',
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
        title: 'Your joy begins with the invitation',
        lead: 'Design an invitation that feels like you, for your wedding or any occasion, in Arabic and English, and share it with the people you love in one link on WhatsApp.',
        tryIt: 'Write the couple’s names to see your invitation',
        groom: 'Groom’s name',
        bride: 'Bride’s name',
        day: 'Wedding day',
        kept: 'What you write stays in your browser for 30 days, to start your invitation from. It reaches us only if you create the invitation or send a request to join.',
        tryNow: 'Try your invitation now',
        explore: 'Explore the designs',
        whole: 'Open the demo on a page of its own',
        start: { join: 'Ask to join', free: 'Start free', customer: 'Create an invitation', administrator: 'Dashboard' },
        how: 'How it works',
        steps: [
            { title: 'Choose a design', text: 'Pick one from a library of designs, each in Arabic and English.' },
            { title: 'Write your details', text: 'Your names, the date, the venue, the programme and a word for your guests, in both languages, with a photo of you if you like.' },
            { title: 'Share one link', text: 'Send the invitation’s link on WhatsApp, where it shows with its picture and your names.' },
        ],
        addressIs: 'Your invitation’s address, such as:',
        occasions: 'An invitation for every occasion',
        occasionsText: 'With a couple’s two names or with one. Choose the occasion, and the invitation’s text and what your guests read follow it.',
        occasionNames: ['Wedding', 'Engagement', 'Marriage contract', 'Graduation', 'Birthday', 'Newborn / aqiqah', 'Any other occasion'],
        oneName: 'See a graduation invitation',
        designs: 'Designs to choose from',
        designsText: 'Open the demo of any design to see the invitation as guests do, with made-up names and details.',
        allDesigns: (count: number) => `All designs (${count})`,
        trust: 'Your guests’ privacy is in your hands',
        trustList: [
            'None of your guests’ wishes show on the invitation until you approve them.',
            'Each guest chooses whether their wish and its attachment may be shown on the invitation or are for you alone.',
            'Who is coming, and how many, never shows on the invitation.',
            'No advertising on the invitation and no trackers following your guests.',
        ],
        trustMore: 'Privacy policy',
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
            'Read it in Arabic or English, with a countdown to the day.',
            'Add the date to their calendar and find the way to the venue.',
            'Leave you a wish, with a photo, voice note or video where your package includes them; none of it shows on the invitation until you approve it.',
            'Tell you whether they are coming and how many they will be, once you open replies.',
        ],
        join: 'Ask to join',
        joinText: 'Marhab is in a closed beta and accounts are opened by invitation. Message us on WhatsApp or by email and we will get back to you.',
        joinNames: 'The message includes what you tried the invitation with, and you can change it before sending:',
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
// What guests leave the hosts comes first, then the designs and the period; the pricing page compares the rest. Music is
// named only where it is included.
const highlighted: Feature[] = ['media', 'music', 'wishes', 'rsvps', 'themes', 'days'];
const highlights = (offer: PackagePrice) => {
    const lines = new Map(features(offer, props.lang).map(({ feature, text }) => [feature, text]));

    return highlighted.filter((feature) => feature !== 'music' || offer.limits.music).map((feature) => lines.get(feature));
};
const hasContact = computed(() => props.join.whatsapp !== null || props.join.email_link !== null);

/* What the visitor tries the invitation with, which their browser keeps. */
const typed = reactive(recallTried());
const today = new Date().toLocaleDateString('en-CA');
const details = computed(() => ({
    groom: typed.groom.trim(),
    bride: typed.bride.trim(),
    // A year still being typed reads as one long past.
    day: /^\d{4}-/.test(typed.day) && typed.day >= today ? typed.day : '',
}));
watch(details, keepTried);

/* Asking to join says who is asking, in the message they send themselves; the server's links end with its text. */
const introduction = computed(() => {
    const { groom, bride, day } = details.value;
    const written = day && new Intl.DateTimeFormat(props.lang === 'ar' ? 'ar-u-ca-gregory-nu-latn' : 'en-GB', { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(day));

    return [
        [t.value.groom, groom],
        [t.value.bride, bride],
        [t.value.day, written],
    ]
        .filter(([, value]) => value)
        .map(([label, value]) => `${label}: ${value}`);
});
const introduced = (link: string, lineBreak: string) =>
    closed.value && introduction.value.length ? link + encodeURIComponent(['', ...introduction.value].join(lineBreak)) : link;
const phone = ref<InstanceType<typeof LivePhone> | null>(null);
const stage = ref<HTMLElement | null>(null);
function tryIt() {
    phone.value?.load();
    const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    stage.value?.scrollIntoView({ block: 'nearest', behavior: still ? 'auto' : 'smooth' });
}
</script>

<template>
    <MarketingLayout :lang="lang" :signed-in="visitor !== 'guest'" :other-language="other_language">
        <section class="mx-auto grid max-w-6xl gap-x-12 gap-y-6 px-4 pt-8 pb-14 lg:grid-cols-[1fr_auto] lg:grid-rows-[2fr_3fr] lg:pt-12">
            <div class="grid max-w-xl gap-4 lg:self-end">
                <Notice v-if="status === 'account-deleted'" tone="success">{{ t.deleted }}</Notice>

                <h1 class="text-4xl leading-snug font-bold text-balance sm:text-5xl sm:leading-snug">{{ t.title }}</h1>
                <p class="text-lg text-ui-muted">{{ t.lead }}</p>
            </div>

            <div ref="stage" class="grid scroll-my-4 justify-items-center gap-2 lg:col-start-2 lg:row-span-2 lg:row-start-1">
                <LivePhone ref="phone" :lang="lang" :src="live.src" :picture="live.picture" :details="details" />
                <!-- A full load, so the theme's styles and faces come with it. -->
                <a :href="live.demo" :class="buttonClass('tertiary')" data-testid="whole-demo">{{ t.whole }}</a>
            </div>

            <div class="grid max-w-xl gap-5 lg:self-start">
                <form class="grid gap-4 rounded-xl border border-ui-divider bg-ui-raised p-5" aria-labelledby="try-title" data-testid="try" @submit.prevent="tryIt">
                    <h2 id="try-title" class="text-lg font-bold">{{ t.tryIt }}</h2>
                    <div class="grid grid-cols-2 gap-4 sm:grid-cols-3">
                        <Field id="try-groom" v-model="typed.groom" :label="t.groom" maxlength="40" autocomplete="off" />
                        <Field id="try-bride" v-model="typed.bride" :label="t.bride" maxlength="40" autocomplete="off" />
                        <div class="col-span-2 sm:col-span-1">
                            <Field id="try-day" v-model="typed.day" :label="t.day" type="date" :min="today" autocomplete="off" />
                        </div>
                    </div>
                    <div class="flex flex-wrap gap-3">
                        <button type="submit" :class="buttonClass('primary')" data-testid="try-now">{{ t.tryNow }}</button>
                        <Link :href="gallery" :class="buttonClass('secondary')" data-testid="explore">{{ t.explore }}</Link>
                    </div>
                    <p class="text-sm text-ui-muted">{{ t.kept }}</p>
                </form>

                <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
                    <a :href="start" rel="nofollow" :class="buttonClass('secondary')" data-testid="start">{{ callToAction }}</a>
                    <p v-if="closed" class="text-sm text-ui-muted" data-testid="beta">{{ t.beta }}</p>
                </div>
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

        <section aria-labelledby="occasions-title" class="border-b border-ui-divider" data-testid="landing-occasions">
            <div class="mx-auto grid max-w-3xl justify-items-center gap-4 px-4 py-14 text-center">
                <h2 id="occasions-title" class="text-2xl font-bold">{{ t.occasions }}</h2>
                <p class="max-w-prose text-ui-muted">{{ t.occasionsText }}</p>
                <ul class="flex flex-wrap justify-center gap-2">
                    <li v-for="name in t.occasionNames" :key="name" class="rounded-full border border-ui-divider bg-ui-raised px-4 py-2">{{ name }}</li>
                </ul>
                <!-- A full load, as every demo is. -->
                <a :href="one_name_demo" :class="buttonClass('secondary')" data-testid="one-name-demo">{{ t.oneName }}</a>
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

        <section aria-labelledby="trust-title" class="border-t border-ui-divider" data-testid="landing-trust">
            <div class="mx-auto grid max-w-6xl items-center gap-10 px-4 py-14 md:grid-cols-2">
                <div class="grid gap-4">
                    <h2 id="trust-title" class="text-2xl font-bold">{{ t.trust }}</h2>
                    <ul class="grid gap-3">
                        <li v-for="item in t.trustList" :key="item" class="flex gap-3">
                            <span class="mt-2.5 size-2 shrink-0 rounded-full bg-ui-accent" aria-hidden="true" />
                            <span>{{ item }}</span>
                        </li>
                    </ul>
                    <Link :href="privacy" :class="[buttonClass('tertiary'), 'justify-self-start']">{{ t.trustMore }}</Link>
                </div>
                <SharedLinkExample :lang="lang" :shared="shared_link" :address="example_address" />
            </div>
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
            <Faq :questions="questions" />
            <Link :href="help" :class="[buttonClass('secondary'), 'justify-self-center']" data-testid="help-link">{{ t.allQuestions }}</Link>
        </section>

        <section id="join" aria-labelledby="join-title" class="scroll-mt-4 border-t border-ui-divider bg-ui-raised">
            <div class="mx-auto grid max-w-3xl justify-items-center gap-4 px-4 py-14 text-center">
                <h2 id="join-title" class="text-2xl font-bold">{{ closed ? t.join : t.contact }}</h2>
                <template v-if="hasContact">
                    <p class="max-w-prose text-ui-muted">{{ closed ? t.joinText : t.contactText }}</p>
                    <div v-if="closed && introduction.length" class="text-sm text-ui-muted" data-testid="join-names">
                        <p>{{ t.joinNames }}</p>
                        <p v-for="line in introduction" :key="line" class="font-medium wrap-anywhere text-ui-text">{{ line }}</p>
                    </div>
                    <div class="flex flex-wrap justify-center gap-3">
                        <a
                            v-if="join.whatsapp"
                            :href="introduced(join.whatsapp, '\n')"
                            target="_blank"
                            rel="noopener noreferrer"
                            :class="buttonClass('primary')"
                            data-testid="join-whatsapp"
                            >{{ t.whatsapp }} <span class="sr-only">{{ t.newTab }}</span></a
                        >
                        <a
                            v-if="join.email_link"
                            :href="introduced(join.email_link, '\r\n')"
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

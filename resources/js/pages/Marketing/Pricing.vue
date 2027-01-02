<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed, ref, useId } from 'vue';

import MarketingLayout from '@/layouts/MarketingLayout.vue';
import { featureNames, features, packageRules, type Feature } from '@/packages';
import Button from '@/platform/Button.vue';
import { buttonClass } from '@/platform/button';
import Notice from '@/platform/Notice.vue';
import type { Lang, PackagePrice, ShownCurrency } from '@/types';

/* The packages sold now compared, in the Package tab's words and prices, and how buying works until checkout exists:
   the couple ask for a package from their invitation's Package tab and the platform activates it once paid. */
const props = defineProps<{
    lang: Lang;
    visitor: 'guest' | 'customer' | 'administrator';
    /** Signed out while sign-up is closed: told about the closed beta and asked to join. */
    asks_to_join: boolean;
    /** Where the call to action leads: `/start`, which sends each visitor on. */
    start: string;
    /** The same page in the other language, keeping the currency shown. */
    other_language: string;
    /** This page's own address, which the currency's choice reloads with `?currency=`. */
    address: string;
    gallery: string;
    /** The refund policy, which states the whole rule. */
    refunds: string;
    packages: PackagePrice[];
    /** The currency prices are also shown in, or null for dollars alone. */
    currency: string | null;
    /** The currencies with a recent rate, which a price can be shown in. */
    currencies: ShownCurrency[];
    /** How the Package tab lets a couple ask for a package now; neither while no contact is set. */
    request_by: { whatsapp: boolean; email: boolean };
    /** Whether guests' attachments are removed some time after a period ends. */
    retention: boolean;
}>();

type Step = string | (string | { ar: string })[];

const words = {
    ar: {
        title: 'الأسعار',
        lead: 'صمّموا دعوتكم وعاينوها مجاناً. ولتنشروها لضيوفكم تختارون باقة، تُدفع مرة واحدة لكل دعوة، بالدولار الأمريكي.',
        beta: 'مرحب في مرحلة تجريبية: نفتح الحسابات بدعوة.',
        compared: 'مقارنة الباقات',
        price: 'السعر',
        none: 'لا باقات معروضة الآن. يبقى التصميم والمعاينة مجانيين.',
        currency: 'اعرض الأسعار أيضاً بعملة',
        usdAlone: 'الدولار الأمريكي وحده',
        show: 'اعرض',
        currencyHint: 'تُسعّر الباقات وتُدفع بالدولار الأمريكي. السعر بالعملة الأخرى تقريبي، بسعر صرف حديث.',
        shownIn: (name: string) => `تظهر الأسعار أيضاً بعملة ${name}، تقريباً.`,
        shownInUsd: 'تظهر الأسعار بالدولار الأمريكي وحده.',
        noRate: 'لا سعر صرف حديثاً لهذه العملة الآن، فتظهر الأسعار بالدولار الأمريكي وحده.',
        how: 'كيف تحصلون على باقة الآن',
        channel: { both: 'برسالة واتساب أو بريد', whatsapp: 'برسالة واتساب', email: 'برسالة بريد' },
        steps: (channel: string | null): Step[] => [
            'صمّموا الدعوة وعاينوها مجاناً، بكل التصاميم والخيارات.',
            channel
                ? `حين تصبح جاهزة، اطلبوا باقتها ${channel} من تبويب «الباقة» في صفحة الدعوة، بزرّ «اطلب هذه الباقة»، وفي الرسالة اسم الباقة ورابط دعوتكم.`
                : 'حين تصبح جاهزة، تطلبون باقتها من تبويب «الباقة» في صفحة الدعوة، وسنضيف هناك قريباً طريقة التواصل معنا لطلبها.',
            'نردّ عليكم بطريقة الدفع.',
            'بعد الدفع نفعّل الباقة لدعوتكم، فتظهر في تبويب «الباقة» وتستطيعون نشر الدعوة.',
        ],
        manual: 'لا دفع إلكترونياً بعد: نفعّل كل باقة بأنفسنا بعد وصول الدفع.',
        refundPolicy: 'سياسة الاسترداد',
        start: { join: 'اطلب الانضمام', free: 'ابدأ مجاناً، وادفع عند النشر', customer: 'أنشئ دعوة', administrator: 'لوحة التحكم' },
    },
    en: {
        title: 'Pricing',
        lead: 'Design and preview your invitation for free. To publish it to your guests, you choose a package, paid once per invitation, in US dollars.',
        beta: 'Marhab is in a closed beta: accounts are opened by invitation.',
        compared: 'The packages compared',
        price: 'Price',
        none: 'No packages are on sale right now. Designing and previewing stay free.',
        currency: 'Also show prices in',
        usdAlone: 'US dollars alone',
        show: 'Show',
        currencyHint: 'Packages are priced and paid in US dollars. A price in another currency is approximate, at a recent exchange rate.',
        shownIn: (name: string) => `Prices are also shown in ${name}, approximately.`,
        shownInUsd: 'Prices are shown in US dollars alone.',
        noRate: 'There is no recent exchange rate for that currency now, so prices are shown in US dollars alone.',
        how: 'How to get a package for now',
        channel: { both: 'by a WhatsApp message or an email', whatsapp: 'by a WhatsApp message', email: 'by email' },
        steps: (channel: string | null): Step[] => [
            'Design and preview your invitation for free, with every design and option.',
            channel
                ? [
                      `When it is ready, ask for its package ${channel} from the Package tab (`,
                      { ar: 'الباقة' },
                      ') of the invitation’s page, with the “Ask for this package” button (',
                      { ar: 'اطلب هذه الباقة' },
                      '); the message names the package and your invitation’s link. The dashboard is in Arabic for now.',
                  ]
                : [
                      'When it is ready, you ask for its package from the Package tab (',
                      { ar: 'الباقة' },
                      ') of the invitation’s page, where a way to reach us to ask for it is coming soon. The dashboard is in Arabic for now.',
                  ],
            'We reply with how to pay.',
            'Once it is paid, we activate the package for your invitation; it shows in the Package tab and you can publish the invitation.',
        ],
        manual: 'There is no online payment yet: we activate each package ourselves once the payment arrives.',
        refundPolicy: 'Refund policy',
        start: { join: 'Ask to join', free: 'Start free, pay when you publish', customer: 'Create an invitation', administrator: 'Dashboard' },
    },
};

const t = computed(() => words[props.lang]);
const rules = computed(() => packageRules[props.lang]);
const callToAction = computed(() => {
    if (props.visitor !== 'guest') return t.value.start[props.visitor];
    return props.asks_to_join ? t.value.start.join : t.value.start.free;
});
// Worded as the Package tab words it, naming only the buttons it shows.
const steps = computed(() => {
    const { whatsapp, email } = props.request_by;
    const channel = whatsapp ? (email ? t.value.channel.both : t.value.channel.whatsapp) : email ? t.value.channel.email : null;

    return t.value.steps(channel);
});

const rows = computed(() => {
    const each = props.packages.map((offer) => new Map(features(offer, props.lang).map(({ feature, text }) => [feature, text])));

    return (Object.keys(featureNames[props.lang]) as Feature[]).map((feature) => ({
        feature,
        name: featureNames[props.lang][feature],
        cells: each.map((lines) => lines.get(feature) ?? ''),
    }));
});

const names = computed(() => new Intl.DisplayNames([props.lang], { type: 'currency' }));
const nameOf = (code: string) => {
    const shown = props.currencies.find((currency) => currency.code === code);

    return `${names.value.of(code)} (${props.lang === 'ar' && shown ? shown.ar : code})`;
};

const chosen = ref(props.currency ?? 'USD');
const announcement = ref('');
// The page stays as it is, so focus stays on «Show»; the status line says what the prices are now in.
function show() {
    const asked = chosen.value;
    router.get(
        props.address,
        { currency: asked },
        {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                chosen.value = props.currency ?? 'USD';
                announcement.value = props.currency ? t.value.shownIn(nameOf(props.currency)) : asked === 'USD' ? t.value.shownInUsd : t.value.noRate;
            },
        },
    );
}
const id = useId();
const galleryLink =
    'inline-flex min-h-11 items-center rounded-sm text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <MarketingLayout :lang="lang" :signed-in="visitor !== 'guest'" :other-language="other_language" current="pricing">
        <div class="mx-auto grid max-w-6xl grid-cols-1 gap-10 px-4 pt-12 pb-16">
            <header class="grid max-w-3xl gap-3">
                <h1 class="text-3xl leading-snug font-bold sm:text-4xl">{{ t.title }}</h1>
                <p class="text-lg text-ui-muted">{{ t.lead }}</p>
                <p v-if="asks_to_join" class="justify-self-start rounded-full border border-ui-control bg-ui-raised px-4 py-1.5 text-sm font-medium" data-testid="beta">
                    {{ t.beta }}
                </p>
            </header>

            <Notice v-if="packages.length === 0" data-testid="no-packages">{{ t.none }}</Notice>

            <section v-else aria-labelledby="compared-title" class="grid grid-cols-1 gap-6">
                <h2 id="compared-title" class="sr-only">{{ t.compared }}</h2>

                <!-- A list on a phone, where three columns would not fit; the table from the width they do. -->
                <ul class="grid gap-4 md:hidden" data-testid="package-list">
                    <li v-for="offer in packages" :key="offer.slug" class="grid gap-3 rounded-xl border border-ui-divider bg-ui-raised p-5">
                        <h3 class="text-xl font-bold">{{ offer.name }}</h3>
                        <p>
                            <span class="block text-2xl font-bold tabular-nums">{{ offer.price }}</span>
                            <span v-if="offer.approximately" class="block text-sm text-ui-muted tabular-nums">{{ offer.approximately }}</span>
                        </p>
                        <ul class="grid gap-1.5 text-sm">
                            <li v-for="line in features(offer, lang)" :key="line.feature" class="flex items-baseline gap-2">
                                <span class="size-1.5 shrink-0 translate-y-[-0.2em] rounded-full bg-ui-primary" aria-hidden="true" />
                                <Link v-if="line.feature === 'themes'" :href="gallery" :class="galleryLink">{{ line.text }}</Link>
                                <span v-else>{{ line.text }}</span>
                            </li>
                        </ul>
                    </li>
                </ul>

                <div class="hidden overflow-x-auto rounded-xl border border-ui-divider bg-ui-raised md:block">
                    <table class="w-full table-fixed border-collapse text-start text-sm" data-testid="package-table">
                        <caption class="sr-only">
                            {{ t.compared }}
                        </caption>
                        <thead>
                            <tr class="border-b border-ui-divider">
                                <td class="w-1/4 p-4"></td>
                                <th v-for="offer in packages" :key="offer.slug" scope="col" class="p-4 text-start text-xl font-bold">{{ offer.name }}</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr class="border-b border-ui-divider">
                                <th scope="row" class="p-4 text-start font-medium">{{ t.price }}</th>
                                <td v-for="offer in packages" :key="offer.slug" class="p-4">
                                    <span class="block text-2xl font-bold tabular-nums">{{ offer.price }}</span>
                                    <span v-if="offer.approximately" class="block text-sm text-ui-muted tabular-nums">{{ offer.approximately }}</span>
                                </td>
                            </tr>
                            <tr v-for="row in rows" :key="row.feature" class="border-b border-ui-divider last:border-b-0">
                                <th scope="row" class="p-4 text-start font-medium">{{ row.name }}</th>
                                <td v-for="(cell, index) in row.cells" :key="index" class="p-4 text-ui-text">
                                    <Link v-if="row.feature === 'themes'" :href="gallery" :class="galleryLink">{{ cell }}</Link>
                                    <template v-else>{{ cell }}</template>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <form v-if="currencies.length" class="grid w-full max-w-md min-w-0 grid-cols-1 gap-1.5" data-testid="currency-form" @submit.prevent="show">
                    <label :for="id" class="text-sm font-medium">{{ t.currency }}</label>
                    <div class="flex gap-2">
                        <select
                            :id="id"
                            v-model="chosen"
                            name="currency"
                            :aria-describedby="`${id}-hint`"
                            class="min-h-11 min-w-0 flex-1 rounded-lg border border-ui-control bg-ui-raised px-3 py-2 text-base text-ui-text focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                        >
                            <option value="USD">{{ t.usdAlone }}</option>
                            <option v-for="shown in currencies" :key="shown.code" :value="shown.code">
                                {{ nameOf(shown.code) }}
                            </option>
                        </select>
                        <Button type="submit" variant="secondary">{{ t.show }}</Button>
                    </div>
                    <p :id="`${id}-hint`" class="text-sm text-ui-muted">{{ t.currencyHint }}</p>
                </form>
                <p role="status" class="text-sm font-medium" data-testid="currency-status">{{ announcement }}</p>
            </section>

            <section aria-labelledby="how-title" class="grid max-w-3xl gap-4 rounded-xl border-s-4 border-ui-primary bg-ui-primary-wash p-6" data-testid="how-to-buy">
                <h2 id="how-title" class="text-2xl font-bold">{{ t.how }}</h2>
                <ol class="grid list-decimal gap-2 ps-5">
                    <li v-for="(step, index) in steps" :key="index">
                        <template v-if="typeof step === 'string'">{{ step }}</template>
                        <template v-else>
                            <template v-for="(part, at) in step" :key="at">
                                <template v-if="typeof part === 'string'">{{ part }}</template>
                                <!-- The dashboard's Arabic words, kept apart so they don't reorder the English around them. -->
                                <bdi v-else lang="ar" dir="rtl">{{ part.ar }}</bdi>
                            </template>
                        </template>
                    </li>
                </ol>
                <p>{{ t.manual }} {{ rules.upgrade(true) }} {{ rules.renew }}</p>
                <p class="text-sm">
                    {{ rules.refund }} <Link :href="refunds" :class="galleryLink" data-testid="refunds-link">{{ t.refundPolicy }}</Link>
                </p>
                <p v-if="retention" class="text-sm" data-testid="retention-rules">{{ rules.retention }}</p>
            </section>

            <a :href="start" rel="nofollow" :class="[buttonClass('primary'), 'justify-self-start']" data-testid="start">{{ callToAction }}</a>
        </div>
    </MarketingLayout>
</template>

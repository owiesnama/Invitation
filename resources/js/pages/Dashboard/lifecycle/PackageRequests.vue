<script setup lang="ts">
import { computed } from 'vue';

import { includes } from '@/packages';
import { buttonClass } from '@/platform/button';
import Notice from '@/platform/Notice.vue';
import type { PricedOffer } from '@/types';

/* The packages the invitation can ask for, each with a message to the platform already written; until checkout
   exists, the platform replies with how to pay and activates the package by hand. */
const props = defineProps<{
    /** Only those the invitation can take now, cheapest first. */
    offers: PricedOffer[];
    /** A first package, an upgrade of the active one, or a new one once its period is over. */
    context: 'first' | 'upgrade' | 'renew';
    canRequest: boolean;
    supportEmail: string | null;
}>();

const byWhatsApp = computed(() => props.offers.some((offer) => offer.request?.whatsapp));
const heading = computed(() => ({ first: null, upgrade: 'الترقية', renew: 'باقة جديدة' })[props.context]);
const activation = computed(
    () =>
        ({
            first: 'بعد الدفع نفعّل الباقة لدعوتك، فتظهر في هذه الصفحة وتستطيع نشر الدعوة.',
            upgrade: 'بعد الدفع نرقّي باقة دعوتك، فتظهر الباقة الجديدة في هذه الصفحة.',
            renew: 'بعد الدفع نفعّل الباقة الجديدة لدعوتك، فتبدأ مدة جديدة وتستطيع نشر الدعوة من جديد.',
        })[props.context],
);
const channel = computed(() => (byWhatsApp.value ? (props.supportEmail ? 'برسالة واتساب أو بريد' : 'برسالة واتساب') : 'برسالة بريد'));
</script>

<template>
    <section id="packages" class="grid scroll-mt-4 gap-4" :aria-labelledby="heading ? 'packages-heading' : undefined" data-testid="package-requests">
        <h3 v-if="heading" id="packages-heading" class="text-lg leading-snug font-bold">{{ heading }}</h3>

        <div v-if="canRequest" class="grid gap-2 rounded-lg border-s-4 border-ui-primary bg-ui-primary-wash px-4 py-3 text-sm" data-testid="request-steps">
            <p class="font-bold">كيف تحصل على الباقة</p>
            <ol class="grid list-decimal gap-1 ps-5">
                <li>اطلبها {{ channel }} من زرّها أدناه، وفي الرسالة اسم الباقة ورابط دعوتك.</li>
                <li>نردّ عليك بطريقة الدفع.</li>
                <li>{{ activation }}</li>
            </ol>
            <p v-if="supportEmail">
                بريدنا:
                <a
                    :href="`mailto:${supportEmail}`"
                    dir="ltr"
                    class="inline-flex min-h-11 items-center rounded-sm font-medium text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                    >{{ supportEmail }}</a
                >
            </p>
        </div>
        <Notice v-else data-testid="request-unavailable">سنضيف هنا قريباً طريقة التواصل معنا لطلب باقة.</Notice>

        <div class="grid gap-3 sm:grid-cols-3">
            <div
                v-for="offer in offers"
                :key="offer.slug"
                class="grid content-start gap-2 rounded-lg bg-ui-surface p-3"
                :data-testid="`offer-${offer.slug}`"
            >
                <!-- Under «الترقية» or «باقة جديدة» when there is one, otherwise straight under the panel's h2. -->
                <component :is="heading ? 'h4' : 'h3'" class="text-lg font-bold">{{ offer.name_ar }}</component>
                <p class="text-sm font-bold text-ui-text">{{ offer.price_shown }}</p>
                <p v-if="offer.request?.upgrade" class="text-sm text-ui-text">الترقية بفرق {{ offer.request.due_shown }}</p>
                <ul class="grid gap-0.5 text-xs text-ui-muted">
                    <li v-for="line in includes(offer)" :key="line">{{ line }}</li>
                </ul>
                <template v-if="offer.request">
                    <a
                        v-if="offer.request.whatsapp"
                        :href="offer.request.whatsapp"
                        target="_blank"
                        rel="noopener noreferrer"
                        :class="[buttonClass(), 'mt-1']"
                        :aria-label="`اطلب هذه الباقة، ${offer.name_ar}، عبر واتساب (في نافذة جديدة)`"
                        data-testid="request-whatsapp"
                        >اطلب هذه الباقة</a
                    >
                    <a
                        v-if="offer.request.email"
                        :href="offer.request.email"
                        :class="offer.request.whatsapp ? buttonClass('tertiary') : [buttonClass(), 'mt-1']"
                        :aria-label="offer.request.whatsapp ? `أو بالبريد: طلب باقة ${offer.name_ar}` : `اطلب هذه الباقة، ${offer.name_ar}، بالبريد`"
                        data-testid="request-email"
                        >{{ offer.request.whatsapp ? 'أو بالبريد' : 'اطلب هذه الباقة' }}</a
                    >
                </template>
            </div>
        </div>
    </section>
</template>

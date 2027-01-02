<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { computed, reactive, ref } from 'vue';

import { orderProblems } from '@/orders';
import { includes } from '@/packages';
import Button from '@/platform/Button.vue';
import Notice from '@/platform/Notice.vue';
import type { InvitationSummary, OpenOrder, PricedOffer } from '@/types';

/* The packages the invitation can pay for online, each with its fee on its button; the order's page, which the
   button leads to, states everything again before any payment. */
const props = defineProps<{
    invitation: InvitationSummary;
    /** Only those the invitation can take now, cheapest first. */
    offers: PricedOffer[];
    context: 'first' | 'upgrade' | 'renew';
    /** An order started and not yet paid. */
    openOrder: OpenOrder | null;
    /** The invitation's design, by name. */
    design: string;
}>();

const page = usePage();
const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const heading = computed(() => ({ first: null, upgrade: 'الترقية', renew: 'باقة جديدة' })[props.context]);
const acknowledged = reactive<Record<string, boolean>>({});
const starting = ref<string | null>(null);

const refused = computed(() => {
    const error = (page.props.errors as Record<string, string> | undefined)?.package;
    return error ? (orderProblems[error] ?? orderProblems.unavailable) : null;
});
const cancelled = computed(() => page.flash?.order === 'cancelled');
/** The cheapest package on sale that includes the invitation's design, to name beside one that doesn't. */
const includesDesign = computed(() => props.offers.find((offer) => !offer.excludes_design)?.name_ar ?? null);

function pay(offer: PricedOffer) {
    starting.value = offer.slug;
    router.post(
        `${base.value}/orders`,
        { package: offer.slug, acknowledged: acknowledged[offer.slug] ?? false },
        { preserveScroll: true, onFinish: () => (starting.value = null) },
    );
}

function cancel() {
    if (!props.openOrder) return;
    router.delete(`${base.value}/orders/${props.openOrder.id}`, { preserveScroll: true });
}
</script>

<template>
    <section id="packages" class="grid scroll-mt-4 gap-4" :aria-labelledby="heading ? 'packages-heading' : undefined" data-testid="package-checkout">
        <h3 v-if="heading" id="packages-heading" class="text-lg leading-snug font-bold">{{ heading }}</h3>

        <Notice v-if="refused" tone="error" data-testid="order-refused">{{ refused }}</Notice>
        <Notice v-if="cancelled" data-testid="order-cancelled">أُلغي الدفع، ولم يُخصم أي مبلغ.</Notice>

        <Notice v-if="openOrder" :tone="openOrder.failed ? 'warning' : 'info'" data-testid="open-order">
            <div class="grid gap-2">
                <p v-if="openOrder.failed">لم تتم عملية الدفع لباقة «{{ openOrder.package }}». لم يُخصم أي مبلغ، ويمكنك المحاولة مرة أخرى.</p>
                <p v-else>لديك دفع لم يكتمل لباقة «{{ openOrder.package }}» ({{ openOrder.due_shown }}).</p>
                <div class="flex flex-wrap gap-2">
                    <Button :href="`${base}/orders/${openOrder.id}`">{{ openOrder.failed ? 'حاول مرة أخرى' : 'أكمل الدفع' }}</Button>
                    <Button variant="tertiary" @click="cancel">إلغاء</Button>
                </div>
            </div>
        </Notice>

        <div class="grid gap-3 sm:grid-cols-3">
            <div
                v-for="offer in offers"
                :key="offer.slug"
                class="grid content-start gap-2 rounded-lg bg-ui-surface p-3"
                :data-testid="`offer-${offer.slug}`"
            >
                <component :is="heading ? 'h4' : 'h3'" class="text-lg font-bold">{{ offer.name_ar }}</component>
                <p class="text-sm font-bold text-ui-text">{{ offer.price_shown }}</p>
                <p v-if="offer.request?.upgrade" class="text-sm text-ui-text">الترقية بفرق {{ offer.request.due_shown }}</p>
                <ul class="grid gap-0.5 text-xs text-ui-muted">
                    <li v-for="line in includes(offer)" :key="line">{{ line }}</li>
                </ul>
                <template v-if="offer.excludes_design">
                    <p class="text-xs text-ui-danger" role="note" data-testid="excludes-design">
                        لا تشمل تصميم دعوتك الحالي ({{ design }}){{ includesDesign ? `؛ تشمله باقة «${includesDesign}»` : '' }}.
                    </p>
                    <label class="flex min-h-11 items-start gap-2 text-xs text-ui-text">
                        <input
                            v-model="acknowledged[offer.slug]"
                            type="checkbox"
                            class="mt-0.5 size-5 accent-ui-primary focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                        />
                        <span>فهمت، سأختار تصميماً من تصاميم الباقة</span>
                    </label>
                </template>
                <Button
                    class="mt-1"
                    :disabled="starting !== null || (offer.excludes_design && !acknowledged[offer.slug])"
                    :aria-label="`ادفع ${offer.request?.due_shown} لباقة ${offer.name_ar}`"
                    data-testid="pay"
                    @click="pay(offer)"
                    >ادفع {{ offer.request?.due_shown }}</Button
                >
            </div>
        </div>
        <p class="text-xs text-ui-muted">الدفع مرة واحدة بالدولار الأمريكي عبر Paddle، وقد تُضاف ضريبة بحسب بلدك. تراجع الطلب قبل أن تدفع.</p>
    </section>
</template>

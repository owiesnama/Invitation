<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, ref } from 'vue';

import InvitationLayout from '@/layouts/InvitationLayout.vue';
import { statusWords } from '@/orders';
import { includes, packageRules } from '@/packages';
import { paddle } from '@/paddle';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
import type { InvitationSummary, OrderShown, PaddleCheckout } from '@/types';

/* One order: what is bought and for how much before paying, then what became of the payment. The checkout is
   Paddle's, opened for the order's transaction alone; what it says in the browser is never taken as payment, so
   the page asks the server, which asks Paddle. */
const props = defineProps<{
    customer: string;
    /** The account's email, filled into the checkout. */
    email: string;
    invitation: InvitationSummary;
    order: OrderShown;
    /** Null when this account can't pay online now. */
    checkout: PaddleCheckout | null;
}>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const open = computed(() => props.order.status === 'pending' || props.order.status === 'failed');
const opening = ref(false);
const unavailable = ref(false);
/* After the checkout says it completed: checking with the server every few seconds, for a minute. */
const checking = ref(false);
const unconfirmed = ref(false);
let checks = 0;
let timer: ReturnType<typeof setTimeout> | undefined;

function confirm() {
    router.post(
        `${base.value}/orders/${props.order.id}/confirmation`,
        {},
        {
            preserveScroll: true,
            preserveState: true,
            onFinish: () => {
                if (props.order.status !== 'pending' && props.order.status !== 'failed') {
                    checking.value = false;
                } else if (++checks >= 12) {
                    checking.value = false;
                    unconfirmed.value = true;
                } else {
                    timer = setTimeout(confirm, 5000);
                }
            },
        },
    );
}

async function pay() {
    if (!props.checkout || !props.order.transaction) return;
    opening.value = true;
    unavailable.value = false;
    try {
        const js = await paddle(props.checkout, (name) => {
            if (name === 'checkout.completed' && !checking.value) {
                checking.value = true;
                unconfirmed.value = false;
                checks = 0;
                confirm();
            }
        });
        js.Checkout.open({ transactionId: props.order.transaction, customer: { email: props.email }, settings: { locale: 'ar' } });
    } catch {
        unavailable.value = true;
    } finally {
        opening.value = false;
    }
}

function cancel() {
    router.delete(`${base.value}/orders/${props.order.id}`);
}

onBeforeUnmount(() => clearTimeout(timer));
</script>

<template>
    <InvitationLayout :invitation="invitation" :customer="customer" tab="package">
        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <Card aria-labelledby="order-heading" data-testid="order">
                <h2 id="order-heading" class="text-xl leading-snug font-bold">باقة {{ order.package.name_ar }}</h2>

                <Notice v-if="checking" data-testid="order-checking">نتحقق من الدفع…</Notice>
                <Notice v-else-if="unconfirmed && open" tone="warning" data-testid="order-unconfirmed">
                    لم يصلنا تأكيد الدفع بعد. سنفعّل الباقة حال وصوله، ويمكنك إغلاق هذه الصفحة.
                </Notice>
                <Notice
                    v-else
                    :tone="order.activated ? 'success' : order.status === 'failed' || order.under_review ? 'warning' : 'info'"
                    data-testid="order-status"
                    >{{ statusWords(order) }}</Notice
                >
                <Notice v-if="unavailable" tone="error">تعذّر فتح صفحة الدفع الآن، حاول بعد قليل.</Notice>

                <template v-if="open">
                    <dl class="grid gap-1 text-sm">
                        <div class="flex flex-wrap gap-x-2">
                            <dt class="font-bold">المبلغ:</dt>
                            <dd data-testid="order-due">{{ order.due_shown }}</dd>
                        </div>
                        <div class="flex flex-wrap gap-x-2">
                            <dt class="font-bold">المدة:</dt>
                            <dd v-if="order.upgrade">ترقية، وتبقى المدة محسوبة من أول تفعيل لباقتك</dd>
                            <dd v-else-if="order.days">{{ order.days }} يوماً من التفعيل</dd>
                            <dd v-else>بلا نهاية</dd>
                        </div>
                    </dl>
                    <ul class="grid gap-1 text-sm text-ui-text">
                        <li v-for="line in includes(order.package)" :key="line">{{ line }}</li>
                    </ul>
                    <Notice v-if="order.excludes_design" tone="warning" data-testid="order-design">
                        هذه الباقة لا تشمل تصميم دعوتك الحالي ({{ order.excludes_design }}): لن تُنشر الدعوة بهذا التصميم، وعليك أولاً اختيار تصميم من
                        تصاميم الباقة.
                    </Notice>
                    <p class="text-sm text-ui-text">
                        تُخصم {{ order.charged_shown }} مرة واحدة، وقد تُضاف ضريبة بحسب بلدك. البائع هو Paddle، شريكنا في الدفع، ويرسل إليك الإيصال على
                        بريدك.
                    </p>
                    <p class="text-xs text-ui-muted">
                        {{ packageRules.ar.refund }}
                        <a href="/refunds" class="font-medium text-ui-primary underline underline-offset-4">سياسة الاسترداد</a>
                    </p>
                    <div class="flex flex-wrap gap-2">
                        <Button v-if="checkout && order.transaction" :disabled="opening || checking" data-testid="pay-now" @click="pay">ادفع الآن</Button>
                        <Button variant="tertiary" :disabled="checking" @click="cancel">إلغاء</Button>
                    </div>
                    <Notice v-if="!checkout" tone="warning">الدفع عبر الإنترنت غير متاح الآن.</Notice>
                </template>
                <div v-else class="flex flex-wrap gap-2">
                    <Button v-if="order.activated" :href="`${base}/overview`">إلى نظرة عامة</Button>
                    <Button variant="secondary" :href="`${base}/package`">إلى الباقة</Button>
                </div>
            </Card>
        </main>
    </InvitationLayout>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import { paddle } from '@/paddle';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
import type { PaddleCheckout } from '@/types';

/* Where the payment provider's own links lead: Paddle.js opens the checkout of the transaction the address names
   (`?_ptxn=`). Whether it was paid is the server's to learn from Paddle, never this page's to say. */
const props = defineProps<{ checkout: PaddleCheckout }>();

const named = ref(true);
const unavailable = ref(false);
const completed = ref(false);

onMounted(async () => {
    named.value = new URLSearchParams(window.location.search).has('_ptxn');
    if (!named.value) return;
    try {
        await paddle(props.checkout, (name) => {
            if (name === 'checkout.completed') completed.value = true;
        });
    } catch {
        unavailable.value = true;
    }
});
</script>

<template>
    <PlatformLayout title="الدفع">
        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <Card aria-labelledby="pay-heading">
                <h1 id="pay-heading" class="text-xl leading-snug font-bold">الدفع</h1>
                <Notice v-if="completed" tone="success">وصلنا طلب الدفع. نفعّل الباقة حال تأكيده، وتجدها في لوحة دعوتك.</Notice>
                <Notice v-else-if="unavailable" tone="error">تعذّر فتح صفحة الدفع الآن، حاول بعد قليل.</Notice>
                <p v-else-if="named">تُفتح صفحة الدفع الآن…</p>
                <p v-else>ادخل إلى لوحة دعوتك واختر الباقة من تبويب «الباقة» لتدفع.</p>
                <a href="/dashboard" class="font-medium text-ui-primary underline underline-offset-4">إلى لوحة الدعوات</a>
            </Card>
        </main>
    </PlatformLayout>
</template>

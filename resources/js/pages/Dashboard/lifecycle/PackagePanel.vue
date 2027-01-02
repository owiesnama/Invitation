<script setup lang="ts">
import { computed } from 'vue';

import { occasions } from '@/occasions';
import PackageCheckout from '@/pages/Dashboard/lifecycle/PackageCheckout.vue';
import PackageRequests from '@/pages/Dashboard/lifecycle/PackageRequests.vue';
import { canUpgrade as upgradable, includes, packageRules } from '@/packages';
import Card from '@/platform/Card.vue';
import type { ActivePackage, InvitationSummary, OpenOrder, PricedOffer } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    /** The invitation's package, or null before it has one. */
    package: ActivePackage | null;
    /** The packages sold now, cheapest first. */
    packages: PricedOffer[];
    /** Whether guests' attachments are removed after the period. */
    retention: boolean;
    /** Whether the platform has a WhatsApp number or an email address to ask at. */
    canRequest: boolean;
    supportEmail: string | null;
    /** Whether this account pays online; otherwise it asks for a package. */
    checkout: boolean;
    openOrder: OpenOrder | null;
    /** The invitation's design, by name. */
    design: string;
}>();

const endsAt = computed(() =>
    props.package?.ends_at
        ? new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'long' }).format(new Date(props.package.ends_at))
        : null,
);
const paidFor = computed(() => (props.package?.price ?? 1) > 0);
const canUpgrade = computed(() => upgradable(props.package, props.packages));
const ended = computed(() => props.package?.ends_at != null && new Date(props.package.ends_at) <= new Date());
const requestable = computed(() => props.packages.filter((offer) => offer.request !== null));
const context = computed(() => (props.package ? (ended.value ? 'renew' : 'upgrade') : 'first'));
</script>

<template>
    <Card id="package" class="scroll-mt-4" aria-labelledby="package-heading" data-testid="package-panel">
        <template v-if="package">
            <h2 id="package-heading" class="text-xl leading-snug font-bold">باقة {{ package.name_ar || 'الدعوة' }}</h2>
            <ul class="grid gap-1 text-sm text-ui-text">
                <li v-for="line in includes(package, false)" :key="line">{{ line }}</li>
            </ul>
            <p class="text-sm text-ui-muted">{{ endsAt ? `${ended ? 'انتهت' : 'تنتهي'} الدعوة في ${endsAt}.` : 'لا تنتهي الدعوة.' }}</p>
            <p v-if="package.ends_before_wishes_close && !ended" class="text-sm text-ui-danger" role="note">
                تنتهي الباقة قبل {{ occasions[invitation.occasion].day }} والثلاثين يوماً التي يكتب فيها الضيوف بعده.
            </p>
            <p v-if="ended" class="text-sm text-ui-text">
                رسائل ضيوفك محفوظة هنا. لتعود الدعوة إليهم اطلب باقة من جديد، فتبدأ مدة جديدة بسعرها الكامل.
            </p>
            <p v-else-if="canUpgrade" class="text-xs text-ui-muted">{{ packageRules.ar.upgrade(package.ends_at !== null) }}</p>
        </template>
        <h2 v-else id="package-heading" class="text-xl leading-snug font-bold">الباقات</h2>
        <p v-if="!package" class="text-sm text-ui-text">
            جرّب كل التصاميم والخيارات في المعاينة كما تشاء. لتنشر الدعوة تحتاج إلى باقة، تُدفع مرة واحدة.
        </p>
        <template v-if="checkout && requestable.length">
            <PackageCheckout :invitation="invitation" :offers="requestable" :context="context" :open-order="openOrder" :design="design" />
            <details v-if="canRequest" class="text-sm" data-testid="cannot-pay-online">
                <summary class="min-h-11 cursor-pointer content-center font-medium text-ui-primary">لا تستطيع الدفع عبر الإنترنت؟ راسلنا</summary>
                <PackageRequests class="mt-3" :offers="requestable" :context="context" :can-request="canRequest" :support-email="supportEmail" />
            </details>
        </template>
        <PackageRequests
            v-else-if="requestable.length"
            :offers="requestable"
            :context="context"
            :can-request="canRequest"
            :support-email="supportEmail"
        />
        <p v-if="paidFor" class="text-xs text-ui-muted" data-testid="package-rules">{{ packageRules.ar.refund }}</p>
        <p v-if="retention && package?.ends_at" class="text-xs text-ui-muted" data-testid="retention-rules">{{ packageRules.ar.retention }}</p>
    </Card>
</template>

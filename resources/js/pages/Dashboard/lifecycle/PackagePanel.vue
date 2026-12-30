<script setup lang="ts">
import { computed } from 'vue';

import { includes } from '@/pages/Dashboard/packages';
import type { ActivePackage, PricedOffer } from '@/types';

const props = defineProps<{
    /** The invitation's package, or null before it has one. */
    package: ActivePackage | null;
    /** The packages sold now, cheapest first. */
    packages: PricedOffer[];
}>();

const endsAt = computed(() =>
    props.package?.ends_at
        ? new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'long' }).format(new Date(props.package.ends_at))
        : null,
);
const ended = computed(() => props.package?.ends_at != null && new Date(props.package.ends_at) <= new Date());
</script>

<template>
    <section class="grid gap-3 rounded-xl border border-line bg-card p-5" aria-labelledby="package-heading" data-testid="package-panel">
        <template v-if="package">
            <h2 id="package-heading" class="font-display-ar text-2xl leading-snug text-gold">باقة {{ package.name_ar || 'الدعوة' }}</h2>
            <ul class="grid gap-1 text-sm text-ink">
                <li v-for="line in includes(package.limits)" :key="line">{{ line }}</li>
            </ul>
            <p class="text-sm text-muted">{{ endsAt ? `${ended ? 'انتهت' : 'تنتهي'} الدعوة في ${endsAt}.` : 'لا تنتهي الدعوة.' }}</p>
            <p v-if="package.ends_before_wishes_close" class="text-sm text-rose" role="note">
                تنتهي الباقة قبل يوم الزفاف والثلاثين يوماً التي يكتب فيها الضيوف بعده.
            </p>
        </template>
        <template v-else>
            <h2 id="package-heading" class="font-display-ar text-2xl leading-snug text-gold">الباقات</h2>
            <p class="text-sm text-ink">
                جرّب كل المظاهر والخيارات في المعاينة كما تشاء. لتنشر الدعوة تحتاج إلى باقة، تُدفع مرة واحدة بالريال السعودي، وتفعّلها المنصة لك حالياً بعد الدفع.
            </p>
            <div class="grid gap-3 sm:grid-cols-3">
                <div v-for="offer in packages" :key="offer.slug" class="grid content-start gap-1 rounded-lg border border-line p-3">
                    <h3 class="font-display-ar text-lg text-gold">{{ offer.name_ar }}</h3>
                    <p class="text-sm font-bold text-ink" data-price>{{ offer.price_shown }}</p>
                    <ul class="grid gap-0.5 text-xs text-muted">
                        <li v-for="line in includes(offer.limits)" :key="line">{{ line }}</li>
                    </ul>
                </div>
            </div>
        </template>
    </section>
</template>

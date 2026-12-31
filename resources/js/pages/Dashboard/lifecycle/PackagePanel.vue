<script setup lang="ts">
import { computed } from 'vue';

import { canUpgrade as upgradable, includes } from '@/pages/Dashboard/packages';
import Card from '@/platform/Card.vue';
import type { ActivePackage, PricedOffer } from '@/types';

const props = defineProps<{
    /** The invitation's package, or null before it has one. */
    package: ActivePackage | null;
    /** The packages sold now, cheapest first. */
    packages: PricedOffer[];
    /** Whether guests' attachments are removed after the period. */
    retention: boolean;
}>();

const endsAt = computed(() =>
    props.package?.ends_at
        ? new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'long' }).format(new Date(props.package.ends_at))
        : null,
);
const paidFor = computed(() => (props.package?.price ?? 1) > 0);
const canUpgrade = computed(() => upgradable(props.package, props.packages));
const ended = computed(() => props.package?.ends_at != null && new Date(props.package.ends_at) <= new Date());
</script>

<template>
    <Card id="package" class="scroll-mt-4" aria-labelledby="package-heading" data-testid="package-panel">
        <template v-if="package">
            <h2 id="package-heading" class="text-xl leading-snug font-bold">باقة {{ package.name_ar || 'الدعوة' }}</h2>
            <ul class="grid gap-1 text-sm text-ui-text">
                <li v-for="line in includes(package.limits, false)" :key="line">{{ line }}</li>
            </ul>
            <p class="text-sm text-ui-muted">{{ endsAt ? `${ended ? 'انتهت' : 'تنتهي'} الدعوة في ${endsAt}.` : 'لا تنتهي الدعوة.' }}</p>
            <p v-if="package.ends_before_wishes_close && !ended" class="text-sm text-ui-danger" role="note">
                تنتهي الباقة قبل يوم الزفاف والثلاثين يوماً التي يكتب فيها الضيوف بعده.
            </p>
            <p v-if="ended" class="text-sm text-ui-text">
                رسائل ضيوفك محفوظة هنا. لتعود الدعوة إليهم اشترِ باقة من جديد، فتبدأ مدة جديدة بسعرها الكامل.
            </p>
            <p v-else-if="canUpgrade" class="text-xs text-ui-muted">
                يمكن الترقية إلى باقة أعلى بفرق السعر{{ package.ends_at ? '، وتبقى المدة محسوبة من أول تفعيل' : '' }}.
            </p>
        </template>
        <template v-else>
            <h2 id="package-heading" class="text-xl leading-snug font-bold">الباقات</h2>
            <p class="text-sm text-ui-text">
                جرّب كل المظاهر والخيارات في المعاينة كما تشاء. لتنشر الدعوة تحتاج إلى باقة، تُدفع مرة واحدة بالريال السعودي، وتفعّلها المنصة لك حالياً بعد الدفع.
            </p>
            <div class="grid gap-3 sm:grid-cols-3">
                <div v-for="offer in packages" :key="offer.slug" class="grid content-start gap-1 rounded-lg bg-ui-surface p-3">
                    <h3 class="text-lg font-bold">{{ offer.name_ar }}</h3>
                    <p class="text-sm font-bold text-ui-text">{{ offer.price_shown }}</p>
                    <ul class="grid gap-0.5 text-xs text-ui-muted">
                        <li v-for="line in includes(offer.limits)" :key="line">{{ line }}</li>
                    </ul>
                </div>
            </div>
        </template>
        <p v-if="paidFor" class="text-xs text-ui-muted" data-testid="package-rules">
            تُسترد قيمة الباقة كاملة خلال 7 أيام من تفعيلها إن لم تُنشر الدعوة. عند الاسترداد أو الإلغاء تُحجب الدعوة عن الضيوف، ولا يُحذف شيء.
        </p>
        <p v-if="retention && package?.ends_at" class="text-xs text-ui-muted" data-testid="retention-rules">
            بعد انتهاء مدة الدعوة بتسعين يوماً تُحذف الصور والرسائل الصوتية والفيديو التي أرفقها الضيوف، بعد رسالة إلى بريدك قبل ذلك بأربعة عشر يوماً على الأقل لتنزيلها. تبقى أسماء الضيوف ورسائلهم وصورة الدعوة، وإن بدأت مدة جديدة بباقة جديدة فلا يُحذف شيء.
        </p>
    </Card>
</template>

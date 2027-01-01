<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, nextTick, ref } from 'vue';

import { occasions } from '@/occasions';
import Badge from '@/platform/Badge.vue';
import { fieldClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import type { InvitationCard, NextStep } from '@/types';

/* One invitation in the list: its link preview picture, names, wedding day, state and last change, what it needs
   next and the action its state calls for. */
const props = defineProps<{ invitation: InvitationCard }>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const address = computed(() => props.invitation.url.replace(/^https?:\/\//, ''));
const published = computed(() => props.invitation.state === 'published');
const designing = computed(() => props.invitation.next === 'details' || props.invitation.next === 'theme');

const dayName = occasions[props.invitation.occasion].day;
const nextSteps: Record<NextStep, string> = {
    details: 'اكتب تفاصيل الحفل واعتمدها لتظهر في الدعوة.',
    theme: 'اختر مظهراً تشمله باقة الدعوة.',
    package: 'جاهزة للمعاينة. اطلب باقة لتنشرها.',
    renew: 'انتهت مدتها. تحتاج إلى باقة جديدة لتعود إلى الضيوف.',
    publish: 'كل شيء جاهز. انشرها ليفتحها ضيوفك.',
    restore: 'مؤرشفة. أعدها من الإعدادات لتنشرها من جديد.',
    wishes: 'رسائل من ضيوفك بانتظار موافقتك.',
    share: 'منشورة. أرسل رابطها إلى ضيوفك.',
    keepsake: `مضى ${dayName}. تهاني ضيوفك بانتظارك.`,
};

// The wedding day is a date on the calendar, not a moment, so it is read and shown in UTC.
const day = computed(() =>
    props.invitation.day
        ? new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(props.invitation.day))
        : null,
);
const changed = computed(() =>
    new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'long' }).format(new Date(props.invitation.updated_at)),
);

const copied = ref(false);
let copiedTimer: number | undefined;
// Some browsers refuse the clipboard; the whole link is then shown in a field, selected for copying by hand.
const refused = ref(false);
const field = ref<HTMLInputElement | null>(null);

async function copy() {
    try {
        await navigator.clipboard.writeText(props.invitation.url);
        copied.value = true;
        refused.value = false;
        window.clearTimeout(copiedTimer);
        copiedTimer = window.setTimeout(() => (copied.value = false), 2500);
    } catch {
        refused.value = true;
        await nextTick();
        selectLink();
    }
}

// select() alone doesn't select a read-only field on iOS.
function selectLink() {
    field.value?.focus();
    field.value?.setSelectionRange(0, props.invitation.url.length);
}

const announcement = computed(() =>
    copied.value ? 'نُسخ الرابط. ألصقه حيث تشاء.' : refused.value ? 'لم يسمح المتصفح بالنسخ. الرابط محدد في الحقل أعلاه، فانسخه يدوياً.' : '',
);
</script>

<template>
    <Card as="article" class="content-start" data-testid="invitation-card" :data-next="invitation.next">
        <img
            :src="invitation.card_url"
            alt=""
            width="1200"
            height="630"
            loading="lazy"
            decoding="async"
            class="aspect-[1200/630] h-auto w-full rounded-lg bg-ui-surface object-cover"
        />
        <div class="grid min-w-0 gap-1">
            <h2 class="text-xl leading-snug font-bold wrap-anywhere">
                <Link
                    :href="base"
                    class="inline-flex min-h-11 items-center rounded-lg hover:text-ui-primary hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                    ><span>{{ invitation.groom }} <span class="text-ui-accent">و</span> {{ invitation.bride }}</span></Link
                >
            </h2>
            <p class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-ui-muted">
                <Badge :state="invitation.state" />
                <span data-testid="card-day">{{ day ?? `لم يُحدَّد ${dayName} بعد` }}</span>
            </p>
            <p dir="ltr" class="justify-self-start text-sm text-ui-muted wrap-anywhere">{{ address }}</p>
            <p class="text-sm text-ui-muted">
                آخر تعديل <time :datetime="invitation.updated_at" class="tabular-nums">{{ changed }}</time>
            </p>
        </div>
        <p class="text-sm" data-testid="card-next">{{ nextSteps[invitation.next] }}</p>
        <div class="flex flex-wrap items-center gap-2">
            <Button v-if="designing" variant="secondary" :href="`${base}/edit`">أكمل التصميم</Button>
            <Button v-else-if="published" variant="secondary" @click="copy">{{ copied ? 'نُسخ الرابط' : 'انسخ الرابط' }}</Button>
            <Button :variant="designing || published ? 'tertiary' : 'secondary'" :href="base">إدارة الدعوة</Button>
        </div>
        <label v-if="refused" class="grid gap-1.5 text-sm font-medium" :for="`link-${invitation.slug}`">
            رابط الدعوة
            <input :id="`link-${invitation.slug}`" ref="field" :value="invitation.url" dir="ltr" readonly :class="fieldClass" @focus="selectLink" />
        </label>
        <p v-if="published" class="text-sm" :class="copied ? 'text-ui-success' : 'text-ui-muted'" role="status" aria-live="polite">{{ announcement }}</p>
    </Card>
</template>

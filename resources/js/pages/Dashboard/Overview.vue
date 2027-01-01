<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import InvitationLayout from '@/layouts/InvitationLayout.vue';
import { answersCount, peopleComingCount } from '@/pages/Dashboard/counts';
import SharePanel from '@/pages/Dashboard/lifecycle/SharePanel.vue';
import StatePanel from '@/pages/Dashboard/lifecycle/StatePanel.vue';
import RsvpLimitNotice from '@/pages/Dashboard/RsvpLimitNotice.vue';
import { buttonClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import type { InvitationSummary, RsvpStatistics, Wish } from '@/types';

type NextStep = 'details' | 'theme' | 'package' | 'renew' | 'publish' | 'restore' | 'wishes' | 'share' | 'keepsake';

const props = defineProps<{
    customer: string;
    invitation: InvitationSummary;
    /** Whether the invitation can ask for a package on the Package tab now, to upgrade from the RSVP limit. */
    has_offers: boolean;
    /** The one thing the invitation needs next, as the server names it. */
    next_step: NextStep;
    publishing_problems: string[];
    can_take_offline: boolean;
    /** Present while guests can open the invitation. */
    share: { url: string; message: string } | null;
    /** The invitation's totals. */
    counts: Record<'all' | 'pending' | 'with_media', number>;
    /** The latest wishes waiting for the couple's approval. */
    waiting: Wish[];
    /** The guests' answers, once the couple take RSVPs or have any. */
    rsvps: RsvpStatistics | null;
    /** The wedding's time zone, or UTC when it doesn't read. */
    time_zone: string;
}>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const answers = computed(() => answersCount(props.rsvps?.answers ?? 0));
const peopleComing = computed(() => peopleComingCount(props.rsvps?.people ?? 0));

const steps = computed<Record<NextStep, { text: string; action?: string; href?: string }>>(() => ({
    details: { text: 'اكتب أسماءكما وتاريخ الحفل وبرنامجه، واعتمدها لتظهر في دعوتك.', action: 'أكمل التصميم', href: `${base.value}/edit` },
    theme: { text: 'المظهر المختار ليس في باقة دعوتك. اختر مظهراً تشمله باقتها.', action: 'اختر مظهراً', href: `${base.value}/edit` },
    package: { text: 'دعوتك جاهزة للمعاينة. لتنشرها تحتاج إلى باقة، تطلبها من «الباقة».', action: 'اطلب باقة', href: `${base.value}/package#packages` },
    renew: { text: 'انتهت مدة الدعوة، فلم تعد تصل إلى الضيوف. لتعود إليهم تحتاج إلى باقة جديدة.', action: 'اطلب باقة جديدة', href: `${base.value}/package#packages` },
    publish: { text: 'كل شيء جاهز. انشر الدعوة من «حالة الدعوة» أدناه ليفتحها ضيوفك.' },
    restore: { text: 'الدعوة مؤرشفة. أعدها من الأرشيف لتنشرها من جديد.', action: 'الإعدادات', href: `${base.value}/settings` },
    wishes: { text: 'رسائل من ضيوفك بانتظار موافقتك قبل أن تظهر في الدعوة.', action: 'راجع الرسائل', href: `${base.value}/wishes?status=pending` },
    share: { text: 'دعوتك منشورة. أرسل رابطها إلى ضيوفك.', action: 'شارك الدعوة', href: '#share' },
    keepsake: { text: 'مضى يوم الزفاف. اقرأ تهاني ضيوفك، ونزّلها مع مرفقاتها لتحتفظ بها.', action: 'تهاني الضيوف', href: `${base.value}/wishes` },
}));
const step = computed(() => steps.value[props.next_step]);

const sentAt = computed(
    () => new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'medium', timeStyle: 'short', timeZone: props.time_zone }),
);

const stripLink =
    'inline-flex min-h-11 items-center gap-1 rounded-lg hover:text-ui-primary hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <InvitationLayout :invitation="invitation" :customer="customer" tab="overview">
        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <section
                class="grid gap-3 rounded-xl border border-s-[3px] border-ui-divider border-s-ui-primary bg-ui-raised p-6"
                aria-labelledby="next-step-heading"
                data-testid="next-step"
                :data-step="next_step"
            >
                <h2 id="next-step-heading" class="text-xl leading-snug font-bold">الخطوة التالية</h2>
                <p>{{ step.text }}</p>
                <template v-if="step.href">
                    <!-- A plain link to the share panel on this page. -->
                    <a v-if="step.href.startsWith('#')" :href="step.href" :class="[buttonClass(), 'justify-self-start']">{{ step.action }}</a>
                    <Button v-else :href="step.href" class="justify-self-start">{{ step.action }}</Button>
                </template>
            </section>

            <StatePanel :invitation="invitation" :problems="publishing_problems" :can-take-offline="can_take_offline" />
            <SharePanel v-if="share" :url="share.url" :message="share.message" />

            <section class="grid gap-3" aria-label="أرقام الدعوة" data-testid="statistics-strip">
                <p class="flex flex-wrap items-center gap-x-2 text-ui-muted">
                    <Link :href="`${base}/wishes`" :class="stripLink"><b class="text-ui-text tabular-nums">{{ counts.all }}</b> تهنئة</Link>
                    <span aria-hidden="true">·</span>
                    <Link :href="`${base}/wishes?status=pending`" :class="stripLink"
                        ><b class="text-ui-text tabular-nums">{{ counts.pending }}</b> بانتظار الموافقة</Link
                    >
                    <span aria-hidden="true">·</span>
                    <Link :href="`${base}/wishes?with_media=true`" :class="stripLink" data-testid="strip-media"
                        ><b class="text-ui-text tabular-nums">{{ counts.with_media }}</b> بمرفق</Link
                    >
                    <template v-if="rsvps">
                        <span aria-hidden="true">·</span>
                        <Link :href="`${base}/rsvps`" :class="stripLink" data-testid="strip-rsvps"
                            >{{ answers.before }}<b v-if="answers.count !== null" class="text-ui-text tabular-nums">{{ answers.count }}</b
                            >{{ answers.after }}</Link
                        >
                        <template v-if="rsvps.answers > 0">
                            <span aria-hidden="true">·</span>
                            <Link :href="`${base}/rsvps`" :class="stripLink" data-testid="strip-people"
                                >{{ peopleComing.before }}<b v-if="peopleComing.count !== null" class="text-ui-text tabular-nums">{{ peopleComing.count }}</b
                                >{{ peopleComing.after }}</Link
                            >
                        </template>
                    </template>
                </p>
                <RsvpLimitNotice v-if="rsvps" :statistics="rsvps" :package-href="`${base}/package#packages`" :can-upgrade="has_offers" only-full />
            </section>

            <Card v-if="waiting.length" aria-labelledby="waiting-heading" data-testid="waiting-wishes">
                <h2 id="waiting-heading" class="text-xl leading-snug font-bold">أحدث الرسائل بانتظار موافقتك</h2>
                <ul class="grid gap-3">
                    <li v-for="wish in waiting" :key="wish.id" class="grid gap-1 rounded-lg border-s-[3px] border-ui-warning bg-ui-surface px-4 py-3">
                        <p class="line-clamp-3 wrap-anywhere whitespace-pre-wrap" dir="auto">{{ wish.message }}</p>
                        <p class="flex flex-wrap gap-x-3 text-sm text-ui-muted">
                            <b class="font-bold wrap-anywhere text-ui-text" dir="auto">{{ wish.name }}</b>
                            <time :datetime="wish.created_at" class="tabular-nums">{{ sentAt.format(new Date(wish.created_at)) }}</time>
                        </p>
                    </li>
                </ul>
                <Button variant="secondary" :href="`${base}/wishes?status=pending`" class="justify-self-start">
                    كل الرسائل بانتظار الموافقة ({{ counts.pending }})
                </Button>
            </Card>
        </main>
    </InvitationLayout>
</template>

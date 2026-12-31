<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import { attendingAnswersCount } from '@/pages/Dashboard/counts';
import Pagination from '@/pages/Dashboard/Pagination.vue';
import RsvpLimitNotice from '@/pages/Dashboard/RsvpLimitNotice.vue';
import SearchBox from '@/pages/Dashboard/SearchBox.vue';
import type { InvitationSummary, Paginated, Rsvp, RsvpStatistics } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    rsvps: Paginated<Rsvp>;
    /** The filter shown: those coming, those who declined, or `null` for all. */
    attending: boolean | null;
    /** The search shown, or an empty string. */
    q: string;
    statistics: RsvpStatistics;
    takes_rsvps: boolean;
    rsvps_open: boolean;
    /** Whether guests can open the invitation, so see the form once answers are on. */
    reaches_guests: boolean;
    /** The midnight that ends the wedding day where it takes place, or `null` when the day doesn't read. */
    closes_at: string | null;
    /** The wedding's time zone, or UTC when it doesn't read. */
    time_zone: string;
}>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);

function listHref(query: Record<string, string | undefined>) {
    const search = new URLSearchParams(Object.entries(query).filter((entry): entry is [string, string] => entry[1] !== undefined));

    return search.size ? `${base.value}/rsvps?${search}` : `${base.value}/rsvps`;
}

const attendingAnswers = computed(() => attendingAnswersCount(props.statistics.attending));
const attendingParam = computed(() => (props.attending === null ? undefined : String(props.attending)));

// Each filter keeps the search and starts again at the first page.
const filters = computed(() =>
    [
        { label: 'الكل', value: null, total: props.statistics.answers },
        { label: 'سيحضرون', value: true, total: props.statistics.attending },
        { label: 'اعتذروا', value: false, total: props.statistics.declined },
    ].map((filter) => ({
        ...filter,
        href: listHref({ attending: filter.value === null ? undefined : String(filter.value), q: props.q || undefined }),
    })),
);

const flash = computed(() => {
    const { rsvp, rsvps } = usePage().flash ?? {};
    if (rsvp === 'deleted') return 'حُذف الرد.';
    if (rsvps === 'on') return 'شُغّلت الردود: يرى الضيوف نموذج تأكيد الحضور في دعوتهم.';
    if (rsvps === 'on_once_published') return 'شُغّلت الردود: سيرى الضيوف نموذج تأكيد الحضور حين تُنشر دعوتك.';
    if (rsvps === 'off') return 'أُوقفت الردود: لم يعد الضيوف يرون نموذج تأكيد الحضور.';

    return null;
});

const answeredAt = computed(
    () =>
        new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', {
            dateStyle: 'medium',
            timeStyle: 'short',
            timeZone: props.time_zone,
        }),
);

// The wedding day itself, which ends at `closes_at`.
const weddingDay = computed(() => {
    if (!props.closes_at) return null;
    const lastMoment = new Date(new Date(props.closes_at).getTime() - 1000);

    return new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', { dateStyle: 'long', timeZone: props.time_zone }).format(lastMoment);
});

function toggle() {
    router.patch(`${base.value}/rsvp-settings`, { takes_rsvps: !props.takes_rsvps }, { preserveScroll: true });
}

function deleteRsvp(rsvp: Rsvp) {
    if (window.confirm(`حذف ردّ «${rsvp.name}» نهائياً؟`)) {
        router.delete(`${base.value}/rsvps/${rsvp.id}`, { preserveScroll: true });
    }
}

const button =
    'inline-flex min-h-11 cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const tile = 'grid min-w-0 content-start gap-0.5 rounded-xl border border-line bg-card p-3 sm:p-4';
</script>

<template>
    <PlatformLayout bare title="الحضور">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <div>
                    <h1 class="font-display-ar text-3xl leading-snug text-gold">
                        {{ invitation.groom }} <span class="text-xl text-rose">و</span> {{ invitation.bride }}
                    </h1>
                    <p class="text-sm text-muted">ردود الضيوف على الحضور</p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <Link :class="[button, 'text-gold']" :href="base">رسائل الضيوف</Link>
                    <Link :class="[button, 'text-gold']" :href="`${base}/edit`">تصميم الدعوة</Link>
                    <Link :class="[button, 'text-gold']" href="/dashboard">دعواتي</Link>
                </div>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <p v-if="flash" class="rounded-xl border border-line bg-card p-3 text-sm text-gold" role="status" data-testid="rsvps-flash">
                {{ flash }}
            </p>

            <section class="grid gap-3 rounded-xl border border-line bg-card p-5" aria-labelledby="rsvp-switch-heading">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 id="rsvp-switch-heading" class="font-display-ar text-2xl leading-snug text-gold">تأكيد الحضور</h2>
                    <button
                        type="button"
                        role="switch"
                        :aria-checked="takes_rsvps"
                        aria-labelledby="rsvp-switch-heading"
                        data-testid="rsvp-switch"
                        class="inline-flex h-11 w-16 flex-none cursor-pointer items-center justify-center rounded-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                        @click="toggle"
                    >
                        <span
                            class="relative h-8 w-14 rounded-full border border-gold transition-colors"
                            :class="takes_rsvps ? 'bg-gold' : 'bg-paper'"
                            aria-hidden="true"
                        >
                            <span
                                class="absolute top-1/2 size-6 -translate-y-1/2 rounded-full transition-[inset-inline-start]"
                                :class="takes_rsvps ? 'start-7 bg-card' : 'start-1 bg-gold'"
                            ></span>
                        </span>
                    </button>
                </div>
                <p class="text-sm text-ink" data-testid="rsvp-state">
                    <template v-if="!takes_rsvps">الردود متوقفة. شغّلها ليرى الضيوف نموذج تأكيد الحضور في دعوتهم.</template>
                    <template v-else-if="!rsvps_open">أُغلقت الردود بنهاية يوم الزفاف.</template>
                    <template v-else-if="!reaches_guests">الردود مشغّلة، وسيرى الضيوف نموذج تأكيد الحضور حين تُنشر دعوتك.</template>
                    <template v-else-if="weddingDay">تُغلق الردود بنهاية يوم الزفاف، {{ weddingDay }}.</template>
                    <template v-else>الردود مفتوحة.</template>
                </p>
                <p class="text-xs text-muted">يُطلب من الضيوف الاسم والحضور أو الاعتذار وعدد الحاضرين، ولا يرى أحد منهم ردود غيره.</p>
            </section>

            <section class="grid grid-cols-3 gap-2 sm:gap-3" aria-label="إحصاءات الردود" data-testid="rsvp-statistics">
                <div :class="tile">
                    <span class="text-sm text-muted">الردود</span>
                    <b class="text-2xl text-ink tabular-nums" data-testid="stat-answers">{{ statistics.answers }}</b>
                    <span v-if="statistics.limit !== null" class="text-xs text-muted">من <span class="tabular-nums">{{ statistics.limit }}</span> في باقتك</span>
                </div>
                <div :class="tile">
                    <span class="text-sm text-muted">سيحضرون</span>
                    <b class="text-2xl text-sage tabular-nums" data-testid="stat-people">{{ statistics.people }}</b>
                    <span class="text-xs text-muted" data-testid="stat-attending-answers"
                        >{{ attendingAnswers.before }}<span v-if="attendingAnswers.count !== null" class="tabular-nums">{{ attendingAnswers.count }}</span
                        >{{ attendingAnswers.after }}</span
                    >
                </div>
                <div :class="tile">
                    <span class="text-sm text-muted">اعتذروا</span>
                    <b class="text-2xl text-rose tabular-nums" data-testid="stat-declined">{{ statistics.declined }}</b>
                </div>
            </section>

            <RsvpLimitNotice :statistics="statistics" :package-href="`${base}#package`" />

            <section id="rsvp-answers" class="grid scroll-mt-4 gap-3" aria-label="الردود">
                <p class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                    <!-- A plain link, so the browser downloads the file rather than Inertia fetching it. -->
                    <a
                        :href="`${base}/rsvps/export`"
                        class="inline-flex min-h-11 items-center justify-center rounded-full border border-gold px-4.5 text-sm font-medium whitespace-nowrap text-gold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                        data-testid="export-rsvps"
                        >تنزيل الردود (CSV)</a
                    >
                    <span class="text-xs text-muted">يضم الملف كل الردود، مهما كانت التصفية أو البحث.</span>
                </p>
                <SearchBox
                    :href="`${base}/rsvps`"
                    :q="q"
                    :keep="{ attending: attendingParam }"
                    label="ابحث في الأسماء والملاحظات"
                    placeholder="اسم أو جزء من ملاحظة"
                />
                <nav class="flex flex-wrap gap-2" aria-label="تصفية الردود">
                    <Link
                        v-for="filter in filters"
                        :key="filter.label"
                        :href="filter.href"
                        preserve-scroll
                        :aria-current="attending === filter.value ? 'page' : undefined"
                        class="inline-flex min-h-11 items-center gap-2 rounded-full border px-4 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                        :class="attending === filter.value ? 'border-gold bg-gold text-card' : 'border-line bg-card text-muted'"
                    >
                        {{ filter.label }}
                        <b class="font-bold tabular-nums" :class="attending === filter.value ? 'text-card' : 'text-ink'">{{ filter.total }}</b>
                    </Link>
                </nav>
            </section>

            <!-- Always there, so screen readers announce the count as it changes; out of sight with no search. -->
            <!-- The term is in it, so a second search with the same count is still announced; a search that finds nothing
                 shows only the empty message below. -->
            <p role="status" class="text-sm text-muted" :class="q && rsvps.total ? '' : 'sr-only'" data-testid="search-results">
                <template v-if="q">
                    النتائج عن «<span dir="auto">{{ q }}</span>»: <span class="tabular-nums">{{ rsvps.total }}</span>
                </template>
            </p>
            <p v-if="!rsvps.data.length" class="rounded-lg border border-dashed border-line p-7 text-center text-muted" data-testid="rsvps-empty">
                <template v-if="q">لا توجد ردود فيها «<span dir="auto">{{ q }}</span>».</template>
                <template v-else-if="attending !== null">لا توجد ردود هنا.</template>
                <template v-else>لا توجد ردود بعد.</template>
            </p>

            <div class="grid gap-3" data-testid="rsvp-list">
                <article
                    v-for="rsvp in rsvps.data"
                    :key="rsvp.id"
                    class="grid min-w-0 gap-2 rounded-lg border border-s-[3px] border-line bg-card px-4.5 py-4"
                    :class="rsvp.attending ? 'border-s-sage' : 'border-s-rose'"
                >
                    <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                        <div class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1.5">
                            <b class="font-bold wrap-anywhere text-gold" dir="auto">{{ rsvp.name }}</b>
                            <span
                                class="rounded-full px-2.5 py-px text-xs"
                                :class="rsvp.attending ? 'bg-sage-wash text-sage' : 'bg-rose-wash text-rose'"
                            >
                                <template v-if="rsvp.attending">سيحضر · <span class="tabular-nums">{{ rsvp.guests }}</span></template>
                                <template v-else>اعتذر</template>
                            </span>
                        </div>
                        <button
                            type="button"
                            class="min-h-11 min-w-11 cursor-pointer rounded-full px-3 text-sm font-medium text-rose underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                            @click="deleteRsvp(rsvp)"
                        >
                            حذف
                        </button>
                    </div>
                    <p v-if="rsvp.note" class="wrap-anywhere whitespace-pre-wrap" dir="auto">{{ rsvp.note }}</p>
                    <p class="flex flex-wrap gap-x-3 text-sm text-muted">
                        <span>
                            ردّ في
                            <time :datetime="rsvp.created_at" class="tabular-nums">{{ answeredAt.format(new Date(rsvp.created_at)) }}</time>
                        </span>
                        <span v-if="rsvp.updated_at !== rsvp.created_at">
                            وعدّله في
                            <time :datetime="rsvp.updated_at" class="tabular-nums">{{ answeredAt.format(new Date(rsvp.updated_at)) }}</time>
                        </span>
                    </p>
                </article>
            </div>

            <Pagination :page="rsvps" label="صفحات الردود" scroll-to="rsvp-answers" />
        </main>
    </PlatformLayout>
</template>

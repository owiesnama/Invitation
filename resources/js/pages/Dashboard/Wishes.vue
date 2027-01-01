<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed } from 'vue';

import WishMedia from '@/components/WishMedia.vue';
import InvitationLayout from '@/layouts/InvitationLayout.vue';
import { occasions } from '@/occasions';
import Pagination from '@/pages/Dashboard/Pagination.vue';
import SearchBox from '@/pages/Dashboard/SearchBox.vue';
import { buttonClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import type { InvitationSummary, Paginated, Wish, WishStatus } from '@/types';

const props = defineProps<{
    customer: string;
    invitation: InvitationSummary;
    wishes: Paginated<Wish>;
    /** The invitation's totals, whatever the filters. */
    counts: Record<'all' | 'private' | 'with_media' | WishStatus, number>;
    /** The wedding's time zone, or UTC when it doesn't read. */
    time_zone: string;
    status: WishStatus | null;
    private: boolean;
    /** Only wishes with a photo, voice note or video. */
    with_media: boolean;
    /** The search shown, or an empty string. */
    q: string;
}>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const list = computed(() => `${base.value}/wishes`);

function listHref(query: Record<string, string | undefined>) {
    const search = new URLSearchParams(Object.entries(query).filter((entry): entry is [string, string] => entry[1] !== undefined));

    return search.size ? `${list.value}?${search}` : list.value;
}

const activeTab = computed(() => (props.private ? 'private' : props.status));
const tabQuery = (tab: string | null) => (tab === 'private' ? { private: 'true' } : { status: tab ?? undefined });
const withMediaParam = computed(() => (props.with_media ? 'true' : undefined));

// Each tab keeps the search and the attachment filter, and starts again at the first page.
const tabs = computed(() =>
    [
        { label: 'الكل', value: null, total: props.counts.all },
        { label: 'الخاصة', value: 'private', total: props.counts.private },
        { label: 'بانتظار الموافقة', value: 'pending', total: props.counts.pending },
        { label: 'المعروضة', value: 'approved', total: props.counts.approved },
        { label: 'المرفوضة', value: 'rejected', total: props.counts.rejected },
    ].map((tab) => ({ ...tab, href: listHref({ ...tabQuery(tab.value), with_media: withMediaParam.value, q: props.q || undefined }) })),
);

const mediaToggle = computed(() =>
    listHref({ ...tabQuery(activeTab.value), with_media: props.with_media ? undefined : 'true', q: props.q || undefined }),
);
const filtered = computed(() => Boolean(props.q || props.with_media || activeTab.value));

const privateLabel = computed(() => (occasions[props.invitation.occasion].honoree ? 'خاصة · لأصحاب الدعوة فقط' : 'خاصة · للعروسين فقط'));
const PRIVATE_BADGE = 'border-ui-control bg-ui-raised text-ui-text';

const labels: Record<WishStatus, string> = {
    pending: 'بانتظار الموافقة',
    approved: 'معروضة',
    rejected: 'مرفوضة',
};

const edges: Record<WishStatus, string> = {
    pending: 'border-s-ui-warning',
    approved: 'border-s-ui-success',
    rejected: 'border-s-ui-danger',
};

const badges: Record<WishStatus, string> = {
    pending: 'border-transparent bg-ui-warning-wash text-ui-warning',
    approved: 'border-transparent bg-ui-success-wash text-ui-success',
    rejected: 'border-transparent bg-ui-danger-wash text-ui-danger',
};

const sentAt = computed(
    () =>
        new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', {
            dateStyle: 'medium',
            timeStyle: 'short',
            timeZone: props.time_zone,
        }),
);

function approveWish(wish: Wish) {
    moderate(wish, 'approved');
}

function rejectWish(wish: Wish) {
    moderate(wish, 'rejected');
}

function moderate(wish: Wish, status: WishStatus) {
    router.patch(`${base.value}/wishes/${wish.id}`, { status }, { preserveScroll: true });
}

function approveMedia(wish: Wish) {
    moderateMedia(wish, 'approved');
}

function rejectMedia(wish: Wish) {
    moderateMedia(wish, 'rejected');
}

function moderateMedia(wish: Wish, status: WishStatus) {
    router.patch(`${base.value}/wishes/${wish.id}/media`, { status }, { preserveScroll: true });
}

function mediaUrl(wish: Wish) {
    return `${base.value}/wishes/${wish.id}/media?v=${encodeURIComponent(wish.updated_at)}`;
}

const mediaNames = { photo: 'صورة', audio: 'رسالة صوتية', video: 'فيديو' };

function deleteWish(wish: Wish) {
    if (window.confirm('حذف هذه الرسالة نهائياً؟')) {
        router.delete(`${base.value}/wishes/${wish.id}`, { preserveScroll: true });
    }
}

const badge = 'rounded-full border px-2.5 py-px text-sm';
const chip =
    'inline-flex min-h-11 items-center gap-2 rounded-lg border px-3.5 text-base focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
const chipShown = 'border-ui-primary border-b-[3px] bg-ui-primary-wash font-bold text-ui-primary';
const chipHidden = 'border-ui-control bg-ui-raised text-ui-text hover:bg-ui-primary-wash';
</script>

<template>
    <InvitationLayout :invitation="invitation" :customer="customer" tab="guests">
        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <div>
                <h2 class="text-xl leading-snug font-bold">الضيوف</h2>
                <p class="text-ui-muted">رسائل وتهاني الضيوف، تعرض منها ما توافق عليه في الدعوة.</p>
            </div>

            <section id="wishes" class="grid scroll-mt-4 gap-3" aria-label="رسائل الضيوف">
                <p class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                    <!-- A plain link, so the browser downloads the file rather than Inertia fetching it. -->
                    <a :href="`${base}/wishes/export`" :class="buttonClass('secondary')" data-testid="export-wishes">تنزيل التهاني (CSV)</a>
                    <span class="text-sm text-ui-muted">يضم الملف كل التهاني، مهما كانت التصفية أو البحث.</span>
                </p>
                <SearchBox
                    :href="list"
                    :q="q"
                    :keep="{ ...tabQuery(activeTab), with_media: withMediaParam }"
                    label="ابحث في الأسماء والرسائل"
                    placeholder="اسم أو جزء من رسالة"
                />
                <nav class="flex flex-wrap gap-2" aria-label="تصفية الرسائل">
                    <Link
                        v-for="tab in tabs"
                        :key="tab.label"
                        :href="tab.href"
                        preserve-scroll
                        :aria-current="activeTab === tab.value ? 'page' : undefined"
                        :class="[chip, activeTab === tab.value ? chipShown : chipHidden]"
                    >
                        {{ tab.label }}
                        <b class="font-bold tabular-nums">{{ tab.total }}</b>
                    </Link>
                    <Link
                        :href="mediaToggle"
                        preserve-scroll
                        :aria-current="with_media ? 'true' : undefined"
                        :class="[chip, 'border-dashed', with_media ? chipShown : chipHidden]"
                        data-testid="media-filter"
                    >
                        <span v-if="with_media" aria-hidden="true">✓</span>
                        بمرفق فقط
                        <b class="font-bold tabular-nums">{{ counts.with_media }}</b>
                    </Link>
                </nav>
            </section>

            <!-- Always there, so screen readers announce the count as it changes; out of sight with no search. -->
            <!-- The term is in it, so a second search with the same count is still announced; a search that finds nothing
                 shows only the empty message below. -->
            <p role="status" class="text-sm text-ui-muted" :class="q && wishes.total ? '' : 'sr-only'" data-testid="search-results">
                <template v-if="q">
                    النتائج عن «<span dir="auto">{{ q }}</span>»: <span class="tabular-nums">{{ wishes.total }}</span>
                </template>
            </p>
            <p v-if="!wishes.data.length" class="rounded-xl bg-ui-raised p-7 text-center text-ui-muted" data-testid="wishes-empty">
                <template v-if="q">لا توجد رسائل فيها «<span dir="auto">{{ q }}</span>».</template>
                <template v-else-if="filtered">لا توجد رسائل هنا.</template>
                <template v-else>لا توجد رسائل هنا بعد.</template>
            </p>

            <!-- The guests' attachments are drawn by the component their wall uses, here in the platform's colours. -->
            <div class="ui-guest-components grid gap-3" data-testid="wish-list">
                <article
                    v-for="wish in wishes.data"
                    :key="wish.id"
                    class="grid min-w-0 gap-3 rounded-xl border border-s-[3px] border-ui-divider bg-ui-raised px-4.5 py-4"
                    :class="wish.message_is_public ? edges[wish.status] : 'border-s-ui-control'"
                >
                    <p class="text-[17px] wrap-anywhere whitespace-pre-wrap" dir="auto">{{ wish.message }}</p>
                    <section v-if="wish.media_kind" class="grid gap-2.5 rounded-lg bg-ui-surface p-3" :aria-label="mediaNames[wish.media_kind]">
                        <WishMedia :kind="wish.media_kind" :url="mediaUrl(wish)" :label="mediaNames[wish.media_kind]" />
                        <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                            <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-sm text-ui-muted">
                                <span>{{ mediaNames[wish.media_kind] }}</span>
                                <span :class="[badge, wish.media_is_public ? badges[wish.media_status] : PRIVATE_BADGE]">
                                    {{ wish.media_is_public ? labels[wish.media_status] : privateLabel }}
                                </span>
                            </div>
                            <div class="flex flex-wrap items-center gap-1.5">
                                <Button v-if="wish.media_is_public && wish.media_status !== 'approved'" @click="approveMedia(wish)">موافقة على المرفق</Button>
                                <Button v-if="wish.media_is_public && wish.media_status !== 'rejected'" variant="secondary" @click="rejectMedia(wish)">
                                    رفض المرفق
                                </Button>
                            </div>
                        </div>
                    </section>
                    <footer class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2.5">
                        <div class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1.5 text-sm text-ui-muted">
                            <b class="text-base font-bold wrap-anywhere text-ui-text" dir="auto">{{ wish.name }}</b>
                            <time :datetime="wish.created_at" class="tabular-nums">
                                {{ sentAt.format(new Date(wish.created_at)) }}
                            </time>
                            <span :class="[badge, wish.message_is_public ? badges[wish.status] : PRIVATE_BADGE]">
                                {{ wish.message_is_public ? labels[wish.status] : privateLabel }}
                            </span>
                        </div>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <Button v-if="wish.message_is_public && wish.status !== 'approved'" @click="approveWish(wish)">موافقة</Button>
                            <Button v-if="wish.message_is_public && wish.status !== 'rejected'" variant="secondary" @click="rejectWish(wish)">رفض</Button>
                            <Button variant="quiet-danger" class="min-w-11" @click="deleteWish(wish)">حذف</Button>
                        </div>
                    </footer>
                </article>
            </div>

            <Pagination :page="wishes" label="صفحات الرسائل" scroll-to="wishes" />

        </main>
    </InvitationLayout>
</template>

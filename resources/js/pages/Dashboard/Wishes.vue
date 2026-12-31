<script setup lang="ts">
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import WishMedia from '@/components/WishMedia.vue';
import PlatformLayout from '@/layouts/PlatformLayout.vue';
import { answersCount, peopleComingCount } from '@/pages/Dashboard/counts';
import AddressForm from '@/pages/Dashboard/lifecycle/AddressForm.vue';
import PackagePanel from '@/pages/Dashboard/lifecycle/PackagePanel.vue';
import Pagination from '@/pages/Dashboard/Pagination.vue';
import SharePanel from '@/pages/Dashboard/lifecycle/SharePanel.vue';
import StatePanel from '@/pages/Dashboard/lifecycle/StatePanel.vue';
import StoragePanel from '@/pages/Dashboard/lifecycle/StoragePanel.vue';
import { canUpgrade } from '@/pages/Dashboard/packages';
import RsvpLimitNotice from '@/pages/Dashboard/RsvpLimitNotice.vue';
import SearchBox from '@/pages/Dashboard/SearchBox.vue';
import { slugErrorMessage, wellFormedSlug } from '@/pages/Dashboard/slug';
import { buttonClass, fieldClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
import type { ActivePackage, InvitationSummary, Paginated, PricedOffer, RsvpStatistics, StorageUsage, Wish, WishStatus } from '@/types';

const props = defineProps<{
    customer: string;
    invitation: InvitationSummary;
    wishes: Paginated<Wish>;
    /** The invitation's totals, whatever the filters. */
    counts: Record<'all' | 'private' | 'with_media' | WishStatus, number>;
    /** The guests' answers, once the couple take RSVPs or have any. */
    rsvps: RsvpStatistics | null;
    /** What the invitation's files take, against the package's storage. */
    storage: StorageUsage;
    /** The wedding's time zone, or UTC when it doesn't read. */
    time_zone: string;
    status: WishStatus | null;
    private: boolean;
    /** Only wishes with a photo, voice note or video. */
    with_media: boolean;
    /** The search shown, or an empty string. */
    q: string;
    can_delete: boolean;
    /** Where a copy would be served, with `{slug}` for its address. */
    address: string;
    can_copy: boolean;
    can_take_offline: boolean;
    can_change_address: boolean;
    has_package: boolean;
    publishing_problems: string[];
    package: ActivePackage | null;
    packages: PricedOffer[];
    /** Present while guests can open the invitation. */
    share: { url: string; message: string } | null;
}>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const answers = computed(() => answersCount(props.rsvps?.answers ?? 0));
const peopleComing = computed(() => peopleComingCount(props.rsvps?.people ?? 0));

const deletion = useForm({ slug: '' });
const deletionError = computed(() => (deletion.errors.slug ? 'اكتب عنوان الدعوة كما هو.' : null));
const copying = useForm({ slug: '' });
const copyAddress = computed(() => props.address.replace('{slug}', copying.slug || 'your-names'));
const copyError = computed(() => slugErrorMessage(copying.errors.slug));

const anotherDeleted = computed(() => usePage().flash?.invitation === 'deleted');

function listHref(query: Record<string, string | undefined>) {
    const search = new URLSearchParams(Object.entries(query).filter((entry): entry is [string, string] => entry[1] !== undefined));

    return search.size ? `${base.value}?${search}` : base.value;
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

const PRIVATE_LABEL = 'خاصة · للعروسين فقط';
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

const stripLink =
    'inline-flex min-h-11 items-center gap-1 rounded-lg hover:text-ui-primary hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
const badge = 'rounded-full border px-2.5 py-px text-sm';
const chip =
    'inline-flex min-h-11 items-center gap-2 rounded-lg border px-3.5 text-base focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
const chipShown = 'border-ui-primary border-b-[3px] bg-ui-primary-wash font-bold text-ui-primary';
const chipHidden = 'border-ui-control bg-ui-raised text-ui-text hover:bg-ui-primary-wash';
</script>

<template>
    <PlatformLayout title="رسائل الضيوف" :customer="customer">
        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-6 pb-16">
            <div class="flex flex-wrap items-center justify-between gap-x-5 gap-y-3">
                <div>
                    <h1 class="text-3xl leading-snug font-bold wrap-anywhere">
                        {{ invitation.groom }} <span class="text-ui-accent">و</span> {{ invitation.bride }}
                    </h1>
                    <p class="text-ui-muted">رسائل وتهاني الضيوف</p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <Button variant="secondary" :href="`${base}/edit`">تصميم الدعوة</Button>
                    <Button variant="secondary" :href="`${base}/rsvps`">الحضور</Button>
                    <a v-if="invitation.state === 'published'" :class="buttonClass('secondary')" :href="invitation.url" target="_blank" rel="noopener"
                        >عرض الدعوة</a
                    >
                    <Button variant="tertiary" href="/dashboard/invitations/create">دعوة جديدة</Button>
                </div>
            </div>

            <Notice v-if="anotherDeleted" tone="success">حُذفت الدعوة الأخرى، وهذه دعوتك المتبقية.</Notice>
            <StatePanel :invitation="invitation" :problems="publishing_problems" :can-take-offline="can_take_offline" />
            <PackagePanel :package="package" :packages="packages" :retention="storage.retention" />
            <StoragePanel :storage="storage" :can-upgrade="canUpgrade(package, packages)" :time-zone="time_zone" />
            <SharePanel v-if="share" :url="share.url" :message="share.message" />
            <section class="grid gap-3" aria-label="أرقام الدعوة" data-testid="statistics-strip">
                <p class="flex flex-wrap items-center gap-x-2 text-ui-muted">
                    <Link :href="base" :class="stripLink"><b class="text-ui-text tabular-nums">{{ counts.all }}</b> تهنئة</Link>
                    <span aria-hidden="true">·</span>
                    <Link :href="`${base}?status=pending`" :class="stripLink"
                        ><b class="text-ui-text tabular-nums">{{ counts.pending }}</b> بانتظار الموافقة</Link
                    >
                    <span aria-hidden="true">·</span>
                    <Link :href="`${base}?with_media=true`" :class="stripLink" data-testid="strip-media"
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
                <RsvpLimitNotice v-if="rsvps" :statistics="rsvps" package-href="#package" only-full />
            </section>

            <section id="wishes" class="grid scroll-mt-4 gap-3" aria-label="رسائل الضيوف">
                <p class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                    <!-- A plain link, so the browser downloads the file rather than Inertia fetching it. -->
                    <a :href="`${base}/wishes/export`" :class="buttonClass('secondary')" data-testid="export-wishes">تنزيل التهاني (CSV)</a>
                    <span class="text-sm text-ui-muted">يضم الملف كل التهاني، مهما كانت التصفية أو البحث.</span>
                </p>
                <SearchBox
                    :href="base"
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
                                    {{ wish.media_is_public ? labels[wish.media_status] : PRIVATE_LABEL }}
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
                                {{ wish.message_is_public ? labels[wish.status] : PRIVATE_LABEL }}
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

            <AddressForm v-if="can_change_address" :invitation="invitation" :address="address" />

            <Card as="form" class="mt-8" @submit.prevent="copying.post(`${base}/copies`, { preserveScroll: true })">
                <h2 class="text-xl leading-snug font-bold">نسخ الدعوة</h2>
                <template v-if="can_copy">
                    <p>تبدأ النسخة بمظهر هذه الدعوة وألوانها وتفاصيلها ومسودتها وصورتها وموسيقاها، دون رسائل الضيوف. اختر لها عنواناً جديداً:</p>
                    <label class="grid gap-1.5 text-sm font-medium" for="copy_slug">
                        عنوان النسخة
                        <input
                            id="copy_slug"
                            v-model.trim="copying.slug"
                            dir="ltr"
                            autocomplete="off"
                            autocapitalize="none"
                            spellcheck="false"
                            maxlength="63"
                            required
                            :aria-invalid="copyError ? 'true' : undefined"
                            :class="fieldClass"
                            @input="(copying.slug = copying.slug.toLowerCase()), copying.clearErrors('slug')"
                        />
                    </label>
                    <p class="text-sm text-ui-muted">
                        رابط النسخة:
                        <span dir="ltr" class="text-ui-text">{{ copyAddress }}</span>
                    </p>
                    <p v-if="copying.slug && !wellFormedSlug(copying.slug)" class="-mt-1 text-sm text-ui-danger" role="alert">
                        استخدم حروفاً إنجليزية صغيرة وأرقاماً وشرطات فقط، من ٣ إلى ٦٣ حرفاً.
                    </p>
                    <p v-if="copyError" class="-mt-1 text-sm text-ui-danger" role="alert">{{ copyError }}</p>
                    <Button type="submit" variant="secondary" class="justify-self-start" :disabled="copying.processing || !wellFormedSlug(copying.slug)">
                        انسخ الدعوة
                    </Button>
                </template>
                <p v-else class="text-ui-muted">وصلت إلى أكبر عدد من الدعوات المتاح لحسابك. احذف دعوة لا تحتاجها لتنسخ هذه.</p>
            </Card>

            <Card v-if="can_delete" as="form" danger class="mt-8" @submit.prevent="deletion.delete(base, { preserveScroll: true })">
                <h2 class="text-xl leading-snug font-bold text-ui-danger">حذف الدعوة</h2>
                <p>
                    تُحذف الدعوة مع كل رسائل ضيوفها ومرفقاتهم، ويتوقف رابطها عن العمل، ولا يمكن التراجع. للتأكيد اكتب عنوانها:
                    <span dir="ltr" class="font-medium">{{ invitation.slug }}</span>
                </p>
                <p v-if="has_package" class="text-ui-danger">باقتها تُحذف معها ولا تُسترد، ولا تنتقل إلى دعوة أخرى.</p>
                <label class="grid gap-1.5 text-sm font-medium" for="delete_slug">
                    عنوان الدعوة
                    <input
                        id="delete_slug"
                        v-model.trim="deletion.slug"
                        dir="ltr"
                        autocomplete="off"
                        autocapitalize="none"
                        spellcheck="false"
                        required
                        :aria-invalid="deletionError ? 'true' : undefined"
                        :class="fieldClass"
                    />
                </label>
                <p v-if="deletionError" class="-mt-1 text-sm text-ui-danger" role="alert">{{ deletionError }}</p>
                <Button type="submit" variant="danger" class="justify-self-start" :disabled="deletion.processing">حذف الدعوة نهائياً</Button>
            </Card>
        </main>
    </PlatformLayout>
</template>

<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed } from 'vue';

import WishMedia from '@/components/WishMedia.vue';
import AdminLayout from '@/layouts/AdminLayout.vue';
import type { Wish, WishStatus } from '@/types';

const props = defineProps<{
    wishes: Wish[];
    counts: Record<'all' | WishStatus, number>;
    status: WishStatus | null;
}>();

const tabs = computed(() => [
    { label: 'الكل', value: null, total: props.counts.all, href: '/admin' },
    { label: 'بانتظار الموافقة', value: 'pending', total: props.counts.pending, href: '/admin?status=pending' },
    { label: 'المعروضة', value: 'approved', total: props.counts.approved, href: '/admin?status=approved' },
    { label: 'المرفوضة', value: 'rejected', total: props.counts.rejected, href: '/admin?status=rejected' },
]);

const labels: Record<WishStatus, string> = {
    pending: 'بانتظار الموافقة',
    approved: 'معروضة',
    rejected: 'مرفوضة',
};

const edges: Record<WishStatus, string> = {
    pending: 'border-s-gold-light',
    approved: 'border-s-sage',
    rejected: 'border-s-rose',
};

const badges: Record<WishStatus, string> = {
    pending: 'bg-gold-wash text-gold',
    approved: 'bg-sage-wash text-sage',
    rejected: 'bg-rose-wash text-rose',
};

const sentAt = new Intl.DateTimeFormat('ar-SA-u-ca-gregory-nu-latn', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Asia/Riyadh',
});

function approveWish(wish: Wish) {
    moderate(wish, 'approved');
}

function rejectWish(wish: Wish) {
    moderate(wish, 'rejected');
}

function moderate(wish: Wish, status: WishStatus) {
    router.patch(`/admin/wishes/${wish.id}`, { status }, { preserveScroll: true });
}

function approveMedia(wish: Wish) {
    moderateMedia(wish, 'approved');
}

function rejectMedia(wish: Wish) {
    moderateMedia(wish, 'rejected');
}

function moderateMedia(wish: Wish, status: WishStatus) {
    router.patch(`/admin/wishes/${wish.id}/media`, { status }, { preserveScroll: true });
}

function mediaUrl(wish: Wish) {
    return `/wishes/${wish.id}/media?v=${encodeURIComponent(wish.updated_at)}`;
}

const mediaNames = { photo: 'صورة', audio: 'رسالة صوتية', video: 'فيديو' };

function deleteWish(wish: Wish) {
    if (window.confirm('حذف هذه الرسالة نهائياً؟')) {
        router.delete(`/admin/wishes/${wish.id}`, { preserveScroll: true });
    }
}

const button =
    'inline-flex cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <AdminLayout title="رسائل الضيوف">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <div>
                    <h1 class="font-display-ar text-3xl leading-snug text-gold">
                        أويس <span class="text-xl text-rose">و</span> إسراء
                    </h1>
                    <p class="text-sm text-muted">رسائل وتهاني الضيوف</p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <a :class="[button, 'text-gold']" href="/" target="_blank" rel="noopener">عرض الدعوة</a>
                    <Link :class="[button, 'text-gold']" href="/admin/session" method="delete" as="button">خروج</Link>
                </div>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <nav class="flex flex-wrap gap-2" aria-label="تصفية الرسائل">
                <Link
                    v-for="tab in tabs"
                    :key="tab.label"
                    :href="tab.href"
                    :aria-current="status === tab.value ? 'page' : undefined"
                    class="inline-flex items-center gap-2 rounded-full border px-3.5 py-1.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                    :class="status === tab.value ? 'border-gold bg-gold text-card' : 'border-line bg-card text-muted'"
                >
                    {{ tab.label }}
                    <b class="font-bold tabular-nums" :class="status === tab.value ? 'text-card' : 'text-ink'">{{ tab.total }}</b>
                </Link>
            </nav>

            <p v-if="!wishes.length" class="rounded-lg border border-dashed border-line p-7 text-center text-muted">
                لا توجد رسائل هنا بعد.
            </p>

            <div class="grid gap-3">
                <article
                    v-for="wish in wishes"
                    :key="wish.id"
                    class="grid min-w-0 gap-3 rounded-lg border border-s-[3px] border-line bg-card px-4.5 py-4"
                    :class="edges[wish.status]"
                >
                    <p class="text-[17px] wrap-anywhere whitespace-pre-wrap" dir="auto">{{ wish.message }}</p>
                    <section
                        v-if="wish.media_kind"
                        class="grid gap-2.5 rounded-lg border border-dashed border-line p-3"
                        :aria-label="mediaNames[wish.media_kind]"
                    >
                        <WishMedia :kind="wish.media_kind" :url="mediaUrl(wish)" :label="mediaNames[wish.media_kind]" />
                        <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                            <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-sm text-muted">
                                <span>{{ mediaNames[wish.media_kind] }}</span>
                                <span class="rounded-full px-2.5 py-px text-xs" :class="badges[wish.media_status]">
                                    {{ labels[wish.media_status] }}
                                </span>
                            </div>
                            <div class="flex flex-wrap items-center gap-1.5">
                                <button
                                    v-if="wish.media_status !== 'approved'"
                                    type="button"
                                    :class="[button, 'bg-gold text-card']"
                                    @click="approveMedia(wish)"
                                >
                                    موافقة على المرفق
                                </button>
                                <button
                                    v-if="wish.media_status !== 'rejected'"
                                    type="button"
                                    :class="[button, 'text-gold']"
                                    @click="rejectMedia(wish)"
                                >
                                    رفض المرفق
                                </button>
                            </div>
                        </div>
                    </section>
                    <footer class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2.5">
                        <div class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1.5 text-sm text-muted">
                            <b class="font-bold wrap-anywhere text-gold" dir="auto">{{ wish.name }}</b>
                            <time :datetime="wish.created_at" class="tabular-nums">
                                {{ sentAt.format(new Date(wish.created_at)) }}
                            </time>
                            <span class="rounded-full px-2.5 py-px text-xs" :class="badges[wish.status]">
                                {{ labels[wish.status] }}
                            </span>
                        </div>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button
                                v-if="wish.status !== 'approved'"
                                type="button"
                                :class="[button, 'bg-gold text-card']"
                                @click="approveWish(wish)"
                            >
                                موافقة
                            </button>
                            <button
                                v-if="wish.status !== 'rejected'"
                                type="button"
                                :class="[button, 'text-gold']"
                                @click="rejectWish(wish)"
                            >
                                رفض
                            </button>
                            <button
                                type="button"
                                class="cursor-pointer rounded-full px-2 py-1.5 text-sm font-medium text-rose underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                                @click="deleteWish(wish)"
                            >
                                حذف
                            </button>
                        </div>
                    </footer>
                </article>
            </div>
        </main>
    </AdminLayout>
</template>

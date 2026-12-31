<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import StateBadge from '@/pages/Dashboard/lifecycle/StateBadge.vue';
import type { InvitationSummary } from '@/types';

defineProps<{ invitations: InvitationSummary[]; customer: string }>();

const deleted = computed(() => usePage().flash?.invitation === 'deleted');

const button =
    'rounded-full border border-line bg-card px-4 py-1.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <PlatformLayout bare title="دعواتي">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <h1 class="font-display-ar text-3xl leading-snug text-gold">دعواتي</h1>
                <div class="flex flex-wrap gap-2">
                    <Link :class="[button, 'text-gold']" href="/dashboard/invitations/create">دعوة جديدة</Link>
                    <Link :class="[button, 'text-gold']" href="/account">حسابي</Link>
                    <Link :class="[button, 'text-gold']" href="/session" method="delete" as="button">خروج</Link>
                </div>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-3 px-4 pt-5 pb-16">
            <p v-if="deleted" class="rounded-xl border border-line bg-card p-3 text-sm text-gold" role="status">حُذفت الدعوة.</p>
            <section v-if="invitations.length === 0" class="grid gap-3 rounded-xl border border-line bg-card p-6 text-center">
                <h2 class="font-display-ar text-2xl text-gold">أهلاً {{ customer }}</h2>
                <p class="text-muted">حسابك جاهز. أنشئ دعوتك الأولى، ثم اختر مظهرها واكتب تفاصيل حفلك وشارك رابطها مع ضيوفك.</p>
                <Link
                    href="/dashboard/invitations/create"
                    class="justify-self-center rounded-full border border-gold bg-gold px-5 py-2 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                >
                    أنشئ دعوتك الأولى
                </Link>
            </section>

            <article
                v-for="invitation in invitations"
                :key="invitation.slug"
                class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-card p-4"
            >
                <div>
                    <div class="flex flex-wrap items-center gap-2">
                        <h2 class="font-display-ar text-2xl text-gold">
                            {{ invitation.groom }} <span class="text-lg text-rose">و</span> {{ invitation.bride }}
                        </h2>
                        <StateBadge :state="invitation.state" />
                    </div>
                    <a
                        v-if="invitation.state === 'published'"
                        :href="invitation.url"
                        dir="ltr"
                        class="text-sm text-muted underline"
                        target="_blank"
                        rel="noopener"
                    >
                        {{ invitation.url.replace(/^https?:\/\//, '') }}
                    </a>
                    <p v-else dir="ltr" class="text-sm text-muted">{{ invitation.url.replace(/^https?:\/\//, '') }}</p>
                </div>
                <Link :class="[button, 'text-gold']" :href="`/dashboard/invitations/${invitation.slug}`">إدارة الدعوة</Link>
            </article>
        </main>
    </PlatformLayout>
</template>

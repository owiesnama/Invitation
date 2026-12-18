<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';
import type { InvitationSummary } from '@/types';

defineProps<{ invitations: InvitationSummary[]; customer: string }>();

const button =
    'rounded-full border border-line bg-card px-4 py-1.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <AdminLayout title="دعواتي">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <h1 class="font-display-ar text-3xl leading-snug text-gold">دعواتي</h1>
                <div class="flex flex-wrap gap-2">
                    <Link :class="[button, 'text-gold']" href="/account">حسابي</Link>
                    <Link :class="[button, 'text-gold']" href="/session" method="delete" as="button">خروج</Link>
                </div>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-3 px-4 pt-5 pb-16">
            <section v-if="invitations.length === 0" class="grid gap-3 rounded-xl border border-line bg-card p-6 text-center">
                <h2 class="font-display-ar text-2xl text-gold">أهلاً {{ customer }}</h2>
                <p class="text-muted">
                    حسابك جاهز. قريباً تستطيع من هنا إنشاء دعوتك الأولى واختيار مظهرها وكتابة تفاصيل حفلك، ثم مشاركة رابطها
                    مع ضيوفك.
                </p>
                <p class="text-sm text-muted">
                    حتى ذلك الحين يمكنك مراجعة
                    <Link href="/account" class="text-gold underline underline-offset-4">بيانات حسابك</Link>.
                </p>
            </section>

            <article
                v-for="invitation in invitations"
                :key="invitation.slug"
                class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-card p-4"
            >
                <div>
                    <h2 class="font-display-ar text-2xl text-gold">
                        {{ invitation.groom }} <span class="text-lg text-rose">و</span> {{ invitation.bride }}
                    </h2>
                    <a :href="invitation.url" dir="ltr" class="text-sm text-muted underline" target="_blank" rel="noopener">
                        {{ invitation.url.replace(/^https?:\/\//, '') }}
                    </a>
                </div>
                <Link :class="[button, 'text-gold']" :href="`/dashboard/invitations/${invitation.slug}`">إدارة الدعوة</Link>
            </article>
        </main>
    </AdminLayout>
</template>

<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';
import type { InvitationSummary } from '@/types';

defineProps<{ invitations: InvitationSummary[] }>();

const button =
    'rounded-full border border-line bg-card px-4 py-1.5 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <AdminLayout title="دعواتي">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <h1 class="font-display-ar text-3xl leading-snug text-gold">دعواتي</h1>
                <Link :class="[button, 'text-gold']" href="/session" method="delete" as="button">خروج</Link>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-3 px-4 pt-5 pb-16">
            <p v-if="invitations.length === 0" class="rounded-xl border border-line bg-card p-6 text-center text-muted">
                لا توجد دعوات في حسابك بعد.
            </p>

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

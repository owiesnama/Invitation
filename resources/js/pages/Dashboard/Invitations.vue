<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import InvitationCard from '@/pages/Dashboard/InvitationCard.vue';
import Button from '@/platform/Button.vue';
import EmptyState from '@/platform/EmptyState.vue';
import Notice from '@/platform/Notice.vue';
import type { InvitationCard as Invitation } from '@/types';

defineProps<{ invitations: Invitation[]; customer: string }>();

const deleted = computed(() => usePage().flash?.invitation === 'deleted');
</script>

<template>
    <PlatformLayout title="دعواتي" :customer="customer" wide>
        <main class="mx-auto grid max-w-6xl gap-4 px-4 pt-6 pb-16">
            <div class="flex flex-wrap items-center justify-between gap-x-5 gap-y-3">
                <h1 class="text-3xl leading-snug font-bold">دعواتي</h1>
                <Button v-if="invitations.length" href="/dashboard/invitations/create">أنشئ دعوة</Button>
            </div>

            <Notice v-if="deleted" tone="success">حُذفت الدعوة.</Notice>

            <EmptyState v-if="invitations.length === 0" :title="`أهلاً ${customer}`">
                حسابك جاهز. أنشئ دعوتك الأولى، ثم اختر مظهرها واكتب تفاصيل حفلك وشارك رابطها مع ضيوفك.
                <template #action>
                    <Button href="/dashboard/invitations/create">أنشئ دعوة</Button>
                </template>
            </EmptyState>

            <ul v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-label="دعواتك">
                <li v-for="invitation in invitations" :key="invitation.slug" class="grid">
                    <InvitationCard :invitation="invitation" />
                </li>
            </ul>
        </main>
    </PlatformLayout>
</template>

<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Badge from '@/platform/Badge.vue';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import EmptyState from '@/platform/EmptyState.vue';
import Notice from '@/platform/Notice.vue';
import type { InvitationSummary } from '@/types';

defineProps<{ invitations: InvitationSummary[]; customer: string }>();

const deleted = computed(() => usePage().flash?.invitation === 'deleted');
</script>

<template>
    <PlatformLayout title="دعواتي" :customer="customer">
        <main class="mx-auto grid max-w-3xl gap-4 px-4 pt-6 pb-16">
            <div class="flex flex-wrap items-center justify-between gap-x-5 gap-y-3">
                <h1 class="text-3xl leading-snug font-bold">دعواتي</h1>
                <Button v-if="invitations.length" variant="secondary" href="/dashboard/invitations/create">دعوة جديدة</Button>
            </div>

            <Notice v-if="deleted" tone="success">حُذفت الدعوة.</Notice>

            <EmptyState v-if="invitations.length === 0" :title="`أهلاً ${customer}`">
                حسابك جاهز. أنشئ دعوتك الأولى، ثم اختر مظهرها واكتب تفاصيل حفلك وشارك رابطها مع ضيوفك.
                <template #action>
                    <Button href="/dashboard/invitations/create">أنشئ دعوتك الأولى</Button>
                </template>
            </EmptyState>

            <Card v-for="invitation in invitations" :key="invitation.slug" as="article">
                <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="grid min-w-0 gap-1">
                    <div class="flex flex-wrap items-center gap-2">
                        <h2 class="text-xl leading-snug font-bold wrap-anywhere">{{ invitation.groom }} <span class="text-ui-accent">و</span> {{ invitation.bride }}</h2>
                        <Badge :state="invitation.state" />
                    </div>
                    <a
                        v-if="invitation.state === 'published'"
                        :href="invitation.url"
                        dir="ltr"
                        class="inline-flex min-h-11 items-center justify-self-start rounded-lg text-sm text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                        target="_blank"
                        rel="noopener"
                    >
                        {{ invitation.url.replace(/^https?:\/\//, '') }}
                    </a>
                    <p v-else dir="ltr" class="justify-self-start text-sm text-ui-muted">{{ invitation.url.replace(/^https?:\/\//, '') }}</p>
                </div>
                <Button :href="`/dashboard/invitations/${invitation.slug}`">إدارة الدعوة</Button>
                </div>
            </Card>
        </main>
    </PlatformLayout>
</template>

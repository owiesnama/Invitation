<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import Badge from '@/platform/Badge.vue';
import { buttonClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Notice from '@/platform/Notice.vue';
import Tabs from '@/platform/Tabs.vue';
import type { InvitationSummary } from '@/types';

export type InvitationTab = 'overview' | 'design' | 'guests' | 'rsvp' | 'package' | 'settings';

/* One invitation's dashboard inside the platform's frame: the couple's names, its state and address, and its six
   tabs, each a page of its own. `wide` gives it the builder's width. */
const props = withDefaults(defineProps<{ invitation: InvitationSummary; customer: string; tab: InvitationTab; wide?: boolean }>(), {
    wide: false,
});

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const width = computed(() => (props.wide ? 'max-w-6xl' : 'max-w-3xl'));
const address = computed(() => props.invitation.url.replace(/^https?:\/\//, ''));

const names: Record<InvitationTab, string> = {
    overview: 'نظرة عامة',
    design: 'التصميم',
    guests: 'الضيوف',
    rsvp: 'الحضور',
    package: 'الباقة',
    settings: 'الإعدادات',
};
const paths: Record<InvitationTab, string> = {
    overview: '/overview',
    design: '/edit',
    guests: '/wishes',
    rsvp: '/rsvps',
    package: '/package',
    settings: '/settings',
};

// Deleting another invitation lands here when this one is the account's last.
const anotherDeleted = computed(() => usePage().flash?.invitation === 'deleted');

const tabs = computed(() =>
    (Object.keys(names) as InvitationTab[]).map((key) => ({ key, label: names[key], href: `${base.value}${paths[key]}` })),
);
</script>

<template>
    <PlatformLayout :title="`${names[tab]} · ${invitation.groom} و${invitation.bride}`" :customer="customer" :wide="wide">
        <div :class="['mx-auto grid gap-3 px-4 pt-6', width]" data-testid="invitation-header">
            <div class="flex flex-wrap items-start justify-between gap-x-5 gap-y-3">
                <div class="grid min-w-0 gap-1">
                    <h1 class="text-3xl leading-snug font-bold wrap-anywhere">
                        {{ invitation.groom }} <span class="text-ui-accent">و</span> {{ invitation.bride }}
                    </h1>
                    <p class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-ui-muted">
                        <Badge :state="invitation.state" />
                        <span dir="ltr" class="wrap-anywhere" data-testid="invitation-address">{{ address }}</span>
                    </p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <a v-if="invitation.state === 'published'" :class="buttonClass('secondary')" :href="invitation.url" target="_blank" rel="noopener"
                        >عرض الدعوة</a
                    >
                    <Button variant="tertiary" href="/dashboard/invitations/create">دعوة جديدة</Button>
                </div>
            </div>
            <Tabs label="أقسام الدعوة" :tabs="tabs" :current="tab" />
            <Notice v-if="anotherDeleted" tone="success">حُذفت الدعوة الأخرى، وهذه دعوتك المتبقية.</Notice>
        </div>
        <slot />
    </PlatformLayout>
</template>

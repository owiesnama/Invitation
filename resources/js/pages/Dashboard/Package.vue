<script setup lang="ts">
import InvitationLayout from '@/layouts/InvitationLayout.vue';
import PackagePanel from '@/pages/Dashboard/lifecycle/PackagePanel.vue';
import StoragePanel from '@/pages/Dashboard/lifecycle/StoragePanel.vue';
import type { ActivePackage, InvitationSummary, OpenOrder, PricedOffer, StorageUsage } from '@/types';

defineProps<{
    customer: string;
    invitation: InvitationSummary;
    package: ActivePackage | null;
    packages: PricedOffer[];
    /** Whether the platform has a WhatsApp number or an email address to ask for a package at. */
    can_request: boolean;
    support_email: string | null;
    /** Whether this account pays online. */
    checkout: boolean;
    open_order: OpenOrder | null;
    /** The invitation's design, by name. */
    design: string;
    /** What the invitation's files take, against the package's storage. */
    storage: StorageUsage;
    /** The wedding's time zone, or UTC when it doesn't read. */
    time_zone: string;
}>();
</script>

<template>
    <InvitationLayout :invitation="invitation" :customer="customer" tab="package">
        <main class="mx-auto grid max-w-3xl gap-4.5 px-4 pt-5 pb-16">
            <PackagePanel
                :invitation="invitation"
                :package="package"
                :packages="packages"
                :retention="storage.retention"
                :can-request="can_request"
                :support-email="support_email"
                :checkout="checkout"
                :open-order="open_order"
                :design="design"
            />
            <StoragePanel :storage="storage" :can-upgrade="packages.some((offer) => offer.request !== null)" :time-zone="time_zone" />
        </main>
    </InvitationLayout>
</template>

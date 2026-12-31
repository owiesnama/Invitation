<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
import type { InvitationSummary } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    /** Whether it can't be published again without a package, as one published before packages existed. */
    needsPackage: boolean;
}>();

const page = usePage();

const flashes: Record<string, string> = {
    archived: 'أُرشفت الدعوة.',
    restored: 'أُعيدت الدعوة من الأرشيف، وهي غير منشورة. انشرها من «نظرة عامة» متى شئت.',
};

const problemMessages: Record<string, string> = {
    archived: 'الدعوة في الأرشيف بالفعل.',
    not_archived: 'الدعوة ليست في الأرشيف.',
};

const flash = computed(() => flashes[String(page.flash?.state ?? '')] ?? null);
const refused = computed(() => {
    const error = (page.props.errors as Record<string, string> | undefined)?.publication;
    return error ? (problemMessages[error] ?? 'تعذّر تغيير حالة الدعوة.') : null;
});
const archived = computed(() => props.invitation.state === 'archived');

function archive() {
    const question = 'أرشفة الدعوة؟ لن يفتحها الضيوف، وتبقى رسائلهم محفوظة.';
    if (!window.confirm(props.needsPackage ? `${question} لن تستطيع نشرها من جديد قبل تفعيل باقة لها.` : question)) return;
    router.post(`/dashboard/invitations/${props.invitation.slug}/archive`, {}, { preserveScroll: true });
}

function restore() {
    router.delete(`/dashboard/invitations/${props.invitation.slug}/archive`, { preserveScroll: true });
}
</script>

<template>
    <Card aria-labelledby="archive-heading" data-testid="archive-panel">
        <h2 id="archive-heading" class="text-xl leading-snug font-bold">الأرشيف</h2>
        <Notice v-if="flash" tone="success">{{ flash }}</Notice>
        <Notice v-if="refused" tone="error">{{ refused }}</Notice>
        <template v-if="archived">
            <p>الدعوة مؤرشفة: لا يفتحها الضيوف، ورسائلهم محفوظة. أعدها لتنشرها من جديد.</p>
            <Button variant="secondary" class="justify-self-start" @click="restore">إعادة من الأرشيف</Button>
        </template>
        <template v-else>
            <p>ضع الدعوة في الأرشيف حين تنتهي منها: لا يفتحها الضيوف، وتبقى هي ورسائلهم عندك، ويمكنك إعادتها.</p>
            <Button variant="secondary" class="justify-self-start" @click="archive">أرشفة</Button>
        </template>
    </Card>
</template>

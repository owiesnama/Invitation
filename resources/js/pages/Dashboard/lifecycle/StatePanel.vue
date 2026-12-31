<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import Badge from '@/platform/Badge.vue';
import { buttonClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Card from '@/platform/Card.vue';
import Notice from '@/platform/Notice.vue';
import type { InvitationSummary } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    /** What keeps it from being published, as the server names it. */
    problems: string[];
    /** False for an invitation served at a domain of its own, which only the operator takes offline. */
    canTakeOffline: boolean;
}>();

const base = computed(() => `/dashboard/invitations/${props.invitation.slug}`);
const page = usePage();

const explanations: Record<string, string> = {
    draft: 'مسودة لا يراها أحد غيرك. انشرها حين تكتمل ليصل إليها الضيوف.',
    published: 'منشورة: يفتحها الضيوف على عنوانها.',
    unpublished: 'غير منشورة: أُوقفت عن الضيوف، ورسائلهم محفوظة. انشرها من جديد متى شئت.',
    archived: 'مؤرشفة: لا يفتحها الضيوف، ورسائلهم محفوظة.',
    expired: 'انتهت مدة الدعوة، فلم تعد تصل إلى الضيوف.',
};

const problemMessages: Record<string, string> = {
    package: 'تحتاج الدعوة إلى باقة لتُنشر.',
    theme: 'المظهر المختار ليس في باقة الدعوة. اختر مظهراً من باقتها في «تصميم الدعوة».',
    details: 'أكمل تفاصيل الدعوة واعتمدها في «تصميم الدعوة» أولاً.',
    expired: 'انتهت مدة الدعوة.',
    archived: 'أعد الدعوة من الأرشيف أولاً.',
    published: 'الدعوة منشورة بالفعل.',
    not_published: 'الدعوة ليست منشورة.',
    not_archived: 'الدعوة ليست في الأرشيف.',
};

const flashes: Record<string, string> = {
    published: 'نُشرت الدعوة، وصار الضيوف يفتحونها على عنوانها.',
    unpublished: 'أُوقفت الدعوة عن الضيوف.',
    archived: 'أُرشفت الدعوة.',
    restored: 'أُعيدت الدعوة من الأرشيف، وهي غير منشورة.',
};

const flash = computed(() => flashes[String(page.flash?.state ?? '')] ?? null);
const refused = computed(() => {
    const error = (page.props.errors as Record<string, string> | undefined)?.publication;
    return error ? (problemMessages[error] ?? 'تعذّر تغيير حالة الدعوة.') : null;
});

const canPublish = computed(
    () => ['draft', 'unpublished'].includes(props.invitation.state) && props.problems.length === 0,
);
const blocked = computed(() => ['draft', 'unpublished'].includes(props.invitation.state) && props.problems.length > 0);

// One published before packages existed stays up, but can't be published again without one.
function offlineQuestion(question: string) {
    return props.problems.includes('package') ? `${question} لن تستطيع نشرها من جديد قبل تفعيل باقة لها.` : question;
}

function visit(method: 'post' | 'delete', path: string, question?: string) {
    if (question && !window.confirm(question)) return;
    router.visit(`${base.value}/${path}`, { method, preserveScroll: true });
}
</script>

<template>
    <Card aria-labelledby="state-heading" data-testid="state-panel">
        <div class="flex flex-wrap items-center gap-2">
            <h2 id="state-heading" class="text-xl leading-snug font-bold">حالة الدعوة</h2>
            <Badge :state="invitation.state" />
        </div>
        <p class="text-ui-muted">{{ explanations[invitation.state] }}</p>

        <Notice v-if="flash" tone="success">{{ flash }}</Notice>
        <Notice v-if="refused" tone="error">{{ refused }}</Notice>

        <ul v-if="blocked" class="grid gap-1 text-sm text-ui-danger" data-testid="publishing-problems">
            <li v-for="problem in problems" :key="problem">{{ problemMessages[problem] ?? problem }}</li>
        </ul>

        <div class="flex flex-wrap gap-2">
            <Button v-if="['draft', 'unpublished'].includes(invitation.state)" :disabled="!canPublish" @click="visit('post', 'publication')">
                نشر الدعوة
            </Button>
            <Button v-if="invitation.state === 'archived'" variant="secondary" @click="visit('delete', 'archive')">إعادة من الأرشيف</Button>
            <a :class="buttonClass('secondary')" :href="`${base}/preview`" target="_blank" rel="noopener">معاينة خاصة</a>
            <template v-if="canTakeOffline">
                <Button
                    v-if="invitation.state === 'published' || invitation.state === 'expired'"
                    variant="secondary"
                    @click="visit('delete', 'publication', offlineQuestion('إيقاف الدعوة عن الضيوف؟ تبقى رسائلهم محفوظة.'))"
                >
                    إيقاف النشر
                </Button>
                <Button
                    v-if="invitation.state !== 'archived'"
                    variant="tertiary"
                    @click="visit('post', 'archive', offlineQuestion('أرشفة الدعوة؟ لن يفتحها الضيوف، وتبقى رسائلهم محفوظة.'))"
                >
                    أرشفة
                </Button>
            </template>
            <Button v-if="blocked && (problems.includes('details') || problems.includes('theme'))" variant="secondary" :href="`${base}/edit`">
                تصميم الدعوة
            </Button>
        </div>
    </Card>
</template>

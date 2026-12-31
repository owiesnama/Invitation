<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import StateBadge from '@/pages/Dashboard/lifecycle/StateBadge.vue';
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

const button =
    'inline-flex min-h-11 cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
</script>

<template>
    <section class="grid gap-3 rounded-xl border border-line bg-card p-4" aria-labelledby="state-heading" data-testid="state-panel">
        <div class="flex flex-wrap items-center gap-2">
            <h2 id="state-heading" class="font-medium">حالة الدعوة</h2>
            <StateBadge :state="invitation.state" />
        </div>
        <p class="text-sm text-muted">{{ explanations[invitation.state] }}</p>

        <p v-if="flash" class="text-sm text-gold" role="status">{{ flash }}</p>
        <p v-if="refused" class="text-sm text-rose" role="alert">{{ refused }}</p>

        <ul v-if="blocked" class="grid gap-1 text-sm text-rose" data-testid="publishing-problems">
            <li v-for="problem in problems" :key="problem">{{ problemMessages[problem] ?? problem }}</li>
        </ul>

        <div class="flex flex-wrap gap-2">
            <button
                v-if="['draft', 'unpublished'].includes(invitation.state)"
                type="button"
                :class="[button, 'bg-gold text-card']"
                :disabled="!canPublish"
                @click="visit('post', 'publication')"
            >
                نشر الدعوة
            </button>
            <button
                v-if="invitation.state === 'archived'"
                type="button"
                :class="[button, 'text-gold']"
                @click="visit('delete', 'archive')"
            >
                إعادة من الأرشيف
            </button>
            <a :class="[button, 'text-gold']" :href="`${base}/preview`" target="_blank" rel="noopener">معاينة خاصة</a>
            <template v-if="canTakeOffline">
                <button
                    v-if="invitation.state === 'published' || invitation.state === 'expired'"
                    type="button"
                    :class="[button, 'text-gold']"
                    @click="visit('delete', 'publication', offlineQuestion('إيقاف الدعوة عن الضيوف؟ تبقى رسائلهم محفوظة.'))"
                >
                    إيقاف النشر
                </button>
                <button
                    v-if="invitation.state !== 'archived'"
                    type="button"
                    :class="[button, 'text-muted border-line']"
                    @click="visit('post', 'archive', offlineQuestion('أرشفة الدعوة؟ لن يفتحها الضيوف، وتبقى رسائلهم محفوظة.'))"
                >
                    أرشفة
                </button>
            </template>
            <Link v-if="blocked && (problems.includes('details') || problems.includes('theme'))" :class="[button, 'text-gold']" :href="`${base}/edit`">
                تصميم الدعوة
            </Link>
        </div>
    </section>
</template>

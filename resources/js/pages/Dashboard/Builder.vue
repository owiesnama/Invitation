<script setup lang="ts">
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import AdminLayout from '@/layouts/AdminLayout.vue';
import DetailsForm from '@/pages/Dashboard/builder/DetailsForm.vue';
import { fromDraft, missingLabel, previewable, sendDraft, type WeddingDraft } from '@/pages/Dashboard/builder/draft';
import PreviewFrame from '@/pages/Dashboard/builder/PreviewFrame.vue';
import ThemePicker from '@/pages/Dashboard/builder/ThemePicker.vue';
import type { InvitationSummary, ThemeManifest, Wedding } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    themes: ThemeManifest[];
    active_theme: string;
    /** The details guests see. */
    wedding: Wedding;
    /** What the owner left unapplied, if anything. */
    draft: WeddingDraft | null;
    /** The required fields the draft still lacks. */
    missing: string[] | null;
    placeholder: Wedding;
}>();

const base = `/dashboard/invitations/${props.invitation.slug}`;
const justCreated = computed(() => usePage().props.status === 'invitation-created');

/* ---------------- Theme ---------------- */
const previewedTheme = ref(props.active_theme);
const previewedName = computed(() => props.themes.find((theme) => theme.slug === previewedTheme.value)?.name.ar ?? '');

/* The share card is drawn on the server from the applied details, so it changes only when they are applied. */
const cardDrawnAt = ref(Date.now());
const cardUrl = computed(() => `${base}/share-card?theme=${encodeURIComponent(previewedTheme.value)}&drawn=${cardDrawnAt.value}`);

function activate(slug: string) {
    router.patch(`${base}/theme`, { theme: slug }, { preserveScroll: true, preserveState: true });
}

/* ---------------- Details: the draft and applying it ---------------- */
const form = useForm<Wedding>(props.draft ? fromDraft(props.draft) : JSON.parse(JSON.stringify(props.wedding)));

/** Whether a draft is kept on the server, apart from the details guests see. */
const hasDraft = ref(props.draft !== null);
const missing = ref<string[]>(props.missing ?? []);
const drafting = ref<'idle' | 'waiting' | 'saving' | 'saved' | 'refused' | 'failed'>(props.draft ? 'saved' : 'idle');
const applied = ref(false);

const DRAFT_PAUSE_MS = 1200;
let pause: ReturnType<typeof setTimeout> | undefined;
let saving: Promise<void> = Promise.resolve();
let unsaved = false;

/* Every change saves the draft once typing pauses. Applying, discarding or leaving takes over any save still due. */
watch(
    () => form.data(),
    () => {
        if (!form.isDirty && !hasDraft.value) return;

        unsaved = true;
        applied.value = false;
        drafting.value = 'waiting';
        clearTimeout(pause);
        pause = setTimeout(() => void saveDraft(), DRAFT_PAUSE_MS);
    },
    { deep: true },
);

function saveDraft(keepalive = false): Promise<void> {
    clearTimeout(pause);
    if (!unsaved) return saving;
    unsaved = false;

    const wedding = JSON.parse(JSON.stringify(form.data())) as Wedding;
    drafting.value = 'saving';

    // The page is going away and won't wait for earlier saves, so this one starts now; it holds the newest details.
    if (keepalive) {
        void sendDraft(`${base}/draft`, wedding, true);
        return saving;
    }

    saving = saving.then(async () => {
        const answer = await sendDraft(`${base}/draft`, wedding);

        if (answer === null) {
            unsaved = true;
            drafting.value = 'failed';
        } else if ('errors' in answer) {
            form.clearErrors();
            form.setError(answer.errors as Partial<Record<keyof Wedding, string>>);
            drafting.value = 'refused';
        } else {
            form.clearErrors();
            hasDraft.value = true;
            missing.value = answer.missing;
            if (!unsaved) drafting.value = 'saved';
        }
    });

    return saving;
}

async function apply() {
    clearTimeout(pause);
    unsaved = false;
    await saving;

    form.patch(`${base}/details`, {
        preserveScroll: true,
        preserveState: true,
        onSuccess: (page: { flash?: Record<string, unknown> }) => {
            if (page.flash?.wedding !== 'saved') return;

            form.defaults();
            hasDraft.value = false;
            missing.value = [];
            drafting.value = 'idle';
            applied.value = true;
            cardDrawnAt.value = Date.now();
        },
        // Whatever stopped it, the draft keeps what was typed.
        onError: () => {
            unsaved = true;
            void saveDraft();
        },
    });
}

async function discard() {
    clearTimeout(pause);
    unsaved = false;
    await saving;

    router.delete(`${base}/draft`, {
        preserveScroll: true,
        // The page stays, so its form goes back to the published details itself.
        onSuccess: () => {
            form.defaults(JSON.parse(JSON.stringify(props.wedding)));
            form.reset();
            form.clearErrors();
            hasDraft.value = false;
            missing.value = [];
            drafting.value = 'idle';
        },
    });
}

const hasErrors = computed(() => Object.keys(form.errors).length > 0);
const canApply = computed(() => !form.processing && (form.isDirty || hasDraft.value));

/* ---------------- Leaving ---------------- */
function leave() {
    if (unsaved) void saveDraft(true);
}

onMounted(() => window.addEventListener('pagehide', leave));
onBeforeUnmount(() => {
    window.removeEventListener('pagehide', leave);
    leave();
});

/* ---------------- Preview ---------------- */
const previewUrl = computed(() => `${base}/preview?theme=${encodeURIComponent(previewedTheme.value)}`);
const previewed = computed(() => previewable(form.data() as Wedding, props.placeholder));
const device = ref<'phone' | 'desktop'>('phone');

/* On a phone the editor and the preview take turns. */
const showing = ref<'details' | 'preview'>('details');

const button =
    'inline-flex cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
</script>

<template>
    <AdminLayout title="تصميم الدعوة">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <div>
                    <h1 class="font-display-ar text-3xl leading-snug text-gold">تصميم الدعوة</h1>
                    <p class="text-sm text-muted">اختر المظهر واكتب تفاصيل الدعوة، وشاهد النتيجة مباشرة قبل أن يراها ضيوفك.</p>
                </div>
                <Link :class="[button, 'text-gold']" :href="base">رسائل الضيوف</Link>
            </div>
        </header>

        <div class="sticky top-0 z-20 flex gap-2 border-b border-line bg-paper/95 px-4 py-2 backdrop-blur lg:hidden" role="tablist">
            <button
                type="button"
                role="tab"
                :aria-selected="showing === 'details'"
                :class="[button, showing === 'details' ? 'bg-gold text-card' : 'text-gold']"
                @click="showing = 'details'"
            >
                التفاصيل
            </button>
            <button
                type="button"
                role="tab"
                :aria-selected="showing === 'preview'"
                :class="[button, showing === 'preview' ? 'bg-gold text-card' : 'text-gold']"
                @click="showing = 'preview'"
            >
                المعاينة
            </button>
        </div>

        <main
            class="mx-auto grid max-w-6xl gap-6 px-4 pt-5 pb-32"
            :class="device === 'desktop' ? 'lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]' : 'lg:grid-cols-[minmax(0,1fr)_390px]'"
        >
            <form class="grid content-start gap-5" :class="{ 'max-lg:hidden': showing !== 'details' }" novalidate @submit.prevent="apply">
                <p v-if="justCreated" class="rounded-xl border border-line bg-card p-4 text-sm text-ink" role="status">
                    أُنشئت دعوتك، وفيها نص مبدئي. اختر مظهرها، واكتب أسماءكما وتاريخ الحفل وبرنامجه، ثم احفظ ليراها ضيوفك.
                </p>

                <section v-if="hasDraft" class="grid gap-2 rounded-xl border border-gold-light bg-gold-wash p-4 text-sm" aria-labelledby="draft-heading">
                    <h2 id="draft-heading" class="font-bold text-ink">لديك مسودة لم تُنشر بعد</h2>
                    <p class="text-ink">
                        ما تكتبه يُحفظ تلقائياً مسودةً لا يراها ضيوفك. يرى ضيوفك التفاصيل المنشورة حتى تضغط «احفظ وانشر للضيوف».
                    </p>
                    <div v-if="missing.length" class="grid gap-1">
                        <p class="text-ink">قبل النشر، أكمل:</p>
                        <ul class="list-inside list-disc text-rose">
                            <li v-for="path in missing" :key="path">{{ missingLabel(path) }}</li>
                        </ul>
                    </div>
                    <button type="button" class="cursor-pointer justify-self-start text-rose underline underline-offset-4" @click="discard">
                        احذف المسودة وارجع إلى المنشور
                    </button>
                </section>

                <ThemePicker
                    v-model="previewedTheme"
                    :themes="themes"
                    :active_theme="active_theme"
                    :card-url="cardUrl"
                    :dirty="form.isDirty || hasDraft"
                    @activate="activate"
                />

                <DetailsForm :form="form" />

                <div
                    class="fixed inset-x-0 bottom-0 z-30 border-t border-line bg-card/95 backdrop-blur"
                    :class="{ 'max-lg:hidden': showing !== 'details' }"
                >
                    <div class="mx-auto flex max-w-6xl flex-wrap items-center gap-3 px-4 py-3">
                        <button type="submit" :class="[button, 'bg-gold text-card']" :disabled="!canApply">
                            {{ form.processing ? 'جارٍ النشر…' : 'احفظ وانشر للضيوف' }}
                        </button>
                        <p class="text-sm" role="status">
                            <span v-if="drafting === 'refused' || (hasErrors && drafting !== 'waiting')" class="text-rose">
                                راجع الحقول المعلّمة بالأحمر.
                            </span>
                            <span v-else-if="drafting === 'failed'" class="text-rose">تعذّر حفظ المسودة. تحقّق من اتصالك، وسنحاول مجدداً عند التعديل التالي.</span>
                            <span v-else-if="drafting === 'waiting' || drafting === 'saving'" class="text-muted">جارٍ حفظ المسودة…</span>
                            <span v-else-if="drafting === 'saved'" class="text-muted">حُفظت المسودة. ضيوفك لا يرونها بعد.</span>
                            <span v-else-if="applied" class="text-sage">نُشرت التفاصيل، ويراها ضيوفك الآن.</span>
                        </p>
                    </div>
                </div>
            </form>

            <aside class="lg:sticky lg:top-4 lg:self-start" :class="{ 'max-lg:hidden': showing !== 'preview' }" aria-label="معاينة الدعوة">
                <PreviewFrame
                    v-model:device="device"
                    :url="previewUrl"
                    :wedding="previewed"
                    :theme-name="previewedName"
                    :other-than-guests="previewedTheme !== active_theme"
                />
            </aside>
        </main>
    </AdminLayout>
</template>

<script setup lang="ts">
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import PlatformLayout from '@/layouts/PlatformLayout.vue';
import StateBadge from '@/pages/Dashboard/lifecycle/StateBadge.vue';
import DetailsForm from '@/pages/Dashboard/builder/DetailsForm.vue';
import { fromDraft, missingLabel, previewable, sendDraft, type WeddingDraft } from '@/pages/Dashboard/builder/draft';
import PhotoAndMusic from '@/pages/Dashboard/builder/PhotoAndMusic.vue';
import PreviewFrame from '@/pages/Dashboard/builder/PreviewFrame.vue';
import ThemePicker from '@/pages/Dashboard/builder/ThemePicker.vue';
import ThemeSettings from '@/pages/Dashboard/builder/ThemeSettings.vue';
import { packageNote } from '@/pages/Dashboard/packages';
import type { InvitationSummary, Look, PackageOffer, ThemeManifest, Wedding } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    themes: ThemeManifest[];
    active_theme: string;
    /** The palette and font pair picked in the active theme. */
    look: Look;
    /** Where the photo is served for the preview, if there is one. */
    photo: string | null;
    music: string | null;
    /** The details guests see. */
    wedding: Wedding;
    /** What the owner left unapplied, if anything. */
    draft: WeddingDraft | null;
    /** The required fields the draft still lacks. */
    missing: string[] | null;
    placeholder: Wedding;
    /** The invitation's package, or null before it has one. */
    package: PackageOffer | null;
    /** The packages sold now, cheapest first. */
    packages: PackageOffer[];
}>();

const looksAllowed = computed(() => !props.package || props.package.limits.looks);
const musicAllowed = computed(() => !props.package || props.package.limits.music);

// Applied details reach guests at once only while the invitation is published; otherwise publishing comes after.
const live = computed(() => props.invitation.state === 'published');
const base = `/dashboard/invitations/${props.invitation.slug}`;
const justCreated = computed(() => usePage().props.status === 'invitation-created');
const justCopied = computed(() => usePage().props.status === 'invitation-copied');

/* ---------------- Theme ---------------- */
const previewedTheme = ref(props.active_theme);
const activeManifest = computed(() => props.themes.find((theme) => theme.slug === props.active_theme));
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
const drafting = ref<'idle' | 'waiting' | 'saving' | 'saved' | 'refused' | 'failed' | 'signed-out'>(props.draft ? 'saved' : 'idle');
const applied = ref(false);

const DRAFT_PAUSE_MS = 1200;
let pause: ReturnType<typeof setTimeout> | undefined;
let unsaved = false;
let discarding = false;

/* Draft saves, applying and discarding run one after another, so a late save can't undo an apply or a discard. */
let queue: Promise<void> = Promise.resolve();
function enqueue(step: () => Promise<void>): Promise<void> {
    queue = queue.then(step).catch(() => undefined);
    return queue;
}

const plain = (): Wedding => JSON.parse(JSON.stringify(form.data()));

/* Every change saves the draft once typing pauses. */
watch(
    () => form.data(),
    () => {
        clearTimeout(pause);
        if (discarding) return;
        if (!form.isDirty && !hasDraft.value) {
            unsaved = false;
            drafting.value = 'idle';
            return;
        }

        unsaved = true;
        applied.value = false;
        drafting.value = 'waiting';
        pause = setTimeout(() => void saveDraft(), DRAFT_PAUSE_MS);
    },
    { deep: true },
);

/** `keepErrors` leaves the errors of a refused apply on their fields; a draft may lack what applying needs. */
function saveDraft(keepErrors = false): Promise<void> {
    clearTimeout(pause);
    if (!unsaved) return queue;
    unsaved = false;
    drafting.value = 'saving';

    return enqueue(async () => {
        const answer = await sendDraft(`${base}/draft`, plain());

        if (answer.kind === 'offline' || answer.kind === 'signed-out') {
            unsaved = true;
            drafting.value = answer.kind === 'offline' ? 'failed' : 'signed-out';
        } else if (answer.kind === 'refused') {
            form.clearErrors();
            form.setError(answer.errors as Partial<Record<keyof Wedding, string>>);
            drafting.value = 'refused';
        } else {
            if (!keepErrors) form.clearErrors();
            hasDraft.value = true;
            missing.value = answer.missing;
            if (!unsaved) drafting.value = 'saved';
        }
    });
}

function apply() {
    clearTimeout(pause);
    unsaved = false;

    void enqueue(
        () =>
            new Promise<void>((done) => {
                const submitted = plain();

                form.patch(`${base}/details`, {
                    preserveScroll: true,
                    preserveState: true,
                    onSuccess: (page: { flash?: Record<string, unknown> }) => {
                        if (page.flash?.wedding !== 'saved') return;

                        form.defaults(submitted);
                        hasDraft.value = false;
                        missing.value = [];
                        cardDrawnAt.value = Date.now();
                        // What was typed while it was being applied is saved as a new draft, in the next turn. `isDirty`
                        // still holds what it was before `defaults()`, so the form is compared with what was sent.
                        if (unsaved || JSON.stringify(plain()) !== JSON.stringify(submitted)) {
                            unsaved = true;
                            void saveDraft();
                        } else {
                            drafting.value = 'idle';
                            applied.value = true;
                        }
                    },
                    // Whatever stopped it, the draft keeps what was typed, and the fields keep their errors.
                    onError: () => {
                        unsaved = true;
                        void saveDraft(true);
                    },
                    onFinish: () => done(),
                });
            }),
    );
}

function discard() {
    clearTimeout(pause);
    unsaved = false;
    discarding = true;

    void enqueue(
        () =>
            new Promise<void>((done) => {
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
                    onFinish: () => {
                        // Let the reset's own change pass the watcher first.
                        void nextTick(() => (discarding = false));
                        done();
                    },
                });
            }),
    );
}

const hasErrors = computed(() => Object.keys(form.errors).length > 0);
const canApply = computed(() => !form.processing && (form.isDirty || hasDraft.value));

/* ---------------- Leaving ---------------- */
/* The page won't wait for the queue, so the last change is sent at once; it holds the newest details. */
function leave() {
    if (!unsaved) return;
    unsaved = false;
    void sendDraft(`${base}/draft`, plain(), true);
}

onMounted(() => window.addEventListener('pagehide', leave));
onBeforeUnmount(() => {
    window.removeEventListener('pagehide', leave);
    leave();
});

/* ---------------- Preview ---------------- */
/* The frame reloads when the look, the photo or the music changes, since the preview reads them from what is saved. */
const previewUrl = computed(() => {
    const look = previewedTheme.value === props.active_theme ? `&look=${props.look.palette ?? ''}.${props.look.font ?? ''}` : '';
    const photo = props.photo ? `&photo=${encodeURIComponent(props.photo.split('v=')[1] ?? '')}` : '';

    return `${base}/preview?theme=${encodeURIComponent(previewedTheme.value)}${look}${photo}&music=${props.music ?? ''}`;
});
const previewed = computed(() => previewable(form.data() as Wedding, props.placeholder));
const device = ref<'phone' | 'desktop'>('phone');

/* On a phone the editor and the preview take turns. */
const showing = ref<'details' | 'preview'>('details');

const button =
    'inline-flex cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
</script>

<template>
    <PlatformLayout bare title="تصميم الدعوة">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <div>
                    <h1 class="font-display-ar text-3xl leading-snug text-gold">تصميم الدعوة</h1>
                    <p class="text-sm text-muted">اختر المظهر واكتب تفاصيل الدعوة، وشاهد النتيجة مباشرة قبل أن يراها ضيوفك.</p>
                    <p v-if="invitation.state !== 'published'" class="mt-1 flex flex-wrap items-center gap-2 text-sm" data-testid="builder-state">
                        <StateBadge :state="invitation.state" />
                        <span class="text-muted">لا يراها الضيوف حتى تنشرها من صفحة الدعوة.</span>
                    </p>
                </div>
                <Link :class="[button, 'text-gold']" :href="base">صفحة الدعوة ونشرها</Link>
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
                <p v-if="justCopied" class="rounded-xl border border-line bg-card p-4 text-sm text-ink" role="status">
                    نُسخت الدعوة إلى عنوانها الجديد، ولم تُنسخ رسائل الضيوف. غيّر ما تريد، ثم احفظ ليراه ضيوف هذه النسخة.
                </p>

                <p v-if="justCreated" class="rounded-xl border border-line bg-card p-4 text-sm text-ink" role="status">
                    أُنشئت دعوتك، وفيها نص مبدئي. اختر مظهرها، واكتب أسماءكما وتاريخ الحفل وبرنامجه، ثم احفظها وانشر الدعوة ليراها ضيوفك.
                </p>

                <section v-if="hasDraft" class="grid gap-2 rounded-xl border border-gold-light bg-gold-wash p-4 text-sm" aria-labelledby="draft-heading">
                    <h2 id="draft-heading" class="font-bold text-ink">لديك مسودة لم تُحفظ بعد</h2>
                    <p class="text-ink">
                        <template v-if="live">
                            ما تكتبه يُحفظ تلقائياً مسودةً لا يراها ضيوفك. يرى ضيوفك التفاصيل المنشورة حتى تضغط «احفظ وانشر للضيوف».
                        </template>
                        <template v-else>
                            ما تكتبه يُحفظ تلقائياً مسودةً. اضغط «احفظ التفاصيل» لاعتمادها، ثم انشر الدعوة من صفحتها ليراها الضيوف.
                        </template>
                    </p>
                    <div v-if="missing.length" class="grid gap-1">
                        <p class="text-ink">قبل الحفظ، أكمل:</p>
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
                    :package="package"
                    :packages="packages"
                    @activate="activate"
                />

                <ThemeSettings
                    v-if="activeManifest && (activeManifest.settings.palettes.length > 1 || activeManifest.settings.fonts.length > 1)"
                    v-show="previewedTheme === active_theme"
                    :theme="activeManifest"
                    :look="look"
                    :url="`${base}/theme-settings`"
                    :allowed="looksAllowed"
                    :note="packageNote(package, packages, (limits) => limits.looks)"
                    @saved="cardDrawnAt = Date.now()"
                />

                <PhotoAndMusic
                    :photo="photo"
                    :music="music"
                    :base="base"
                    :music-allowed="musicAllowed"
                    :music-note="packageNote(package, packages, (limits) => limits.music)"
                />

                <DetailsForm :form="form" />

                <div
                    class="fixed inset-x-0 bottom-0 z-30 border-t border-line bg-card/95 backdrop-blur"
                    :class="{ 'max-lg:hidden': showing !== 'details' }"
                >
                    <div class="mx-auto flex max-w-6xl flex-wrap items-center gap-3 px-4 py-3">
                        <button type="submit" :class="[button, 'bg-gold text-card']" :disabled="!canApply">
                            <template v-if="live">{{ form.processing ? 'جارٍ النشر…' : 'احفظ وانشر للضيوف' }}</template>
                            <template v-else>{{ form.processing ? 'جارٍ الحفظ…' : 'احفظ التفاصيل' }}</template>
                        </button>
                        <p class="text-sm" role="status">
                            <span v-if="drafting === 'refused' || (hasErrors && drafting !== 'waiting')" class="text-rose">
                                راجع الحقول المعلّمة بالأحمر.
                            </span>
                            <span v-else-if="drafting === 'signed-out'" class="text-rose">
                                لم تُحفظ المسودة لأن جلستك انتهت. سجّل الدخول من جديد في نافذة أخرى، ثم عدّل أي حقل ليُحفظ ما كتبته.
                            </span>
                            <span v-else-if="drafting === 'failed'" class="text-rose">تعذّر حفظ المسودة. تحقّق من اتصالك، وسنحاول مجدداً عند التعديل التالي.</span>
                            <span v-else-if="drafting === 'waiting' || drafting === 'saving'" class="text-muted">جارٍ حفظ المسودة…</span>
                            <span v-else-if="drafting === 'saved'" class="text-muted">حُفظت المسودة. ضيوفك لا يرونها بعد.</span>
                            <span v-else-if="applied && live" class="text-sage">نُشرت التفاصيل، ويراها ضيوفك الآن.</span>
                            <span v-else-if="applied" class="text-sage">حُفظت التفاصيل. انشر الدعوة من صفحتها ليراها ضيوفك.</span>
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
    </PlatformLayout>
</template>

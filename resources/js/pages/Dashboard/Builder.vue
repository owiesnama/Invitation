<script setup lang="ts">
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import InvitationLayout from '@/layouts/InvitationLayout.vue';
import DetailsForm from '@/pages/Dashboard/builder/DetailsForm.vue';
import { forOccasion, missingLabel, previewable, sendDraft, toForm, type WeddingDraft, type WeddingForm } from '@/pages/Dashboard/builder/draft';
import PhotoAndMusic from '@/pages/Dashboard/builder/PhotoAndMusic.vue';
import PreviewFrame from '@/pages/Dashboard/builder/PreviewFrame.vue';
import ThemePicker from '@/pages/Dashboard/builder/ThemePicker.vue';
import ThemeSettings from '@/pages/Dashboard/builder/ThemeSettings.vue';
import { packageNote } from '@/packages';
import { buttonClass } from '@/platform/button';
import Button from '@/platform/Button.vue';
import Notice from '@/platform/Notice.vue';
import OccasionPicker from '@/platform/OccasionPicker.vue';
import type { InvitationSummary, Look, Occasion, PackageOffer, ThemeManifest, Wedding } from '@/types';

const props = defineProps<{
    customer: string;
    invitation: InvitationSummary;
    themes: ThemeManifest[];
    /** The theme chosen, which may wait for an update. */
    active_theme: string;
    /** The theme guests see. */
    guests_theme: string;
    /** Once it has been published: what changes waits until the owner updates it for their guests. */
    waits_for_update: boolean;
    /** What waits: `theme`, `looks`, `music`, `photo` or `details`. */
    pending: string[];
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
    /** Until it is first published. */
    can_change_occasion: boolean;
    /** The invitation's package, or null before it has one. */
    package: PackageOffer | null;
    /** The packages sold now, cheapest first. */
    packages: PackageOffer[];
}>();

// What waits for an update may be tried whatever the package, which decides when it is updated.
const looksAllowed = computed(() => props.waits_for_update || !props.package || props.package.limits.looks);
const musicAllowed = computed(() => props.waits_for_update || !props.package || props.package.limits.music);

// An update reaches guests at once only while the invitation is published; otherwise publishing comes after.
const live = computed(() => props.invitation.state === 'published');
const base = `/dashboard/invitations/${props.invitation.slug}`;
const justCreated = computed(() => usePage().props.status === 'invitation-created');
const justCopied = computed(() => usePage().props.status === 'invitation-copied');

/* ---------------- Theme ---------------- */
const previewedTheme = ref(props.active_theme);
const activeManifest = computed(() => props.themes.find((theme) => theme.slug === props.active_theme));
const previewedName = computed(() => props.themes.find((theme) => theme.slug === previewedTheme.value)?.name.ar ?? '');

watch(
    () => props.active_theme,
    (chosen) => (previewedTheme.value = chosen),
);

/* The share card is drawn on the server from the applied details, so it changes only when they are applied. */
const cardDrawnAt = ref(Date.now());
const cardUrl = computed(() => `${base}/share-card?theme=${encodeURIComponent(previewedTheme.value)}&drawn=${cardDrawnAt.value}`);

function activate(slug: string) {
    router.patch(`${base}/theme`, { theme: slug }, { preserveScroll: true, preserveState: true });
}

/* ---------------- Details: the draft and applying it ---------------- */
const form = useForm<WeddingForm>(toForm(props.draft ?? props.wedding));

/** Whether a draft is kept on the server, apart from the details guests see. */
const hasDraft = ref(props.draft !== null);
const missing = ref<string[]>(props.missing ?? []);
const drafting = ref<'idle' | 'waiting' | 'saving' | 'saved' | 'refused' | 'failed' | 'signed-out'>(props.draft ? 'saved' : 'idle');
const applied = ref(false);

const DRAFT_PAUSE_MS = 1200;
let pause: ReturnType<typeof setTimeout> | undefined;
let unsaved = false;
/* While the form is refilled from the server, which is no change of the owner's to save. */
let refilling = false;

/* Draft saves, applying and refilling run one after another, so a late save can't undo an apply or a discard. */
let queue: Promise<void> = Promise.resolve();
function enqueue(step: () => Promise<void>): Promise<void> {
    queue = queue.then(step).catch(() => undefined);
    return queue;
}

const plain = (): WeddingForm => JSON.parse(JSON.stringify(form.data()));

/* Every change saves the draft once typing pauses. */
watch(
    () => form.data(),
    () => {
        clearTimeout(pause);
        if (refilling) return;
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

                form.transform((details) => forOccasion(details as WeddingForm, props.placeholder)).patch(`${base}/details`, {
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

/* ---------------- Updating: everything that waits, for guests at once ---------------- */
const changeNames: Record<string, string> = { theme: 'المظهر', looks: 'الألوان والخطوط', music: 'الموسيقى', photo: 'الصورة', details: 'التفاصيل' };
const updateMessages: Record<string, string> = {
    theme: 'المظهر الذي اخترته ليس في باقتك. اختر مظهراً منها، أو رقِّ باقتك من «الباقة».',
    looks: 'باقتك لا تشمل اختيار الألوان والخطوط. ارجع إلى ألوان المظهر وخطوطه الأصلية، أو رقِّ باقتك من «الباقة».',
    music: 'باقتك لا تشمل الموسيقى. اختر «بلا موسيقى»، أو رقِّ باقتك من «الباقة».',
    draft: 'أكمل الحقول الناقصة أولاً.',
    details: 'أكمل الحقول الناقصة أولاً.',
};

const updating = ref(false);
const updateProblem = ref<string | null>(null);
/* A draft saved as the owner types isn't in the page's props until its next visit. */
const waiting = computed(() => {
    const others = props.pending.filter((change) => change !== 'details');

    return props.waits_for_update ? (hasDraft.value ? [...others, 'details'] : others) : [];
});

/* The server applies the draft it holds, so the last change is saved first. */
async function update() {
    updating.value = true;
    updateProblem.value = null;
    await saveDraft();

    if (unsaved || drafting.value === 'refused') {
        updating.value = false;
        return;
    }

    await enqueue(
        () =>
            new Promise<void>((done) => {
                const submitted = plain();

                router.post(
                    `${base}/update`,
                    {},
                    {
                        preserveScroll: true,
                        preserveState: true,
                        onSuccess: (page) => {
                            if ((page.flash as Record<string, unknown> | undefined)?.update !== 'applied') return;

                            form.defaults(submitted);
                            form.clearErrors();
                            hasDraft.value = false;
                            missing.value = [];
                            cardDrawnAt.value = Date.now();
                            // What was typed while it was being applied becomes a new draft.
                            if (unsaved || JSON.stringify(plain()) !== JSON.stringify(submitted)) {
                                unsaved = true;
                                void saveDraft();
                            } else {
                                drafting.value = 'idle';
                                applied.value = true;
                            }
                        },
                        onError: (errors) => {
                            updateProblem.value = updateMessages[errors.update ?? ''] ?? 'تعذّر تحديث الدعوة. أعد تحميل الصفحة وحاول مجدداً.';
                            if (errors.update === 'draft' || errors.update === 'details') {
                                form.setError(
                                    Object.fromEntries(missing.value.map((path) => [path, 'هذا الحقل مطلوب.'])) as Partial<Record<keyof Wedding, string>>,
                                );
                            }
                        },
                        onFinish: () => done(),
                    },
                );
            }),
    );
    updating.value = false;
}

const submit = () => (props.waits_for_update ? void update() : apply());

// What a refused update named may be what has just been changed.
watch(
    () => [props.active_theme, props.look, props.music],
    () => {
        updateProblem.value = null;
        applied.value = false;
    },
    { deep: true },
);

function discard() {
    clearTimeout(pause);
    unsaved = false;
    refilling = true;

    void enqueue(
        () =>
            new Promise<void>((done) => {
                router.delete(`${base}/draft`, {
                    preserveScroll: true,
                    // The page stays, so its form goes back to the published details itself.
                    onSuccess: () => {
                        form.defaults(toForm(props.wedding));
                        form.reset();
                        form.clearErrors();
                        hasDraft.value = false;
                        missing.value = [];
                        updateProblem.value = null;
                        drafting.value = 'idle';
                    },
                    onFinish: () => {
                        // Let the reset's own change pass the watcher first.
                        void nextTick(() => (refilling = false));
                        done();
                    },
                });
            }),
    );
}

/* ---------------- Occasion ---------------- */
const changingOccasion = ref(false);
const occasionChanged = ref(false);
const occasionFailed = ref(false);
// Draws the choices again after a failure, back on the one it still is.
const occasionAttempts = ref(0);

/* The server puts its starter text for the occasion into what it keeps, so what was typed is saved first and the
   form is then filled from what comes back. */
async function changeOccasion(occasion: Occasion) {
    changingOccasion.value = true;
    occasionChanged.value = false;
    occasionFailed.value = false;
    await saveDraft();

    if (!unsaved && drafting.value !== 'refused') {
        refilling = true;
        await enqueue(
            () =>
                new Promise<void>((done) => {
                    router.patch(
                        `${base}/occasion`,
                        { occasion },
                        {
                            preserveScroll: true,
                            onSuccess: () => {
                                form.defaults(toForm(props.draft ?? props.wedding));
                                form.reset();
                                form.clearErrors();
                                hasDraft.value = props.draft !== null;
                                missing.value = props.missing ?? [];
                                drafting.value = props.draft ? 'saved' : 'idle';
                                applied.value = false;
                                occasionChanged.value = true;
                            },
                            onFinish: () => {
                                void nextTick(() => (refilling = false));
                                done();
                            },
                        },
                    );
                }),
        );
    }

    changingOccasion.value = false;
    if (!occasionChanged.value) {
        occasionFailed.value = true;
        occasionAttempts.value++;
    }
}

const hasErrors = computed(() => Object.keys(form.errors).length > 0);
const canApply = computed(() => !form.processing && !updating.value && (form.isDirty || hasDraft.value || waiting.value.length > 0));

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
/* The frame reloads when the occasion, the look, the photo or the music changes, since the preview reads them from what is saved. */
const previewUrl = computed(() => {
    const look = previewedTheme.value === props.active_theme ? `&look=${props.look.palette ?? ''}.${props.look.font ?? ''}` : '';
    const photo = props.photo ? `&photo=${encodeURIComponent(props.photo.split('v=')[1] ?? '')}` : '';

    return `${base}/preview?theme=${encodeURIComponent(previewedTheme.value)}&occasion=${props.invitation.occasion}${look}${photo}&music=${props.music ?? ''}`;
});
const previewed = computed(() => previewable(form.data() as WeddingForm, props.placeholder));
const device = ref<'phone' | 'desktop'>('phone');

/* On a phone the editor and the preview take turns. */
const showing = ref<'details' | 'preview'>('details');

// The phone's two views take turns: the one shown is filled.
const viewTab = (shown: boolean) => buttonClass(shown ? 'primary' : 'secondary');
</script>

<template>
    <InvitationLayout :invitation="invitation" :customer="customer" tab="design" wide>
        <div class="mx-auto max-w-6xl px-4 pt-5 pb-2">
            <h2 class="text-xl leading-snug font-bold">تصميم الدعوة</h2>
            <p class="text-ui-muted">اختر المظهر واكتب تفاصيل الدعوة، وشاهد النتيجة مباشرة قبل أن يراها ضيوفك.</p>
            <p v-if="invitation.state !== 'published'" class="mt-1 text-sm text-ui-muted" data-testid="builder-state">
                {{ waits_for_update ? 'الدعوة ليست عند الضيوف الآن. يرونها حين تنشرها من' : 'لا يراها الضيوف حتى تنشرها من' }} <Link :href="`${base}/overview`" class="inline-flex min-h-11 items-center rounded-sm font-medium text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary">نظرة عامة</Link>.
            </p>
        </div>

        <div class="sticky top-0 z-20 flex gap-2 border-b border-ui-divider bg-ui-surface/95 px-4 py-2 backdrop-blur lg:hidden" role="tablist">
            <button type="button" role="tab" :aria-selected="showing === 'details'" :class="viewTab(showing === 'details')" @click="showing = 'details'">
                التفاصيل
            </button>
            <button type="button" role="tab" :aria-selected="showing === 'preview'" :class="viewTab(showing === 'preview')" @click="showing = 'preview'">
                المعاينة
            </button>
        </div>

        <main
            class="mx-auto grid max-w-6xl gap-6 px-4 pt-5 pb-32"
            :class="device === 'desktop' ? 'lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]' : 'lg:grid-cols-[minmax(0,1fr)_390px]'"
        >
            <form class="grid content-start gap-5" :class="{ 'max-lg:hidden': showing !== 'details' }" novalidate @submit.prevent="submit">
                <Notice v-if="justCopied" tone="success">
                    نُسخت الدعوة إلى عنوانها الجديد، ولم تُنسخ رسائل الضيوف. غيّر ما تريد، ثم احفظ ليراه ضيوف هذه النسخة.
                </Notice>

                <Notice v-if="justCreated" tone="success">
                    أُنشئت دعوتك، وفيها نص مبدئي. اختر مظهرها، واكتب أسماءكما وتاريخ الحفل وبرنامجه، ثم احفظها وانشر الدعوة ليراها ضيوفك.
                </Notice>

                <section v-if="hasDraft || waiting.length" class="grid gap-2 rounded-lg border-s-4 border-ui-warning bg-ui-warning-wash px-4 py-3 text-sm" aria-labelledby="draft-heading">
                    <h2 id="draft-heading" class="font-bold">
                        {{ !waits_for_update ? 'لديك مسودة لم تُحفظ بعد' : live ? 'لديك تعديلات لم تصل إلى ضيوفك' : 'لديك تعديلات لم تُعتمد بعد' }}
                    </h2>
                    <p v-if="waiting.length" data-testid="pending-changes">
                        تغيّر: <strong>{{ waiting.map((change) => changeNames[change] ?? change).join('، ') }}</strong>.
                    </p>
                    <p>
                        <template v-if="live">
                            يُحفظ كل ما تغيّره تلقائياً مسودةً. يرى ضيوفك الدعوة كما كانت حتى تضغط «حدّث الدعوة للضيوف».
                        </template>
                        <template v-else-if="waits_for_update">
                            يُحفظ كل ما تغيّره تلقائياً مسودةً. اضغط «اعتمد التعديلات»، أو انشر الدعوة من صفحتها لتصل إلى ضيوفك بتعديلاتها.
                        </template>
                        <template v-else>
                            ما تكتبه يُحفظ تلقائياً مسودةً. اضغط «احفظ التفاصيل» لاعتمادها، ثم انشر الدعوة من صفحتها ليراها الضيوف.
                        </template>
                    </p>
                    <div v-if="missing.length" class="grid gap-1">
                        <p>{{ waits_for_update ? 'قبل التحديث، أكمل:' : 'قبل الحفظ، أكمل:' }}</p>
                        <ul class="list-inside list-disc font-medium">
                            <li v-for="path in missing" :key="path">{{ missingLabel(path, invitation.occasion) }}</li>
                        </ul>
                    </div>
                    <button
                        type="button"
                        class="inline-flex min-h-11 cursor-pointer items-center justify-self-start rounded-lg font-medium text-ui-text underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                        @click="discard"
                    >
                        {{ waits_for_update ? 'تجاهل التعديلات كلها وارجع إلى ما يراه ضيوفك' : 'احذف المسودة وارجع إلى التفاصيل المحفوظة' }}
                    </button>
                </section>

                <ThemePicker
                    v-model="previewedTheme"
                    :themes="themes"
                    :active_theme="active_theme"
                    :guests_theme="guests_theme"
                    :waits="waits_for_update"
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
                    :waits="waits_for_update"
                    :note="packageNote(package, packages, (limits) => limits.looks)"
                    @saved="cardDrawnAt = Date.now()"
                />

                <PhotoAndMusic
                    :photo="photo"
                    :music="music"
                    :base="base"
                    :music-allowed="musicAllowed"
                    :waits="waits_for_update"
                    :music-note="packageNote(package, packages, (limits) => limits.music)"
                />

                <section
                    v-if="can_change_occasion"
                    class="grid gap-3 rounded-xl border border-ui-divider bg-ui-raised px-4.5 py-5"
                >
                    <OccasionPicker :key="occasionAttempts" :model-value="invitation.occasion" :disabled="changingOccasion" describedby="occasion_help" @update:model-value="changeOccasion">
                        <p id="occasion_help" class="-mt-1 text-sm text-ui-muted">
                            يتغيّر معها النص المبدئي وما يقرؤه ضيوفك، ويبقى ما كتبته كما هو. لا يمكن تغييرها بعد نشر الدعوة أول مرة.
                        </p>
                    </OccasionPicker>
                    <Notice v-if="occasionChanged" tone="success">تغيّر نوع المناسبة. راجع النص، ثم احفظ التفاصيل.</Notice>
                    <p v-if="occasionFailed" class="text-sm text-ui-danger" role="alert">لم تتغيّر المناسبة. تحقّق من اتصالك وحاول مجدداً.</p>
                </section>

                <DetailsForm :form="form" :occasion="invitation.occasion" />

                <div
                    class="fixed inset-x-0 bottom-0 z-30 border-t border-ui-divider bg-ui-raised/95 backdrop-blur"
                    :class="{ 'max-lg:hidden': showing !== 'details' }"
                >
                    <div class="mx-auto flex max-w-6xl flex-wrap items-center gap-3 px-4 py-3">
                        <Button type="submit" :disabled="!canApply">
                            <template v-if="live">{{ updating ? 'جارٍ التحديث…' : 'حدّث الدعوة للضيوف' }}</template>
                            <template v-else-if="waits_for_update">{{ updating ? 'جارٍ الحفظ…' : 'اعتمد التعديلات' }}</template>
                            <template v-else>{{ form.processing ? 'جارٍ الحفظ…' : 'احفظ التفاصيل' }}</template>
                        </Button>
                        <p v-if="updateProblem" class="text-sm text-ui-danger" role="alert">{{ updateProblem }}</p>
                        <p v-else class="text-sm" role="status">
                            <span v-if="drafting === 'refused' || (hasErrors && drafting !== 'waiting')" class="text-ui-danger">
                                راجع الحقول المعلّمة بالأحمر.
                            </span>
                            <span v-else-if="drafting === 'signed-out'" class="text-ui-danger">
                                لم تُحفظ المسودة لأن جلستك انتهت. سجّل الدخول من جديد في نافذة أخرى، ثم عدّل أي حقل ليُحفظ ما كتبته.
                            </span>
                            <span v-else-if="drafting === 'failed'" class="text-ui-danger">تعذّر حفظ المسودة. تحقّق من اتصالك، وسنحاول مجدداً عند التعديل التالي.</span>
                            <span v-else-if="drafting === 'waiting' || drafting === 'saving'" class="text-ui-muted">جارٍ حفظ المسودة…</span>
                            <span v-else-if="drafting === 'saved'" class="text-ui-muted">حُفظت المسودة. ضيوفك لا يرونها بعد.</span>
                            <span v-else-if="applied && live" class="text-ui-success">حُدّثت الدعوة، ويراها ضيوفك الآن.</span>
                            <span v-else-if="waiting.length" class="text-ui-muted">حُفظت المسودة. ضيوفك لا يرونها بعد.</span>
                            <span v-else-if="applied" class="text-ui-success">{{ waits_for_update ? 'اعتُمدت التعديلات.' : 'حُفظت التفاصيل.' }} انشر الدعوة من صفحتها ليراها ضيوفك.</span>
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
                    :other-than-guests="previewedTheme !== guests_theme"
                />
            </aside>
        </main>
    </InvitationLayout>
</template>

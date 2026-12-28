<script setup lang="ts">
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import BilingualInput from '@/components/BilingualInput.vue';
import { PREVIEW_DRAFT, PREVIEW_READY } from '@/invitation/preview';
import AdminLayout from '@/layouts/AdminLayout.vue';
import type { AgendaItem, Bilingual, InvitationSummary, ThemeManifest, Wedding } from '@/types';

const props = defineProps<{
    invitation: InvitationSummary;
    themes: ThemeManifest[];
    active_theme: string;
    wedding: Wedding;
}>();

const base = `/dashboard/invitations/${props.invitation.slug}`;
const justCreated = computed(() => usePage().props.status === 'invitation-created');

/* ---------------- Theme ---------------- */
const previewedTheme = ref(props.active_theme);
const previewed = computed(() => props.themes.find((theme) => theme.slug === previewedTheme.value));

/* The share card is drawn on the server from the saved details, so it changes only when they are saved. */
const cardDrawnAt = ref(Date.now());
const cardUrl = computed(() => `${base}/share-card?theme=${encodeURIComponent(previewedTheme.value)}&drawn=${cardDrawnAt.value}`);

function activate(theme: ThemeManifest) {
    router.patch(`${base}/theme`, { theme: theme.slug }, { preserveScroll: true, preserveState: true });
}

/* ---------------- Details ---------------- */
const form = useForm<Wedding>(plainCopy(props.wedding));
const saved = ref(false);

function save() {
    form.patch(`${base}/details`, {
        preserveScroll: true,
        preserveState: true,
        onSuccess: (page: { flash?: Record<string, unknown> }) => {
            if (page.flash?.wedding !== 'saved') return;

            form.defaults();
            saved.value = true;
            cardDrawnAt.value = Date.now();
        },
    });
}

function discard() {
    form.reset();
    form.clearErrors();
}

watch(
    () => form.isDirty,
    (dirty) => {
        if (dirty) saved.value = false;
    },
);

const errors = computed(() => form.errors as Record<string, string | undefined>);
const hasErrors = computed(() => Object.keys(form.errors).length > 0);

function errorsFor(path: string) {
    return { ar: errors.value[`${path}.ar`], en: errors.value[`${path}.en`] };
}

const blank = (): Bilingual => ({ en: '', ar: '' });

function addAgendaItem() {
    const previous = form.agenda[form.agenda.length - 1];

    form.agenda.push({
        title: blank(),
        start: '',
        end: null,
        place: previous ? { ...previous.place } : blank(),
        address: previous ? { ...previous.address } : blank(),
        map: previous?.map ?? null,
    });
}

function moveAgendaItem(index: number, by: -1 | 1) {
    const [item] = form.agenda.splice(index, 1);
    form.agenda.splice(index + by, 0, item as AgendaItem);
}

function removeAgendaItem(index: number) {
    form.agenda.splice(index, 1);
}

const timeZones = computed(() => {
    const zones = Intl.supportedValuesOf('timeZone');

    return zones.includes(form.time_zone) ? zones : [form.time_zone, ...zones];
});

/* ---------------- Live preview ---------------- */
const frame = ref<HTMLIFrameElement | null>(null);
const frameUrl = computed(() => `${base}/preview?theme=${encodeURIComponent(previewedTheme.value)}`);

function sendDraft() {
    frame.value?.contentWindow?.postMessage({ type: PREVIEW_DRAFT, wedding: plainCopy(form.data()) }, window.location.origin);
}

function answerFrame(message: MessageEvent) {
    if (message.origin !== window.location.origin || message.source !== frame.value?.contentWindow) return;
    if (message.data?.type === PREVIEW_READY) sendDraft();
}

watch(() => form.data(), sendDraft, { deep: true });

function warnBeforeLeaving(event: BeforeUnloadEvent) {
    if (form.isDirty) event.preventDefault();
}

onMounted(() => {
    window.addEventListener('message', answerFrame);
    window.addEventListener('beforeunload', warnBeforeLeaving);
});

onBeforeUnmount(() => {
    window.removeEventListener('message', answerFrame);
    window.removeEventListener('beforeunload', warnBeforeLeaving);
});

/** Vue's reactive proxies can be neither cloned nor posted to the frame, so details travel as plain JSON. */
function plainCopy(wedding: Wedding): Wedding {
    return JSON.parse(JSON.stringify(wedding));
}

/* On a phone the editor and the preview take turns. */
const showing = ref<'details' | 'preview'>('details');

const button =
    'inline-flex cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
const iconButton =
    'inline-flex size-8 cursor-pointer items-center justify-center rounded-full border border-line text-muted hover:border-gold hover:text-gold focus-visible:outline-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-40';
const field =
    'w-full rounded-field border border-field bg-card px-3 py-2 text-ink focus:border-gold focus:outline-2 focus:outline-gold-light';
const section = 'grid gap-5 rounded-lg border border-line bg-card px-4.5 py-5';
const heading = 'font-display-ar text-2xl leading-snug text-gold';
</script>

<template>
    <AdminLayout title="مظهر الدعوة ومحتواها">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <div>
                    <h1 class="font-display-ar text-3xl leading-snug text-gold">مظهر الدعوة ومحتواها</h1>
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

        <main class="mx-auto grid max-w-6xl gap-6 px-4 pt-5 pb-32 lg:grid-cols-[minmax(0,1fr)_390px]">
            <form class="grid content-start gap-5" :class="{ 'max-lg:hidden': showing !== 'details' }" novalidate @submit.prevent="save">
                <p v-if="justCreated" class="rounded-xl border border-line bg-card p-4 text-sm text-ink" role="status">
                    أُنشئت دعوتك، وفيها نص مبدئي. اختر مظهرها، واكتب أسماءكما وتاريخ الحفل وبرنامجه، ثم احفظ ليراها ضيوفك.
                </p>
                <section :class="section" aria-labelledby="themes-heading">
                    <div>
                        <h2 id="themes-heading" :class="heading">المظهر</h2>
                        <p class="text-sm text-muted">اضغط على مظهر لمعاينته. لا يتغيّر شيء لضيوفك حتى تختاره.</p>
                    </div>
                    <div class="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-4" role="group" aria-label="المظاهر">
                        <button
                            v-for="theme in themes"
                            :key="theme.slug"
                            type="button"
                            class="grid cursor-pointer gap-1.5 rounded-lg border bg-paper p-2 text-start focus-visible:outline-2 focus-visible:outline-gold"
                            :class="theme.slug === previewedTheme ? 'border-gold ring-2 ring-gold-light' : 'border-line hover:border-gold-light'"
                            :aria-pressed="theme.slug === previewedTheme"
                            :data-theme="theme.slug"
                            @click="previewedTheme = theme.slug"
                        >
                            <span class="flex h-9 overflow-hidden rounded border border-line" aria-hidden="true">
                                <span v-for="colour in theme.swatches" :key="colour" class="flex-1" :style="{ backgroundColor: colour }"></span>
                            </span>
                            <span class="flex items-center justify-between gap-1">
                                <span class="truncate text-sm font-bold">{{ theme.name.ar }}</span>
                                <span v-if="theme.slug === active_theme" class="shrink-0 rounded-full bg-sage-wash px-2 text-[0.7rem] text-sage">الحالي</span>
                            </span>
                            <span class="truncate text-xs text-muted" dir="ltr">{{ theme.name.en }}</span>
                        </button>
                    </div>
                    <div v-if="previewed" class="grid gap-2 rounded-lg border border-line bg-paper px-3.5 py-3">
                        <p class="font-bold">
                            {{ previewed.name.ar }}
                            <span class="text-xs font-normal text-muted" dir="ltr">{{ previewed.name.en }}</span>
                        </p>
                        <p class="text-sm text-muted">{{ previewed.description.ar }}</p>
                        <div class="flex flex-wrap items-center gap-2">
                            <span v-if="previewed.slug === active_theme" class="rounded-full bg-sage-wash px-2.5 py-px text-xs text-sage">المظهر الحالي لضيوفك</span>
                            <button v-else type="button" :class="[button, 'bg-gold text-card']" @click="activate(previewed)">استخدم هذا المظهر</button>
                            <span class="text-xs text-muted">تصميم: {{ previewed.author }}</span>
                        </div>
                        <figure class="mt-1 grid gap-1.5">
                            <img
                                :src="cardUrl"
                                :alt="`بطاقة المشاركة بمظهر ${previewed.name.ar}`"
                                width="1200"
                                height="630"
                                class="aspect-[1200/630] w-full rounded-md border border-line bg-card"
                                loading="lazy"
                            />
                            <figcaption class="text-xs text-muted">
                                بطاقة المشاركة: الصورة التي تظهر مع رابط الدعوة في واتساب وغيره. تُرسم بهذا المظهر من التفاصيل المحفوظة<span v-if="form.isDirty">، فاحفظ تعديلاتك لتظهر فيها</span>.
                            </figcaption>
                        </figure>
                    </div>
                </section>

                <section :class="section" aria-labelledby="couple-heading">
                    <h2 id="couple-heading" :class="heading">العروسان</h2>
                    <BilingualInput v-model="form.groom" label="العريس" required :errors="errorsFor('groom')" />
                    <BilingualInput v-model="form.bride" label="العروس" required :errors="errorsFor('bride')" />
                    <BilingualInput v-model="form.groom_family" label="أهل العريس" :errors="errorsFor('groom_family')" />
                    <BilingualInput v-model="form.bride_family" label="أهل العروس" :errors="errorsFor('bride_family')" />
                </section>

                <section :class="section" aria-labelledby="wording-heading">
                    <div>
                        <h2 id="wording-heading" :class="heading">نص الدعوة</h2>
                        <p class="text-sm text-muted">اترك أي حقل فارغاً في لغة ما ليختفي من الدعوة بتلك اللغة.</p>
                    </div>
                    <BilingualInput v-model="form.title" label="عنوان المناسبة" hint="مثل: حفل الزفاف" :errors="errorsFor('title')" />
                    <BilingualInput
                        v-model="form.invite"
                        label="عبارة الدعوة"
                        hint="تظهر قبل اسمي العروسين مباشرة."
                        multiline
                        :errors="errorsFor('invite')"
                    />
                    <BilingualInput v-model="form.blessing" label="الدعاء" multiline :errors="errorsFor('blessing')" />
                    <BilingualInput v-model="form.closing" label="العبارة الختامية" hint="مثل: حضوركم يكتمل به الفرح" :errors="errorsFor('closing')" />
                </section>

                <section :class="section" aria-labelledby="date-heading">
                    <div>
                        <h2 id="date-heading" :class="heading">الموعد</h2>
                        <p class="text-sm text-muted">يبدأ العدّ التنازلي من موعد أول فقرة في البرنامج.</p>
                    </div>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <label class="grid gap-1">
                            <span class="text-sm font-bold">اليوم <span class="text-rose" aria-hidden="true">*</span></span>
                            <input v-model="form.day" :class="field" type="date" required dir="ltr" :aria-invalid="Boolean(errors.day)" />
                            <span v-if="errors.day" class="text-xs text-rose" role="alert">{{ errors.day }}</span>
                        </label>
                        <label class="grid gap-1">
                            <span class="text-sm font-bold">المنطقة الزمنية</span>
                            <select v-model="form.time_zone" :class="field" dir="ltr" :aria-invalid="Boolean(errors.time_zone)">
                                <option v-for="zone in timeZones" :key="zone" :value="zone">{{ zone }}</option>
                            </select>
                            <span v-if="errors.time_zone" class="text-xs text-rose" role="alert">{{ errors.time_zone }}</span>
                        </label>
                    </div>
                </section>

                <section :class="section" aria-labelledby="agenda-heading">
                    <div>
                        <h2 id="agenda-heading" :class="heading">البرنامج</h2>
                        <p class="text-sm text-muted">فقرات اليوم بالترتيب، مثل عقد القران والاستقبال والعشاء.</p>
                        <p v-if="errors.agenda" class="text-sm text-rose" role="alert">{{ errors.agenda }}</p>
                    </div>

                    <article
                        v-for="(item, index) in form.agenda"
                        :key="index"
                        class="grid gap-4 rounded-lg border border-line bg-paper px-3.5 py-4"
                        :aria-label="`الفقرة ${index + 1}`"
                    >
                        <div class="flex items-center justify-between gap-2">
                            <h3 class="font-bold">
                                الفقرة {{ index + 1 }}<span v-if="item.title.ar" class="font-normal text-muted"> · {{ item.title.ar }}</span>
                            </h3>
                            <div class="flex gap-1.5">
                                <button type="button" :class="iconButton" :disabled="index === 0" aria-label="انقل إلى الأعلى" @click="moveAgendaItem(index, -1)">↑</button>
                                <button
                                    type="button"
                                    :class="iconButton"
                                    :disabled="index === form.agenda.length - 1"
                                    aria-label="انقل إلى الأسفل"
                                    @click="moveAgendaItem(index, 1)"
                                >
                                    ↓
                                </button>
                                <button
                                    type="button"
                                    :class="[iconButton, 'hover:border-rose hover:text-rose']"
                                    :disabled="form.agenda.length === 1"
                                    aria-label="احذف الفقرة"
                                    @click="removeAgendaItem(index)"
                                >
                                    ✕
                                </button>
                            </div>
                        </div>

                        <BilingualInput v-model="item.title" label="اسم الفقرة" required :errors="errorsFor(`agenda.${index}.title`)" />

                        <div class="grid grid-cols-2 gap-4">
                            <label class="grid gap-1">
                                <span class="text-sm font-bold">تبدأ <span class="text-rose" aria-hidden="true">*</span></span>
                                <input v-model="item.start" :class="field" type="time" required dir="ltr" :aria-invalid="Boolean(errors[`agenda.${index}.start`])" />
                                <span v-if="errors[`agenda.${index}.start`]" class="text-xs text-rose" role="alert">{{ errors[`agenda.${index}.start`] }}</span>
                            </label>
                            <label class="grid gap-1">
                                <span class="text-sm font-bold">تنتهي <span class="text-xs font-normal text-muted">(اختياري)</span></span>
                                <input
                                    :value="item.end ?? ''"
                                    :class="field"
                                    type="time"
                                    dir="ltr"
                                    :aria-invalid="Boolean(errors[`agenda.${index}.end`])"
                                    @input="item.end = ($event.target as HTMLInputElement).value || null"
                                />
                                <span v-if="errors[`agenda.${index}.end`]" class="text-xs text-rose" role="alert">{{ errors[`agenda.${index}.end`] }}</span>
                            </label>
                        </div>

                        <BilingualInput v-model="item.place" label="المكان" :errors="errorsFor(`agenda.${index}.place`)" />
                        <BilingualInput v-model="item.address" label="العنوان" :errors="errorsFor(`agenda.${index}.address`)" />

                        <label class="grid gap-1">
                            <span class="text-sm font-bold">رابط الخريطة <span class="text-xs font-normal text-muted">(اختياري)</span></span>
                            <input
                                :value="item.map ?? ''"
                                :class="field"
                                type="url"
                                dir="ltr"
                                placeholder="https://maps.google.com/…"
                                :aria-invalid="Boolean(errors[`agenda.${index}.map`])"
                                @input="item.map = ($event.target as HTMLInputElement).value || null"
                            />
                            <span v-if="errors[`agenda.${index}.map`]" class="text-xs text-rose" role="alert">{{ errors[`agenda.${index}.map`] }}</span>
                        </label>
                    </article>

                    <button type="button" :class="[button, 'justify-self-start text-gold']" :disabled="form.agenda.length >= 12" @click="addAgendaItem">
                        + أضف فقرة
                    </button>
                </section>

                <section :class="section" aria-labelledby="notes-heading">
                    <div>
                        <h2 id="notes-heading" :class="heading">ملاحظات للضيوف</h2>
                        <p class="text-sm text-muted">اختيارية. تظهر تحت البرنامج.</p>
                    </div>
                    <BilingualInput v-model="form.dress_code" label="الزي" :errors="errorsFor('dress_code')" />
                    <BilingualInput v-model="form.rsvp_by" label="تأكيد الحضور" hint="مثل: قبل ١٠ ديسمبر على ٠٥٠٠٠٠٠٠٠٠" :errors="errorsFor('rsvp_by')" />
                </section>

                <div
                    class="fixed inset-x-0 bottom-0 z-30 border-t border-line bg-card/95 backdrop-blur"
                    :class="{ 'max-lg:hidden': showing !== 'details' }"
                >
                    <div class="mx-auto flex max-w-6xl flex-wrap items-center gap-3 px-4 py-3">
                        <button type="submit" :class="[button, 'bg-gold text-card']" :disabled="form.processing || !form.isDirty">
                            {{ form.processing ? 'جارٍ الحفظ…' : 'احفظ وانشر للضيوف' }}
                        </button>
                        <button type="button" :class="[button, 'text-gold']" :disabled="form.processing || !form.isDirty" @click="discard">
                            تراجع عن التعديلات
                        </button>
                        <p class="text-sm" role="status">
                            <span v-if="hasErrors" class="text-rose">لم تُحفظ التعديلات. راجع الحقول المعلّمة بالأحمر.</span>
                            <span v-else-if="form.isDirty" class="text-muted">تعديلات غير محفوظة. المعاينة تعرضها، وضيوفك لا يرونها بعد.</span>
                            <span v-else-if="saved" class="text-sage">حُفظت التفاصيل، ويراها ضيوفك الآن.</span>
                        </p>
                    </div>
                </div>
            </form>

            <aside class="lg:sticky lg:top-4 lg:self-start" :class="{ 'max-lg:hidden': showing !== 'preview' }" aria-label="معاينة الدعوة">
                <div class="mb-2 flex items-center justify-between gap-2 text-sm">
                    <p class="text-muted">
                        معاينة: <strong class="text-ink">{{ previewed?.name.ar }}</strong>
                        <span v-if="previewedTheme !== active_theme" class="text-xs"> (ليس المظهر الحالي)</span>
                    </p>
                    <a class="text-gold underline underline-offset-4" :href="frameUrl" target="_blank" rel="noopener">افتح النسخة المحفوظة</a>
                </div>
                <div class="mx-auto w-full max-w-[390px] overflow-hidden rounded-[2rem] border-8 border-ink bg-ink shadow-xl">
                    <iframe
                        ref="frame"
                        :key="frameUrl"
                        :src="frameUrl"
                        title="معاينة الدعوة"
                        class="block h-[min(780px,calc(100dvh-7rem))] w-full rounded-[1.4rem] bg-paper"
                    ></iframe>
                </div>
            </aside>
        </main>
    </AdminLayout>
</template>

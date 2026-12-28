<script setup lang="ts">
import type { InertiaForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import BilingualInput from '@/components/BilingualInput.vue';
import type { AgendaItem, Bilingual, Wedding } from '@/types';

const props = defineProps<{ form: InertiaForm<Wedding> }>();

/* The form is the builder's, so the draft it saves and the details it applies are the same object. */
const form = props.form;

const errors = computed(() => form.errors as Record<string, string | undefined>);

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

    return !form.time_zone || zones.includes(form.time_zone) ? zones : [form.time_zone, ...zones];
});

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
                    <option v-if="!form.time_zone" value="" disabled>اختر المنطقة الزمنية</option>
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
</template>

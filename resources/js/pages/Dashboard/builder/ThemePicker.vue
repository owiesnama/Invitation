<script setup lang="ts">
import { computed } from 'vue';

import { includesTheme, packageNote } from '@/pages/Dashboard/packages';
import type { PackageOffer, ThemeManifest } from '@/types';

const props = defineProps<{
    themes: ThemeManifest[];
    /** The theme guests see. */
    active_theme: string;
    /** The share card of the theme being looked at, drawn from the applied details. */
    cardUrl: string;
    /** Whether there are changes the share card doesn't show yet. */
    dirty: boolean;
    /** The invitation's package, or null before it has one. */
    package: PackageOffer | null;
    packages: PackageOffer[];
}>();

const emit = defineEmits<{ activate: [slug: string] }>();

/** The theme being looked at in the preview. */
const previewed = defineModel<string>({ required: true });
const current = computed(() => props.themes.find((theme) => theme.slug === previewed.value));
const noteFor = (slug: string) => packageNote(props.package, props.packages, (limits) => includesTheme(limits, slug));
// Before a package, any theme can be chosen to try; with one, only those it includes.
const usable = (slug: string) => !props.package || includesTheme(props.package.limits, slug);

const button =
    'inline-flex cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
</script>

<template>
    <section class="grid gap-5 rounded-lg border border-line bg-card px-4.5 py-5" aria-labelledby="themes-heading">
        <div>
            <h2 id="themes-heading" class="font-display-ar text-2xl leading-snug text-gold">المظهر</h2>
            <p class="text-sm text-muted">اضغط على مظهر لمعاينته. لا يتغيّر شيء حتى تختاره.</p>
        </div>
        <div class="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-4" role="group" aria-label="المظاهر">
            <button
                v-for="theme in themes"
                :key="theme.slug"
                type="button"
                class="grid cursor-pointer gap-1.5 rounded-lg border bg-paper p-2 text-start focus-visible:outline-2 focus-visible:outline-gold"
                :class="theme.slug === previewed ? 'border-gold ring-2 ring-gold-light' : 'border-line hover:border-gold-light'"
                :aria-pressed="theme.slug === previewed"
                :data-theme="theme.slug"
                @click="previewed = theme.slug"
            >
                <span class="flex h-9 overflow-hidden rounded border border-line" aria-hidden="true">
                    <span v-for="colour in theme.swatches" :key="colour" class="flex-1" :style="{ backgroundColor: colour }"></span>
                </span>
                <span class="flex items-center justify-between gap-1">
                    <span class="truncate text-sm font-bold">{{ theme.name.ar }}</span>
                    <span v-if="theme.slug === active_theme" class="shrink-0 rounded-full bg-sage-wash px-2 text-[0.7rem] text-sage">الحالي</span>
                </span>
                <span class="truncate text-xs text-muted" dir="ltr">{{ theme.name.en }}</span>
                <span v-if="noteFor(theme.slug)" class="truncate text-[0.7rem] text-rose" data-package-note>{{ noteFor(theme.slug) }}</span>
            </button>
        </div>
        <div v-if="current" class="grid gap-2 rounded-lg border border-line bg-paper px-3.5 py-3">
            <p class="font-bold">
                {{ current.name.ar }}
                <span class="text-xs font-normal text-muted" dir="ltr">{{ current.name.en }}</span>
            </p>
            <p class="text-sm text-muted">{{ current.description.ar }}</p>
            <div class="flex flex-wrap items-center gap-2">
                <span v-if="current.slug === active_theme" class="rounded-full bg-sage-wash px-2.5 py-px text-xs text-sage">المظهر المختار</span>
                <button v-else-if="usable(current.slug)" type="button" :class="[button, 'bg-gold text-card']" @click="emit('activate', current.slug)">
                    استخدم هذا المظهر
                </button>
                <span v-else class="text-sm text-rose">{{ noteFor(current.slug) }}، فلا يمكن اختياره.</span>
                <span class="text-xs text-muted">تصميم: {{ current.author }}</span>
            </div>
            <figure class="mt-1 grid gap-1.5">
                <img
                    :src="cardUrl"
                    :alt="`بطاقة المشاركة بمظهر ${current.name.ar}`"
                    width="1200"
                    height="630"
                    class="aspect-[1200/630] w-full rounded-md border border-line bg-card"
                    loading="lazy"
                />
                <figcaption class="text-xs text-muted">
                    بطاقة المشاركة: الصورة التي تظهر مع رابط الدعوة في واتساب وغيره. تُرسم بهذا المظهر من التفاصيل المحفوظة<span v-if="dirty">، فاحفظ تعديلاتك لتظهر فيها</span>.
                </figcaption>
            </figure>
        </div>
    </section>
</template>

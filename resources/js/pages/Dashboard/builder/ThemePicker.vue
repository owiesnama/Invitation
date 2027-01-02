<script setup lang="ts">
import { computed } from 'vue';

import { includesTheme, packageNote } from '@/packages';
import Button from '@/platform/Button.vue';
import type { PackageOffer, ThemeManifest } from '@/types';

const props = defineProps<{
    themes: ThemeManifest[];
    /** The theme chosen, which may wait for an update. */
    active_theme: string;
    /** The theme guests see. */
    guests_theme: string;
    /** Whether a choice waits for an update, and so may be tried whatever the package. */
    waits: boolean;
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
// Any theme can be chosen to try before a package, or once a choice waits for an update, which checks the package.
const usable = (slug: string) => props.waits || !props.package || includesTheme(props.package.limits, slug);
</script>

<template>
    <section class="grid gap-5 rounded-xl border border-ui-divider bg-ui-raised px-4.5 py-5" aria-labelledby="themes-heading">
        <div>
            <h2 id="themes-heading" class="text-xl leading-snug font-bold">المظهر</h2>
            <p class="text-sm text-ui-muted">اضغط على مظهر لمعاينته. لا يتغيّر شيء حتى تختاره{{ waits ? '، ولا يراه ضيوفك حتى تحدّث الدعوة' : '' }}.</p>
        </div>
        <div class="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-4" role="group" aria-label="المظاهر">
            <button
                v-for="theme in themes"
                :key="theme.slug"
                type="button"
                class="grid min-h-11 cursor-pointer gap-1.5 rounded-lg border bg-ui-raised p-2 text-start focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                :class="theme.slug === previewed ? 'border-ui-primary ring-2 ring-ui-primary' : 'border-ui-control hover:bg-ui-primary-wash'"
                :aria-pressed="theme.slug === previewed"
                :data-theme="theme.slug"
                @click="previewed = theme.slug"
            >
                <span class="flex h-9 overflow-hidden rounded border border-ui-divider" aria-hidden="true">
                    <span v-for="colour in theme.swatches" :key="colour" class="flex-1" :style="{ backgroundColor: colour }"></span>
                </span>
                <span class="flex items-center justify-between gap-1">
                    <span class="truncate text-sm font-bold">{{ theme.name.ar }}</span>
                    <span v-if="theme.slug === guests_theme" class="shrink-0 rounded-full bg-ui-success-wash px-2 text-xs text-ui-success">الحالي</span>
                    <span v-else-if="theme.slug === active_theme" class="shrink-0 rounded-full bg-ui-warning-wash px-2 text-xs text-ui-text">في المسودة</span>
                </span>
                <span class="truncate text-xs text-ui-muted" dir="ltr">{{ theme.name.en }}</span>
                <span v-if="noteFor(theme.slug)" class="truncate text-xs text-ui-danger" data-package-note>{{ noteFor(theme.slug) }}</span>
            </button>
        </div>
        <div v-if="current" class="grid gap-2 rounded-lg bg-ui-surface px-3.5 py-3">
            <p class="font-bold">
                {{ current.name.ar }}
                <span class="text-xs font-normal text-ui-muted" dir="ltr">{{ current.name.en }}</span>
            </p>
            <p class="text-sm text-ui-muted">{{ current.description.ar }}</p>
            <div class="flex flex-wrap items-center gap-2">
                <span v-if="current.slug === active_theme" class="rounded-full bg-ui-success-wash px-2.5 py-px text-sm text-ui-success">المظهر المختار</span>
                <Button v-else-if="usable(current.slug)" @click="emit('activate', current.slug)">استخدم هذا المظهر</Button>
                <span v-else class="text-sm text-ui-danger">{{ noteFor(current.slug) }}، فلا يمكن اختياره.</span>
                <span v-if="waits && noteFor(current.slug)" class="text-sm text-ui-danger">{{ noteFor(current.slug) }}. جرّبه هنا، ولا يصل إلى ضيوفك إلا بباقة تشمله.</span>
                <span class="text-xs text-ui-muted">تصميم: {{ current.author }}</span>
            </div>
            <figure class="mt-1 grid gap-1.5">
                <img
                    :src="cardUrl"
                    :alt="`بطاقة المشاركة بمظهر ${current.name.ar}`"
                    width="1200"
                    height="630"
                    class="aspect-[1200/630] w-full rounded-md border border-ui-divider bg-ui-raised"
                    loading="lazy"
                />
                <figcaption class="text-xs text-ui-muted">
                    بطاقة المشاركة: الصورة التي تظهر مع رابط الدعوة في واتساب وغيره. تُرسم بهذا المظهر من التفاصيل المحفوظة<span v-if="dirty">، {{ waits ? 'فتظهر تعديلاتك فيها حين تحدّث الدعوة' : 'فاحفظ تعديلاتك لتظهر فيها' }}</span>.
                </figcaption>
            </figure>
        </div>
    </section>
</template>

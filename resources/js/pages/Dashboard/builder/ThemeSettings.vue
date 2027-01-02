<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';

import type { Look, LookChoice, ThemeManifest } from '@/types';

const props = defineProps<{
    /** The chosen theme: settings apply to it alone. */
    theme: ThemeManifest;
    look: Look;
    /** Where the settings are saved. */
    url: string;
    /** Whether the package lets the couple choose; without, only the theme's own may be. */
    allowed: boolean;
    /** Whether a choice waits for an update. */
    waits: boolean;
    /** Which package includes choosing, or that this one doesn't. */
    note: string | null;
}>();

const emit = defineEmits<{ saved: [] }>();

const saving = ref(false);
const failed = ref(false);

function choose(change: Partial<Pick<Look, 'palette' | 'font'>>) {
    saving.value = true;
    failed.value = false;

    router.patch(
        props.url,
        { palette: props.look.palette, font: props.look.font, ...change },
        {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => emit('saved'),
            onError: () => (failed.value = true),
            onFinish: () => (saving.value = false),
        },
    );
}

// The theme's own palette and font are its first; they can always be gone back to.
const locked = (options: LookChoice[], key: string) => !props.allowed && options[0]?.key !== key;

const swatchesOf = (palette: LookChoice) => (palette.swatches.length ? palette.swatches : props.theme.swatches);

const option =
    'grid min-h-11 cursor-pointer gap-1.5 rounded-lg border bg-ui-raised p-2 text-start focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary disabled:cursor-wait disabled:hover:bg-ui-raised';
// Out of the package: drawn as unavailable, unlike an option only waiting while a choice is saved.
const unavailable = 'text-ui-control disabled:cursor-not-allowed!';
</script>

<template>
    <section class="grid gap-5 rounded-xl border border-ui-divider bg-ui-raised px-4.5 py-5" aria-labelledby="look-heading">
        <div>
            <h2 id="look-heading" class="text-xl leading-snug font-bold">ألوان «{{ theme.name.ar }}» وخطوطه</h2>
            <p class="text-sm text-ui-muted">{{ waits ? 'تُحفظ اختياراتك في المسودة، ولا يراها ضيوفك حتى تحدّث الدعوة. وتتبعها بطاقة المشاركة.' : 'تُحفظ اختياراتك فوراً، ويراها ضيوفك حين تنشر الدعوة، وتتبعها بطاقة المشاركة.' }}</p>
            <p v-if="note" class="text-sm text-ui-danger" data-package-note>
                {{ note }}<template v-if="waits">. جرّبها هنا، ولا تصل إلى ضيوفك إلا بباقة تشملها.</template><template v-else-if="!allowed">، فيرى الضيوف ألوان المظهر وخطوطه الأصلية.</template>
            </p>
        </div>

        <div v-if="theme.settings.palettes.length" class="grid gap-2">
            <h3 class="text-sm font-bold">الألوان</h3>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3" role="group" aria-label="الألوان">
                <button
                    v-for="palette in theme.settings.palettes"
                    :key="palette.key"
                    type="button"
                    :class="[
                        option,
                        palette.key === look.palette ? 'border-ui-primary ring-2 ring-ui-primary' : 'border-ui-control hover:bg-ui-primary-wash',
                        locked(theme.settings.palettes, palette.key) && unavailable,
                    ]"
                    :aria-pressed="palette.key === look.palette"
                    :disabled="saving || locked(theme.settings.palettes, palette.key)"
                    :data-palette="palette.key"
                    @click="choose({ palette: palette.key })"
                >
                    <span class="flex h-7 overflow-hidden rounded border border-ui-divider" aria-hidden="true">
                        <span v-for="colour in swatchesOf(palette)" :key="colour" class="flex-1" :style="{ backgroundColor: colour }"></span>
                    </span>
                    <span class="truncate text-sm font-bold">{{ palette.name.ar }}</span>
                    <span class="truncate text-xs text-ui-muted" dir="ltr">{{ palette.name.en }}</span>
                </button>
            </div>
        </div>

        <div v-if="theme.settings.fonts.length" class="grid gap-2">
            <h3 class="text-sm font-bold">الخطوط</h3>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3" role="group" aria-label="الخطوط">
                <button
                    v-for="font in theme.settings.fonts"
                    :key="font.key"
                    type="button"
                    :class="[
                        option,
                        font.key === look.font ? 'border-ui-primary ring-2 ring-ui-primary' : 'border-ui-control hover:bg-ui-primary-wash',
                        locked(theme.settings.fonts, font.key) && unavailable,
                    ]"
                    :aria-pressed="font.key === look.font"
                    :disabled="saving || locked(theme.settings.fonts, font.key)"
                    :data-font="font.key"
                    @click="choose({ font: font.key })"
                >
                    <span class="truncate text-sm font-bold">{{ font.name.ar }}</span>
                    <span class="truncate text-xs text-ui-muted" dir="ltr">{{ font.name.en }}</span>
                </button>
            </div>
        </div>

        <p v-if="failed" class="text-sm text-ui-danger" role="alert">لم يُحفظ اختيارك. أعد تحميل الصفحة وحاول مجدداً.</p>
    </section>
</template>

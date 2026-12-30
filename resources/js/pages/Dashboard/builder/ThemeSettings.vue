<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';

import type { Look, LookChoice, ThemeManifest } from '@/types';

const props = defineProps<{
    /** The theme guests see: settings apply to it alone. */
    theme: ThemeManifest;
    look: Look;
    /** Where the settings are saved. */
    url: string;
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

const swatchesOf = (palette: LookChoice) => (palette.swatches.length ? palette.swatches : props.theme.swatches);

const option =
    'grid cursor-pointer gap-1.5 rounded-lg border bg-paper p-2 text-start focus-visible:outline-2 focus-visible:outline-gold disabled:cursor-wait';
</script>

<template>
    <section class="grid gap-5 rounded-lg border border-line bg-card px-4.5 py-5" aria-labelledby="look-heading">
        <div>
            <h2 id="look-heading" class="font-display-ar text-2xl leading-snug text-gold">ألوان «{{ theme.name.ar }}» وخطوطه</h2>
            <p class="text-sm text-muted">اختياراتك تُحفظ فوراً، ويراها ضيوفك ما دامت الدعوة منشورة، وتتبعها بطاقة المشاركة.</p>
        </div>

        <div v-if="theme.settings.palettes.length" class="grid gap-2">
            <h3 class="text-sm font-bold">الألوان</h3>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3" role="group" aria-label="الألوان">
                <button
                    v-for="palette in theme.settings.palettes"
                    :key="palette.key"
                    type="button"
                    :class="[option, palette.key === look.palette ? 'border-gold ring-2 ring-gold-light' : 'border-line hover:border-gold-light']"
                    :aria-pressed="palette.key === look.palette"
                    :disabled="saving"
                    :data-palette="palette.key"
                    @click="choose({ palette: palette.key })"
                >
                    <span class="flex h-7 overflow-hidden rounded border border-line" aria-hidden="true">
                        <span v-for="colour in swatchesOf(palette)" :key="colour" class="flex-1" :style="{ backgroundColor: colour }"></span>
                    </span>
                    <span class="truncate text-sm font-bold">{{ palette.name.ar }}</span>
                    <span class="truncate text-xs text-muted" dir="ltr">{{ palette.name.en }}</span>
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
                    :class="[option, font.key === look.font ? 'border-gold ring-2 ring-gold-light' : 'border-line hover:border-gold-light']"
                    :aria-pressed="font.key === look.font"
                    :disabled="saving"
                    :data-font="font.key"
                    @click="choose({ font: font.key })"
                >
                    <span class="truncate text-sm font-bold">{{ font.name.ar }}</span>
                    <span class="truncate text-xs text-muted" dir="ltr">{{ font.name.en }}</span>
                </button>
            </div>
        </div>

        <p v-if="failed" class="text-sm text-rose" role="alert">لم يُحفظ اختيارك. أعد تحميل الصفحة وحاول مجدداً.</p>
    </section>
</template>

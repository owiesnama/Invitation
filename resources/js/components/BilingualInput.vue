<script setup lang="ts" generic="T extends Wording">
import type { Lang, Wording } from '@/types';

/* One piece of the couple's wording, typed in Arabic and English side by side. Used by the admin panel. */
const props = defineProps<{
    label: string;
    hint?: string;
    multiline?: boolean;
    required?: boolean;
    errors?: Partial<Record<Lang, string>>;
}>();

const model = defineModel<T>({ required: true });

const languages: Array<{ lang: Lang; name: string; dir: 'rtl' | 'ltr' }> = [
    { lang: 'ar', name: 'عربي', dir: 'rtl' },
    { lang: 'en', name: 'English', dir: 'ltr' },
];

function update(lang: Lang, value: string) {
    model.value = { ...model.value, [lang]: value } as T;
}

const field =
    'w-full rounded-field border border-field bg-card px-3 py-2 text-ink placeholder:text-muted/70 focus:border-gold focus:outline-2 focus:outline-gold-light';
</script>

<template>
    <fieldset class="grid gap-1.5">
        <legend class="mb-1.5 text-sm font-bold">
            {{ label }}<span v-if="required" class="text-rose" aria-hidden="true"> *</span>
        </legend>
        <div class="grid gap-2 sm:grid-cols-2">
            <label v-for="{ lang, name, dir } in languages" :key="lang" class="grid gap-1">
                <span class="text-xs text-muted">{{ name }}</span>
                <textarea
                    v-if="multiline"
                    :class="field"
                    :dir="dir"
                    :lang="lang"
                    rows="3"
                    :value="model[lang] ?? ''"
                    :required="props.required"
                    :aria-invalid="Boolean(errors?.[lang])"
                    @input="update(lang, ($event.target as HTMLTextAreaElement).value)"
                ></textarea>
                <input
                    v-else
                    :class="field"
                    :dir="dir"
                    :lang="lang"
                    type="text"
                    :value="model[lang] ?? ''"
                    :required="props.required"
                    :aria-invalid="Boolean(errors?.[lang])"
                    @input="update(lang, ($event.target as HTMLInputElement).value)"
                />
                <span v-if="errors?.[lang]" class="text-xs text-rose" role="alert">{{ errors[lang] }}</span>
            </label>
        </div>
        <p v-if="hint" class="text-xs text-muted">{{ hint }}</p>
    </fieldset>
</template>

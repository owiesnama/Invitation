<script setup lang="ts" generic="T extends Wording">
import { useId } from 'vue';

import type { Lang, Wording } from '@/types';

/* One piece of the couple's wording, typed in Arabic and English side by side, in the builder. */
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

function describedBy(lang: Lang) {
    return [props.errors?.[lang] ? `${id}-${lang}-error` : null, props.hint ? `${id}-hint` : null].filter(Boolean).join(' ') || undefined;
}

function update(lang: Lang, value: string) {
    model.value = { ...model.value, [lang]: value } as T;
}

const id = useId();

const field =
    'min-h-11 w-full rounded-lg border border-ui-control bg-ui-raised px-3 py-2 text-ui-text placeholder:text-ui-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary aria-invalid:border-ui-danger';
</script>

<template>
    <fieldset class="grid gap-1.5">
        <legend class="mb-1.5 text-sm font-bold text-ui-text">
            {{ label }}<span v-if="required" class="text-ui-danger" aria-hidden="true"> *</span>
        </legend>
        <div class="grid gap-2 sm:grid-cols-2">
            <label v-for="{ lang, name, dir } in languages" :key="lang" class="grid gap-1">
                <span class="text-sm text-ui-muted">{{ name }}</span>
                <textarea
                    v-if="multiline"
                    :class="field"
                    :dir="dir"
                    :lang="lang"
                    rows="3"
                    :value="model[lang] ?? ''"
                    :required="props.required"
                    :aria-invalid="Boolean(errors?.[lang])"
                    :aria-describedby="describedBy(lang)"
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
                    :aria-describedby="describedBy(lang)"
                    @input="update(lang, ($event.target as HTMLInputElement).value)"
                />
                <span v-if="errors?.[lang]" :id="`${id}-${lang}-error`" class="text-sm text-ui-danger" role="alert">{{ errors[lang] }}</span>
            </label>
        </div>
        <p v-if="hint" :id="`${id}-hint`" class="text-sm text-ui-muted">{{ hint }}</p>
    </fieldset>
</template>

<script setup lang="ts">
import { computed } from 'vue';

/* A labelled text field with its hint and error tied to it. It draws an `<input>` by default, given every attribute
   passed (`type`, `autocomplete`, `required` and the rest); a `<select>` or `<textarea>` goes in the slot, which binds
   the same attributes through `control`. */
defineOptions({ inheritAttrs: false });

const props = defineProps<{ id: string; label: string; hint?: string | null; error?: string | null }>();

const model = defineModel<string | number | null>();

const describedBy = computed(
    () => [props.hint ? `${props.id}-hint` : null, props.error ? `${props.id}-error` : null].filter(Boolean).join(' ') || undefined,
);

const control = computed(() => ({
    id: props.id,
    'aria-describedby': describedBy.value,
    'aria-invalid': props.error ? true : undefined,
    class: [
        'min-h-11 w-full rounded-lg border bg-ui-raised px-3 py-2 text-base text-ui-text',
        'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary',
        '[&[readonly]]:text-ui-muted',
        props.error ? 'border-ui-danger' : 'border-ui-control',
    ],
}));
</script>

<template>
    <div class="grid gap-1.5 text-start">
        <label :for="id" class="text-sm font-medium text-ui-text">{{ label }}</label>
        <slot :control="control">
            <input v-model="model" v-bind="{ ...$attrs, ...control }" />
        </slot>
        <p v-if="hint" :id="`${id}-hint`" class="text-sm text-ui-muted">{{ hint }}</p>
        <p v-if="error" :id="`${id}-error`" class="text-sm text-ui-danger" role="alert">{{ error }}</p>
    </div>
</template>

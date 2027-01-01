<script setup lang="ts">
import { occasionChoices } from '@/occasions';
import type { Occasion } from '@/types';

/* What an invitation is for, one of the occasions offered. */
defineProps<{ disabled?: boolean; describedby?: string }>();

const occasion = defineModel<Occasion>({ required: true });
</script>

<template>
    <fieldset class="grid gap-3" :aria-describedby="describedby" :disabled="disabled">
        <legend class="text-sm font-medium">نوع المناسبة</legend>
        <slot />
        <div class="grid grid-cols-1 gap-2 min-[25rem]:grid-cols-3" data-testid="occasion-picker">
            <label
                v-for="choice in occasionChoices"
                :key="choice.value"
                class="flex min-h-11 cursor-pointer items-center gap-2 rounded-lg border border-ui-control bg-ui-raised px-3 py-2 text-sm hover:bg-ui-primary-wash has-checked:border-ui-primary has-checked:bg-ui-primary-wash has-checked:font-bold has-disabled:cursor-not-allowed has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-ui-primary"
            >
                <input v-model="occasion" type="radio" name="occasion" :value="choice.value" class="size-4 flex-none accent-ui-primary" />
                {{ choice.name }}
            </label>
        </div>
    </fieldset>
</template>

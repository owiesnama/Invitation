<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import { buttonClass, type ButtonVariant } from '@/platform/button';

/* The platform's one button: a `<button>`, or an Inertia link when it has an `href`. Anything else given, such as
   `method`, `as` or `:disabled`, goes to the element. */
const props = withDefaults(
    defineProps<{
        variant?: ButtonVariant;
        href?: string;
        type?: 'button' | 'submit';
    }>(),
    { variant: 'primary', href: undefined, type: 'button' },
);

const classes = computed(() => buttonClass(props.variant));
</script>

<template>
    <Link v-if="href" :href="href" :class="classes"><slot /></Link>
    <button v-else :type="type" :class="classes"><slot /></button>
</template>

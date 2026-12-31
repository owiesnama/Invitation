<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

/* The platform's one button: a `<button>`, or an Inertia link when it has an `href`. Anything else given, such as
   `method`, `as` or `:disabled`, goes to the element. */
const props = withDefaults(
    defineProps<{
        variant?: 'primary' | 'secondary' | 'tertiary' | 'danger';
        href?: string;
        type?: 'button' | 'submit';
    }>(),
    { variant: 'primary', href: undefined, type: 'button' },
);

const variants = {
    primary: 'px-5 border-ui-primary bg-ui-primary text-ui-on-primary hover:bg-ui-primary/90',
    secondary: 'px-5 border-ui-control bg-ui-raised text-ui-primary hover:bg-ui-primary-wash',
    tertiary: 'border-transparent px-2 text-ui-primary underline underline-offset-4 hover:bg-ui-primary-wash',
    danger: 'px-5 border-ui-danger bg-ui-danger text-ui-on-primary hover:bg-ui-danger/90',
};

const classes = computed(() => [
    'inline-flex min-h-11 cursor-pointer items-center justify-center gap-2 rounded-lg border py-2 text-base font-medium',
    'transition-colors duration-150 motion-reduce:transition-none',
    'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary',
    'disabled:cursor-not-allowed disabled:border-ui-control disabled:bg-ui-raised disabled:text-ui-control',
    variants[props.variant],
]);
</script>

<template>
    <Link v-if="href" :href="href" :class="classes"><slot /></Link>
    <button v-else :type="type" :class="classes"><slot /></button>
</template>

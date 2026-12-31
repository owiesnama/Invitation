<script setup lang="ts">
/* A raised panel for one piece of a page: a form, a list's item, a section. `danger` edges one whose action can't be
   undone. */
withDefaults(defineProps<{ as?: string; danger?: boolean }>(), { as: 'section', danger: false });
</script>

<template>
    <component :is="as" :class="['grid gap-4 rounded-xl border bg-ui-raised p-6 text-ui-text', danger ? 'border-ui-danger' : 'border-ui-divider']">
        <slot />
    </component>
</template>

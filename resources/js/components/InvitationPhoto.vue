<script setup lang="ts">
defineProps<{
    /** Where the couple's photo is served; nothing is drawn without one. */
    src: string | null;
    alt: string;
}>();
</script>

<!-- The couple's photo in the theme's frame shape (`--radius-photo`), bordered in its line colour. -->
<template>
    <figure v-if="src" class="invitation-photo">
        <img
            :src="src"
            :alt="alt"
            decoding="async"
            class="aspect-[4/5] w-full rounded-(--radius-photo) border border-line bg-card object-cover"
        />
    </figure>
</template>

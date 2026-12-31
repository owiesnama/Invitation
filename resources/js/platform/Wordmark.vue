<script setup lang="ts">
/* The platform's name, the one place its calligraphic face is drawn. */
withDefaults(defineProps<{ size?: 'header' | 'hero'; latin?: boolean }>(), { size: 'header', latin: false });
</script>

<template>
    <span class="inline-grid justify-items-center gap-2 leading-none">
        <span lang="ar" :class="['font-ui-wordmark text-ui-primary', size === 'hero' ? 'text-6xl leading-snug' : 'text-3xl leading-normal']">مرحب</span>
        <span v-if="latin" lang="en" dir="ltr" class="text-sm tracking-[0.3em] text-ui-muted uppercase">Marhab</span>
    </span>
</template>

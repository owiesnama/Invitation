<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { onMounted } from 'vue';

defineProps<{ title: string }>();

onMounted(() => {
    document.documentElement.lang = 'ar';
    document.documentElement.dir = 'rtl';
});
</script>

<template>
    <Head>
        <title>{{ title }} · لوحة العروسين</title>
        <meta name="robots" content="noindex, nofollow" />
    </Head>

    <div class="min-h-screen bg-paper font-sans text-base leading-relaxed text-ink">
        <slot />
    </div>
</template>

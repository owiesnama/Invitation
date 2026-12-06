<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed } from 'vue';

import { themeComponent } from '@/themes';
import type { ThemeProps } from '@/types';

const props = defineProps<ThemeProps & { theme: string }>();

const Theme = computed(() => themeComponent(props.theme));

const title = computed(() => {
    const { groom, bride } = props.wedding;

    return `دعوة زفاف ${groom.ar} و${bride.ar} · ${groom.en} & ${bride.en}'s Wedding`;
});
</script>

<template>
    <Head>
        <title>{{ title }}</title>
    </Head>

    <component :is="Theme" :wedding="wedding" :approved_wishes="approved_wishes" :own_wish="own_wish" />
</template>

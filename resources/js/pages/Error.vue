<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();
</script>

<template>
    <Head :title="String(error.status)" />

    <div class="flex min-h-screen items-center justify-center bg-ui-surface px-6 font-ui text-ui-text">
        <main class="flex items-center gap-4 text-ui-muted">
            <span class="border-e border-ui-divider pe-4 text-lg font-bold text-ui-primary">{{ error.status }}</span>
            <h1 class="text-sm">{{ error.message }}</h1>
        </main>
    </div>
</template>

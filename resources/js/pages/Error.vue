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

    <div class="flex min-h-screen items-center justify-center bg-paper px-6 font-sans text-ink">
        <main class="flex items-center gap-4 text-muted">
            <span class="border-e border-line pe-4 text-lg font-medium text-gold">{{ error.status }}</span>
            <p class="text-sm">{{ error.message }}</p>
        </main>
    </div>
</template>

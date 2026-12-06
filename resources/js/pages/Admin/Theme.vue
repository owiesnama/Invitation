<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';

import AdminLayout from '@/layouts/AdminLayout.vue';
import type { ThemeManifest } from '@/types';

defineProps<{
    themes: ThemeManifest[];
    active_theme: string;
}>();

function useTheme(theme: ThemeManifest) {
    router.patch('/admin/theme', { theme: theme.slug }, { preserveScroll: true });
}

const button =
    'inline-flex cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <AdminLayout title="مظهر الدعوة">
        <header class="border-b border-line bg-card">
            <div class="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-x-5 gap-y-3 px-4 py-4">
                <div>
                    <h1 class="font-display-ar text-3xl leading-snug text-gold">مظهر الدعوة</h1>
                    <p class="text-sm text-muted">اختر المظهر الذي يراه ضيوفك. يتغيّر فوراً للجميع.</p>
                </div>
                <Link :class="[button, 'text-gold']" href="/admin">رسائل الضيوف</Link>
            </div>
        </header>

        <main class="mx-auto grid max-w-3xl gap-3 px-4 pt-5 pb-16">
            <article
                v-for="theme in themes"
                :key="theme.slug"
                class="grid gap-3 rounded-lg border bg-card px-4.5 py-4"
                :class="theme.slug === active_theme ? 'border-gold ring-2 ring-gold-light' : 'border-line'"
                :data-theme="theme.slug"
            >
                <div class="flex flex-wrap items-start justify-between gap-3">
                    <div class="grid gap-1">
                        <h2 class="flex flex-wrap items-center gap-2 text-lg font-bold">
                            {{ theme.name.ar }}
                            <span class="text-sm font-normal text-muted" dir="ltr">{{ theme.name.en }}</span>
                            <span v-if="theme.slug === active_theme" class="rounded-full bg-sage-wash px-2.5 py-px text-xs font-normal text-sage">
                                المظهر الحالي
                            </span>
                        </h2>
                        <p class="text-sm text-muted">{{ theme.description.ar }}</p>
                    </div>
                    <div class="flex overflow-hidden rounded-md border border-line" aria-hidden="true">
                        <span v-for="colour in theme.swatches" :key="colour" class="h-9 w-7" :style="{ backgroundColor: colour }"></span>
                    </div>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <button v-if="theme.slug !== active_theme" type="button" :class="[button, 'bg-gold text-card']" @click="useTheme(theme)">
                        استخدم هذا المظهر
                    </button>
                    <a :class="[button, 'text-gold']" :href="`/?theme=${theme.slug}`" target="_blank" rel="noopener">معاينة</a>
                    <span class="text-xs text-muted">تصميم: {{ theme.author }}</span>
                </div>
            </article>
        </main>
    </AdminLayout>
</template>

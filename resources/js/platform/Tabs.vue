<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { nextTick, onMounted, ref } from 'vue';

/* A row of links to the sections of one thing, each its own page: the one shown is marked with `aria-current` and a
   3 px edge besides its wash, so it reads without colour. On a narrow screen the row scrolls sideways, starting
   with the one shown in view. */
defineProps<{
    label: string;
    tabs: { key: string; label: string; href: string }[];
    current: string;
}>();

const list = ref<HTMLElement | null>(null);

onMounted(async () => {
    await nextTick();
    list.value?.querySelector<HTMLElement>('[aria-current="page"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
});
</script>

<template>
    <nav :aria-label="label" class="min-w-0 border-b border-ui-divider" data-testid="tabs">
        <ul ref="list" class="-mb-px flex gap-1 overflow-x-auto px-1 pt-1 [scrollbar-width:thin]">
            <li v-for="tab in tabs" :key="tab.key" class="flex-none">
                <Link
                    :href="tab.href"
                    :aria-current="tab.key === current ? 'page' : undefined"
                    :class="[
                        'mb-1 inline-flex min-h-11 items-center rounded-t-lg border-b-[3px] px-4 text-base whitespace-nowrap',
                        'transition-colors duration-150 motion-reduce:transition-none',
                        'focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ui-primary',
                        tab.key === current
                            ? 'border-ui-primary bg-ui-primary-wash font-bold text-ui-primary'
                            : 'border-transparent text-ui-text hover:bg-ui-primary-wash',
                    ]"
                    :data-tab="tab.key"
                >
                    {{ tab.label }}
                </Link>
            </li>
        </ul>
    </nav>
</template>

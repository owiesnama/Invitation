<script setup lang="ts">
/* A message about what just happened or what to know: read out when it appears, at once for an error. */
withDefaults(defineProps<{ tone?: 'info' | 'success' | 'warning' | 'error' }>(), { tone: 'info' });

const tones = {
    info: 'border-ui-primary bg-ui-primary-wash',
    success: 'border-ui-success bg-ui-success-wash',
    warning: 'border-ui-warning bg-ui-warning-wash',
    error: 'border-ui-danger bg-ui-danger-wash',
};
</script>

<template>
    <div :class="['rounded-lg border-s-4 px-4 py-3 text-start text-sm text-ui-text', tones[tone]]" :role="tone === 'error' ? 'alert' : 'status'">
        <slot />
    </div>
</template>

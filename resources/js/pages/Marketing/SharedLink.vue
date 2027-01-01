<script setup lang="ts">
import type { Lang, SharedLink } from '@/types';

/* An invitation's link as it looks once sent in a chat: its picture, title and summary, which are Arabic on every
   invitation, above the address, with made-up names. */
defineProps<{ lang: Lang; shared: SharedLink; address: string }>();

const words = {
    ar: 'مثال لرابط دعوة كما يظهر في محادثة واتساب، بأسماء افتراضية.',
    en: 'An example of an invitation’s link in a WhatsApp chat, with made-up names.',
};
</script>

<template>
    <figure class="grid w-full max-w-sm gap-3 justify-self-center">
        <div class="rounded-2xl bg-ui-primary-wash p-4" data-testid="shared-link">
            <div class="grid gap-2 rounded-xl rounded-se-none bg-ui-raised p-1.5 shadow-sm">
                <div class="overflow-hidden rounded-lg bg-ui-surface" lang="ar" dir="rtl">
                    <img :src="shared.picture" width="600" height="315" loading="lazy" decoding="async" alt="" class="aspect-[1200/630] w-full object-cover" />
                    <div class="grid gap-0.5 p-3">
                        <p class="font-bold">{{ shared.title }}</p>
                        <p class="text-sm text-ui-muted">{{ shared.summary }}</p>
                    </div>
                </div>
                <p dir="ltr" class="px-2 pb-1 text-sm wrap-anywhere text-ui-primary">{{ address }}</p>
            </div>
        </div>
        <figcaption class="text-center text-sm text-ui-muted">{{ words[lang] }}</figcaption>
    </figure>
</template>

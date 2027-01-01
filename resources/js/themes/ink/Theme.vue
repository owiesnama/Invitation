<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Ink & parchment: a manuscript page between ruled margins, very large calligraphic names, red-ink rubrics, brush-stroke dividers and the agenda written as marginalia. */
const props = defineProps<ThemeProps>();

const {
    lang,
    setLang,
    t,
    locale,
    formatDate,
    families,
    names,
    copy,
    agenda,
    notes,
    rsvpsOpen,
    calendarUrl,
    remaining,
    dayOver,
    celebration,
    countdown,
    hasMusic,
    playing,
    toggleMusic,
    quietMusic,
    verse,
} = useInvitation(props);

const stroke = 'M3 15C40 7 96 3 160 6c52 2 104 2 157-2-30 9-82 15-150 14C110 17 55 15 3 15Z';

const word =
    'cursor-pointer px-1.5 py-1 text-base focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const rubric = 'display text-center text-4xl text-gold rtl:leading-[1.7]';
const brush = 'mx-auto w-full max-w-xs text-ink';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IM+Fell+English:ital@0;1&display=swap" />
    </Head>

    <div class="theme-ink min-h-screen bg-paper text-ink">
        <div class="ink-folio mx-auto grid max-w-2xl gap-10 px-8 pt-6 pb-16 sm:px-14">
            <nav class="flex items-center justify-between gap-3 border-b border-line pb-3" aria-label="Language and music">
                <div class="inline-flex items-baseline gap-1" role="group" aria-label="Language">
                    <button type="button" :class="[word, lang === 'ar' ? 'text-gold underline underline-offset-4' : 'text-muted']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">عربي</button>
                    <span class="text-gold" aria-hidden="true">·</span>
                    <button type="button" :class="[word, lang === 'en' ? 'text-gold underline underline-offset-4' : 'text-muted']" :aria-pressed="lang === 'en'" @click="setLang('en')">EN</button>
                </div>
                <button v-if="hasMusic" type="button" :class="[word, 'ltr:italic', playing ? 'text-gold' : '']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid justify-items-center gap-4 text-center">
                <p class="verse text-3xl leading-loose text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[32ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted ltr:italic">{{ verse.translation }}</p>
                    <p class="text-xs text-gold">{{ verse.reference }}</p>
                </template>

                <svg viewBox="0 0 320 22" :class="brush" aria-hidden="true">
                    <path :d="stroke" fill="currentColor" />
                    <circle cx="160" cy="18" r="2.6" fill="var(--color-gold)" />
                </svg>

                <p v-if="families.first || families.second" class="text-base text-muted">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[36ch] text-lg leading-relaxed">{{ copy.invite }}</p>
                <p v-if="copy.title" class="text-gold ltr:italic">{{ copy.title }}</p>

                <h1 class="ink-names display grid w-full justify-items-center leading-[1.25] rtl:leading-[1.6]">
                    <span class="max-w-full break-words"><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="text-4xl text-gold">{{ t.and }}</span>
                        <span class="max-w-full break-words"><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>

                <p v-if="copy.blessing" class="max-w-[38ch] text-lg text-muted ltr:italic">{{ copy.blessing }}</p>
                <p class="flex flex-wrap items-baseline justify-center gap-x-2 text-lg">
                    <span>{{ formatDate({ weekday: 'long' }) }}</span>
                    <span class="display text-5xl text-gold tabular-nums">{{ formatDate({ day: 'numeric' }) }}</span>
                    <span>{{ formatDate({ month: 'long', year: 'numeric' }) }}</span>
                </p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'ink-countdown'" class="grid gap-3 border-y-4 border-double border-ink/60 py-5">
                <h2 v-if="!dayOver" id="ink-countdown" class="text-center text-sm text-muted ltr:italic">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="flex flex-wrap items-baseline justify-center gap-x-5 gap-y-2">
                    <div v-for="(value, unit) in countdown" :key="unit" class="flex items-baseline gap-1.5">
                        <dd class="display text-4xl text-gold tabular-nums">{{ value }}</dd>
                        <dt class="text-sm">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl text-gold">{{ celebration }}</p>
            </section>

            <section class="grid gap-6" aria-labelledby="ink-details">
                <h2 id="ink-details" :class="rubric">{{ t.detailsTitle }}</h2>
                <div v-for="item in agenda" :key="item.key" class="grid grid-cols-[minmax(5.5rem,auto)_1fr] gap-x-4 text-start">
                    <p class="border-e border-gold/50 pe-4 pt-1 text-gold tabular-nums ltr:italic">{{ item.when }}</p>
                    <div class="grid gap-1">
                        <h3 v-if="item.title" class="display text-2xl rtl:leading-[1.6]">{{ item.title }}</h3>
                        <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                        <p v-if="item.address" class="text-muted">{{ item.address }}</p>
                        <a v-if="item.map" class="justify-self-start text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                    </div>
                </div>
                <p v-for="note in notes" :key="note.label" class="text-start">
                    <span class="text-gold">{{ note.label }}:</span> {{ note.text }}
                </p>
                <div class="flex justify-center">
                    <a
                        class="rounded-xs border-2 border-gold bg-gold px-5 py-2 text-sm text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                        :href="calendarUrl"
                        target="_blank"
                        rel="noopener"
                    >
                        {{ t.addCal }}
                    </a>
                </div>
            </section>

            <svg viewBox="0 0 320 22" :class="[brush, '-scale-x-100']" aria-hidden="true">
                <path :d="stroke" fill="currentColor" />
            </svg>

            <section v-if="rsvpsOpen" id="rsvp" class="grid gap-6 border-4 border-double border-ink/50 bg-card p-5 sm:p-8" aria-labelledby="ink-rsvp">
                <div>
                    <h2 id="ink-rsvp" :class="rubric">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" class="grid gap-6 border-4 border-double border-ink/50 bg-card p-5 sm:p-8" aria-labelledby="ink-wishes">
                <div>
                    <h2 id="ink-wishes" :class="rubric">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-muted">
                <svg viewBox="0 0 40 12" class="w-10 text-gold" aria-hidden="true">
                    <circle cx="8" cy="6" r="2.4" fill="currentColor" />
                    <circle cx="20" cy="6" r="3.2" fill="currentColor" />
                    <circle cx="32" cy="6" r="2.4" fill="currentColor" />
                </svg>
                <p class="display text-4xl text-ink rtl:leading-[1.7]"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second"><span class="text-gold">{{ t.and }}</span> <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing" class="ltr:italic">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

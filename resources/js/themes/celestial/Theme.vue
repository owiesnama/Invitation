<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';
import { computed } from 'vue';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Celestial: silver on midnight indigo, a row of moon phases above the names, a constellation joining them, and the countdown as orbits. */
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

/* Each phase is the lit part of the moon: a half disc closed by an ellipse whose width follows the phase. */
const phases = Array.from({ length: 9 }, (_, index) => {
    const lit = index / 8;
    const sweep = Math.cos(lit * 2 * Math.PI) * 12;
    const x = 20 + index * 40;
    const side = lit <= 0.5 ? 1 : 0;

    return {
        x,
        d: `M${x} 8 A12 12 0 0 ${side} ${x} 32 A${Math.abs(sweep)} 12 0 0 ${sweep * (side ? 1 : -1) > 0 ? 0 : 1} ${x} 8Z`,
    };
});

const constellation = [
    [18, 60], [62, 28], [112, 46], [160, 14], [208, 40], [262, 22], [302, 58],
] as const;

const footerStars = [
    [8, 16], [40, 6], [60, 18], [84, 8], [112, 14],
] as const;

const orbit = computed(() => {
    const seconds = Math.max(0, remaining.value);

    return {
        days: (Math.floor(seconds / 86400) % 100) / 100,
        hours: (Math.floor(seconds / 3600) % 24) / 24,
        minutes: (Math.floor(seconds / 60) % 60) / 60,
        seconds: (seconds % 60) / 60,
    };
});

const planet = (fraction: number) => ({
    cx: 50 + 44 * Math.sin(fraction * 2 * Math.PI),
    cy: 50 - 44 * Math.cos(fraction * 2 * Math.PI),
});

const ghost =
    'cursor-pointer rounded-md border border-line px-4 py-1.5 text-sm tracking-wide focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const panel = 'celestial-panel border border-line bg-card/85 p-6 sm:p-8';
const heading = 'display text-center text-2xl tracking-[0.12em] text-gold rtl:tracking-normal';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cinzel:wght@400;500&family=El+Messiri:wght@400;500&display=swap" />
    </Head>

    <div class="theme-celestial min-h-screen bg-paper text-ink">
        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-20">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex gap-1" role="group" aria-label="Language">
                    <button type="button" :class="[ghost, lang === 'ar' ? 'border-gold text-gold' : 'text-muted']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">عربي</button>
                    <button type="button" :class="[ghost, lang === 'en' ? 'border-gold text-gold' : 'text-muted']" :aria-pressed="lang === 'en'" @click="setLang('en')">EN</button>
                </div>
                <button v-if="hasMusic" type="button" :class="[ghost, playing ? 'bg-gold text-card' : 'text-gold']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid justify-items-center gap-5 text-center">
                <svg viewBox="0 0 360 40" class="w-full max-w-md text-gold" aria-hidden="true">
                    <g v-for="phase in phases" :key="phase.x">
                        <circle :cx="phase.x" cy="20" r="12" fill="none" stroke="currentColor" stroke-opacity="0.35" stroke-width="0.8" />
                        <path :d="phase.d" fill="currentColor" />
                    </g>
                </svg>

                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted">{{ verse.translation }}</p>
                    <p class="text-xs text-muted">{{ verse.reference }}</p>
                </template>

                <p v-if="families.first || families.second" class="mt-2 text-sm text-muted">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-(--celestial-lilac)">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[38ch]">{{ copy.invite }}</p>
                <p v-if="copy.title" class="text-xs tracking-[0.35em] text-(--celestial-lilac) uppercase rtl:text-sm rtl:tracking-normal">{{ copy.title }}</p>

                <h1 class="display grid w-full gap-1 text-gold">
                    <span class="text-5xl leading-tight break-words sm:text-6xl rtl:leading-[1.5]" :class="names.second ? 'text-start' : 'text-center'"><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <svg viewBox="0 0 320 72" class="w-full text-gold" aria-hidden="true">
                            <polyline :points="constellation.map(([x, y]) => `${x},${y}`).join(' ')" fill="none" stroke="currentColor" stroke-opacity="0.45" stroke-width="0.8" />
                            <circle v-for="([x, y], index) in constellation" :key="index" class="celestial-star" :cx="x" :cy="y" :r="index === 3 ? 3.2 : 1.8" fill="currentColor" />
                            <text x="160" y="56" text-anchor="middle" class="display" font-size="20" fill="var(--celestial-lilac)">{{ t.and }}</text>
                        </svg>
                        <span class="sr-only">{{ t.and }}</span>
                        <span class="text-end text-5xl leading-tight break-words sm:text-6xl rtl:leading-[1.5]"><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>

                <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>

                <div class="relative mt-2 grid size-44 place-content-center rounded-full border border-line text-center">
                    <span class="absolute inset-3 rounded-full border border-dashed border-gold/40" aria-hidden="true"></span>
                    <p class="text-xs tracking-[0.2em] text-muted uppercase rtl:tracking-normal">{{ formatDate({ weekday: 'long' }) }}</p>
                    <p class="display text-5xl leading-none text-gold tabular-nums">{{ formatDate({ day: 'numeric' }) }}</p>
                    <p class="text-sm">{{ formatDate({ month: 'long', year: 'numeric' }) }}</p>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'celestial-countdown'" class="grid gap-5">
                <h2 v-if="!dayOver" id="celestial-countdown" :class="heading">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-2 gap-4 sm:grid-cols-4">
                    <div v-for="(value, unit) in countdown" :key="unit" class="relative grid aspect-square place-content-center text-center">
                        <svg viewBox="0 0 100 100" class="absolute inset-0 size-full overflow-visible text-gold" aria-hidden="true">
                            <circle cx="50" cy="50" r="44" fill="none" stroke="currentColor" stroke-opacity="0.3" stroke-width="0.8" />
                            <circle class="celestial-orbit" cx="50" cy="50" r="36" fill="none" stroke="currentColor" stroke-opacity="0.18" stroke-width="0.6" stroke-dasharray="1 4" />
                            <circle v-bind="planet(orbit[unit])" r="4" fill="currentColor" />
                        </svg>
                        <dd class="display relative text-4xl tabular-nums">{{ value }}</dd>
                        <dt class="relative text-xs tracking-widest text-muted uppercase rtl:tracking-normal">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl text-gold">{{ celebration }}</p>
            </section>

            <section :class="panel" aria-labelledby="celestial-details">
                <h2 id="celestial-details" :class="heading">{{ t.detailsTitle }}</h2>
                <ol class="mt-6 grid gap-6 border-s border-line ps-6">
                    <li v-for="item in agenda" :key="item.key" class="relative grid gap-1 text-start">
                        <svg viewBox="-6 -6 12 12" class="absolute top-1.5 -start-[1.9rem] size-3 text-gold" aria-hidden="true">
                            <path d="M0-6 1.4-1.4 6 0 1.4 1.4 0 6-1.4 1.4-6 0-1.4-1.4Z" fill="currentColor" />
                        </svg>
                        <h3 v-if="item.title" class="text-sm text-(--celestial-lilac)">{{ item.title }}</h3>
                        <p class="display text-xl tabular-nums">{{ item.when }}</p>
                        <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                        <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                        <a v-if="item.map" class="justify-self-start text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                    </li>
                </ol>
                <p v-for="note in notes" :key="note.label" class="mt-4 text-sm text-muted">
                    <span class="text-gold">{{ note.label }}</span> · {{ note.text }}
                </p>
                <div class="mt-6 flex justify-center">
                    <a :class="[ghost, 'border-gold bg-gold px-5 py-2 text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="[panel, 'grid gap-6']" aria-labelledby="celestial-rsvp">
                <div>
                    <h2 id="celestial-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[panel, 'grid gap-6']" aria-labelledby="celestial-wishes">
                <div>
                    <h2 id="celestial-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <svg viewBox="0 0 120 24" class="w-28 text-gold" aria-hidden="true">
                    <polyline :points="footerStars.map(([x, y]) => `${x},${y}`).join(' ')" fill="none" stroke="currentColor" stroke-opacity="0.5" stroke-width="0.8" />
                    <circle v-for="([x, y], index) in footerStars" :key="index" :cx="x" :cy="y" r="1.8" fill="currentColor" />
                </svg>
                <p class="display text-2xl text-gold rtl:leading-[1.6]"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

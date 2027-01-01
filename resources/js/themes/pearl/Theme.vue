<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Pearl: an airy ivory column under one shining pearl, thin silver type, strings of pearls between sections and the countdown on four beads. */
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

const beads = Array.from({ length: 15 }, (_, index) => {
    const along = Math.sin((Math.PI * index) / 14);

    return { x: 20 + index * 20, y: 6 + 14 * along, r: 3 + 2.5 * along };
});

const thread = ['0,4', ...beads.map(({ x, y }) => `${x},${y}`), '320,4'].join(' ');

const link =
    'cursor-pointer px-2 py-1 text-sm tracking-[0.15em] uppercase underline-offset-8 rtl:tracking-normal focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const shell = 'pearl-sheen rounded-[2.5rem] px-6 py-10 sm:px-10';
const heading = 'display text-center text-3xl font-light tracking-[0.08em] text-gold rtl:tracking-normal';
</script>

<template>
    <Head>
        <link
            rel="stylesheet"
            href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:ital,wght@0,300;0,400;1,300&family=Tajawal:wght@300&display=swap"
        />
    </Head>

    <div class="theme-pearl min-h-screen bg-paper font-light text-ink">
        <svg width="0" height="0" class="absolute" aria-hidden="true">
            <defs>
                <radialGradient id="pearl-gloss" cx="0.35" cy="0.3" r="0.75">
                    <stop offset="0" stop-color="#ffffff" />
                    <stop offset="0.35" stop-color="#f6eef0" />
                    <stop offset="0.65" stop-color="#e4e6f1" />
                    <stop offset="1" stop-color="#cfc8c2" />
                </radialGradient>
                <linearGradient id="pearl-shine-band" x1="0" x2="1" y1="0" y2="0">
                    <stop offset="0" stop-color="#ffffff" stop-opacity="0" />
                    <stop offset="0.5" stop-color="#ffffff" stop-opacity="0.75" />
                    <stop offset="1" stop-color="#ffffff" stop-opacity="0" />
                </linearGradient>
                <clipPath id="pearl-clip">
                    <circle cx="60" cy="60" r="44" />
                </clipPath>
            </defs>
        </svg>

        <div class="mx-auto grid max-w-xl gap-14 px-5 pt-6 pb-24">
            <nav class="flex items-center justify-between gap-3 text-gold" aria-label="Language and music">
                <div class="inline-flex items-center gap-1" role="group" aria-label="Language">
                    <button type="button" :class="[link, lang === 'ar' ? 'underline' : 'text-muted']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">عربي</button>
                    <span class="text-gold-light" aria-hidden="true">/</span>
                    <button type="button" :class="[link, lang === 'en' ? 'underline' : 'text-muted']" :aria-pressed="lang === 'en'" @click="setLang('en')">EN</button>
                </div>
                <button v-if="hasMusic" type="button" :class="[link, 'inline-flex items-center gap-2']" :aria-pressed="playing" @click="toggleMusic">
                    <span class="pearl-dot size-3 rounded-full" :class="playing ? 'pearl-dot-on' : ''" aria-hidden="true"></span>
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid justify-items-center gap-6 text-center">
                <svg viewBox="0 0 120 120" class="size-28" aria-hidden="true">
                    <circle cx="60" cy="64" r="44" fill="#cfc8c2" opacity="0.25" />
                    <circle cx="60" cy="60" r="44" fill="url(#pearl-gloss)" />
                    <g clip-path="url(#pearl-clip)">
                        <rect class="pearl-shine" x="-20" y="0" width="40" height="120" fill="url(#pearl-shine-band)" transform="skewX(-20)" />
                    </g>
                    <ellipse cx="46" cy="42" rx="9" ry="6" fill="#ffffff" opacity="0.8" />
                </svg>

                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted">{{ verse.translation }}</p>
                    <p class="text-xs tracking-[0.2em] text-muted uppercase rtl:tracking-normal">{{ verse.reference }}</p>
                </template>

                <p v-if="families.first || families.second" class="mt-4 text-sm tracking-[0.12em] text-muted rtl:tracking-normal">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[36ch] leading-relaxed">{{ copy.invite }}</p>
                <p v-if="copy.title" class="text-xs tracking-[0.4em] text-rose uppercase rtl:text-sm rtl:tracking-normal">{{ copy.title }}</p>

                <h1 class="display grid justify-items-center gap-2 py-4 text-6xl leading-tight font-light text-gold sm:text-7xl rtl:leading-[1.5] rtl:font-light">
                    <span class="max-w-full break-words"><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="text-2xl text-rose ltr:italic">{{ t.and }}</span>
                        <span class="max-w-full break-words"><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>

                <svg viewBox="0 0 320 32" class="w-full max-w-xs" aria-hidden="true">
                    <polyline :points="thread" fill="none" stroke="#c9c6d4" stroke-width="0.6" />
                    <circle v-for="(bead, index) in beads" :key="index" class="pearl-bead-glint" :cx="bead.x" :cy="bead.y" :r="bead.r" fill="url(#pearl-gloss)" />
                </svg>

                <div class="grid gap-1">
                    <p class="text-xs tracking-[0.35em] text-muted uppercase rtl:text-sm rtl:tracking-normal">{{ formatDate({ weekday: 'long' }) }}</p>
                    <p class="display text-3xl font-light tracking-[0.1em] tabular-nums rtl:tracking-normal">
                        {{ formatDate({ day: 'numeric', month: 'long', year: 'numeric' }) }}
                    </p>
                </div>
                <p v-if="copy.blessing" class="max-w-[38ch] leading-relaxed text-muted">{{ copy.blessing }}</p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'pearl-countdown'" class="grid gap-6">
                <h2 v-if="!dayOver" id="pearl-countdown" class="text-center text-xs tracking-[0.35em] text-gold uppercase rtl:text-sm rtl:tracking-normal">
                    {{ t.countdownTitle }}
                </h2>
                <div v-if="remaining > 0" class="relative">
                    <span class="absolute inset-x-0 top-1/2 h-px bg-gold-light" aria-hidden="true"></span>
                    <dl class="relative grid grid-cols-4 gap-3 sm:gap-5">
                        <div v-for="(value, unit) in countdown" :key="unit" class="pearl-bead grid aspect-square place-content-center rounded-full text-center">
                            <dd class="display text-2xl tabular-nums sm:text-3xl">{{ value }}</dd>
                            <dt class="text-[0.7rem] text-muted">{{ t[unit] }}</dt>
                        </div>
                    </dl>
                </div>
                <p v-else class="display text-center text-2xl text-gold">{{ celebration }}</p>
            </section>

            <section :class="shell" aria-labelledby="pearl-details">
                <h2 id="pearl-details" :class="heading">{{ t.detailsTitle }}</h2>
                <div v-for="item in agenda" :key="item.key" class="mt-8 grid justify-items-center gap-1.5 text-center">
                    <span class="pearl-bead mb-2 size-3 rounded-full" aria-hidden="true"></span>
                    <h3 v-if="item.title" class="text-xs tracking-[0.3em] text-rose uppercase rtl:text-sm rtl:tracking-normal">{{ item.title }}</h3>
                    <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                    <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                    <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                    <a v-if="item.map" class="mt-1 text-sm text-gold underline underline-offset-8" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                </div>
                <p v-for="note in notes" :key="note.label" class="mt-6 text-center text-sm text-muted">{{ note.label }} — {{ note.text }}</p>
                <div class="mt-8 flex justify-center">
                    <a
                        class="rounded-full border border-gold bg-gold px-6 py-2.5 text-sm tracking-[0.1em] text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold rtl:tracking-normal"
                        :href="calendarUrl"
                        target="_blank"
                        rel="noopener"
                    >
                        {{ t.addCal }}
                    </a>
                </div>
            </section>

            <svg viewBox="0 0 320 32" class="mx-auto w-full max-w-xs" aria-hidden="true">
                <polyline :points="thread" fill="none" stroke="#c9c6d4" stroke-width="0.6" />
                <circle v-for="(bead, index) in beads" :key="index" class="pearl-bead-glint" :cx="bead.x" :cy="bead.y" :r="bead.r" fill="url(#pearl-gloss)" />
            </svg>

            <section v-if="rsvpsOpen" id="rsvp" :class="[shell, 'grid gap-8']" aria-labelledby="pearl-rsvp">
                <div>
                    <h2 id="pearl-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-3 max-w-[44ch] text-center leading-relaxed text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[shell, 'grid gap-8']" aria-labelledby="pearl-wishes">
                <div>
                    <h2 id="pearl-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-3 max-w-[44ch] text-center leading-relaxed text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <span class="pearl-bead size-4 rounded-full" aria-hidden="true"></span>
                <p class="display text-3xl font-light text-gold rtl:leading-[1.6]"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

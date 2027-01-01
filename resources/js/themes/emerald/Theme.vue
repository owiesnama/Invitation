<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Emerald night: a centred column under a crescent and stars, gold type on deep green. */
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

const stars = [
    [40, 30, 1.6], [92, 64, 1], [150, 22, 1.3], [215, 70, 0.9], [262, 34, 1.5], [318, 82, 1], [352, 26, 1.2],
    [70, 104, 0.9], [300, 120, 1.3], [20, 76, 1.1],
];

const pill =
    'cursor-pointer rounded-full border border-gold px-5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const card = 'rounded-2xl border border-line bg-card/80 p-6 backdrop-blur-sm sm:p-8';
const heading = 'display text-center text-3xl text-gold';
</script>

<template>
    <Head>
        <!-- For the Naskh font pair; the default pair is loaded for every page. -->
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:wght@500;600&display=swap" />
    </Head>

    <div class="theme-emerald min-h-screen bg-paper text-ink">
        <div class="mx-auto grid max-w-xl gap-8 px-4 pt-5 pb-20">
            <nav class="flex items-center justify-between" aria-label="Language and music">
                <div class="inline-flex overflow-hidden rounded-full border border-line" role="group" aria-label="Language">
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-gold text-paper' : 'text-gold'" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-gold text-paper' : 'text-gold'" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[pill, playing ? 'bg-gold text-paper' : 'text-gold']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid justify-items-center gap-5 text-center">
                <svg viewBox="0 0 372 140" class="w-full max-w-sm text-gold" aria-hidden="true">
                    <circle v-for="([x, y, r], index) in stars" :key="index" class="star" :cx="x" :cy="y" :r="r" fill="currentColor" />
                    <path d="M214 38a44 44 0 1 0 0 78 36 36 0 1 1 0-78Z" fill="currentColor" />
                    <path d="m232 62 3.200 8.800 9.300.3-7.300 5.800 2.600 9-7.800-5.200-7.800 5.200 2.600-9-7.300-5.800 9.300-.3Z" fill="currentColor" />
                </svg>
                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted">{{ verse.translation }}</p>
                    <p class="text-xs text-muted">{{ verse.reference }}</p>
                </template>

                <p v-if="families.first || families.second" class="mt-2 text-sm text-muted">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[38ch]">{{ copy.invite }}</p>
                <p v-if="copy.title" class="text-sm tracking-[0.2em] text-rose uppercase rtl:tracking-normal">{{ copy.title }}</p>
                <h1 class="display glow flex flex-wrap items-baseline justify-center gap-x-4 text-6xl leading-tight text-gold sm:text-7xl rtl:leading-[1.6]">
                    <span><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="text-3xl text-rose">{{ t.and }}</span>
                        <span><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>
                <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>
                <p class="flex flex-wrap items-center justify-center gap-3 border-y border-line px-6 py-3 text-lg tabular-nums">
                    <span>{{ formatDate({ weekday: 'long' }) }}</span>
                    <span class="display text-4xl text-gold">{{ formatDate({ day: 'numeric' }) }}</span>
                    <span>{{ formatDate({ month: 'long', year: 'numeric' }) }}</span>
                </p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'emerald-countdown'" class="grid gap-4">
                <h2 v-if="!dayOver" id="emerald-countdown" class="text-center text-sm tracking-[0.25em] text-gold uppercase rtl:text-base rtl:tracking-normal">
                    {{ t.countdownTitle }}
                </h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-2.5">
                    <div v-for="(value, unit) in countdown" :key="unit" class="grid aspect-square place-content-center rounded-full border border-line bg-card/70 text-center">
                        <dd class="display text-3xl tabular-nums sm:text-4xl">{{ value }}</dd>
                        <dt class="text-xs text-gold">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl text-gold">{{ celebration }}</p>
            </section>

            <section :class="card" aria-labelledby="emerald-details">
                <h2 id="emerald-details" :class="heading">{{ t.detailsTitle }}</h2>
                <div v-for="item in agenda" :key="item.key" class="mt-5 grid justify-items-center gap-1 text-center">
                    <h3 v-if="item.title" class="text-sm text-rose">{{ item.title }}</h3>
                    <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                    <p v-if="item.place" class="text-lg font-medium">{{ item.place }}</p>
                    <p v-if="item.address" class="text-muted">{{ item.address }}</p>
                    <a v-if="item.map" class="mt-1 text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                </div>
                <p v-for="note in notes" :key="note.label" class="mt-4 text-center text-sm text-muted">{{ note.label }}: {{ note.text }}</p>
                <div class="mt-6 flex justify-center">
                    <a :class="[pill, 'bg-gold text-paper']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="[card, 'grid gap-6']" aria-labelledby="emerald-rsvp">
                <div>
                    <h2 id="emerald-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[card, 'grid gap-6']" aria-labelledby="emerald-wishes">
                <div>
                    <h2 id="emerald-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-1 text-center text-sm text-muted">
                <p class="display text-3xl text-gold"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Desert dusk: a full-width sunset sky with a low sun over layered dunes, then a timeline on warm sand. */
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

const button =
    'cursor-pointer rounded-(--radius-button) border border-ink/40 px-5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const card = 'rounded-[2rem] bg-card p-6 shadow-[0_30px_50px_-40px_rgba(74,44,28,0.6)] sm:p-8';
const heading = 'display text-3xl text-gold rtl:leading-relaxed';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=El+Messiri:wght@500;600&family=Italiana&display=swap" />
    </Head>

    <div class="theme-desert min-h-screen bg-paper text-ink">
        <section class="desert-sky relative overflow-hidden" aria-labelledby="desert-names">
            <div class="relative z-10 mx-auto grid max-w-xl gap-6 px-4 pt-5 pb-44">
                <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                    <div class="inline-flex overflow-hidden rounded-(--radius-button) bg-card/60" role="group" aria-label="Language">
                        <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-ink text-card' : ''" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                            عربي
                        </button>
                        <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-ink text-card' : ''" :aria-pressed="lang === 'en'" @click="setLang('en')">
                            EN
                        </button>
                    </div>
                    <button v-if="hasMusic" type="button" :class="[button, playing ? 'bg-ink text-card' : 'bg-card/40']" :aria-pressed="playing" @click="toggleMusic">
                        {{ playing ? t.pauseMusic : t.playMusic }}
                    </button>
                </nav>

                <div class="grid justify-items-center gap-4 pt-4 text-center">
                    <p class="verse text-xl">بسم الله الرحمن الرحيم</p>
                    <template v-if="verse">
                        <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                        <p v-if="verse.translation" class="max-w-[44ch] text-sm">{{ verse.translation }}</p>
                        <p class="text-xs">{{ verse.reference }}</p>
                    </template>

                    <p v-if="families.first || families.second" class="mt-4 text-sm">
                        {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                    </p>
                    <p v-if="copy.invite" class="max-w-[38ch]">{{ copy.invite }}</p>
                    <p v-if="copy.title" class="text-sm tracking-[0.25em] text-gold uppercase rtl:tracking-normal">{{ copy.title }}</p>
                    <h1 id="desert-names" class="display grid justify-items-center text-6xl leading-tight sm:text-7xl rtl:text-5xl rtl:leading-[1.7] sm:rtl:text-6xl">
                        <span class="wrap-anywhere"><span class="couple-name">{{ names.first }}</span></span>
                        <template v-if="names.second">
                            <span class="text-3xl text-gold">{{ t.and }}</span>
                            <span class="wrap-anywhere"><span class="couple-name">{{ names.second }}</span></span>
                        </template>
                    </h1>
                    <p v-if="copy.blessing" class="max-w-[40ch]">{{ copy.blessing }}</p>
                    <p class="mt-2 grid gap-1 tabular-nums">
                        <span class="text-sm tracking-[0.25em] uppercase rtl:tracking-normal">{{ formatDate({ weekday: 'long' }) }}</span>
                        <span class="display text-3xl">{{ formatDate({ day: 'numeric', month: 'long', year: 'numeric' }) }}</span>
                    </p>
                </div>
            </div>

            <div class="desert-sun absolute bottom-9 left-1/2 size-28 -translate-x-1/2 rounded-full" aria-hidden="true"></div>
            <svg viewBox="0 0 400 120" preserveAspectRatio="none" class="absolute inset-x-0 bottom-0 h-28 w-full sm:h-32" aria-hidden="true">
                <path d="M0 60C60 30 120 40 180 58S300 30 400 50V120H0Z" fill="#c4878a" />
                <path d="M0 82C80 56 150 70 220 86S340 62 400 76V120H0Z" fill="#dca279" />
                <path d="M0 102C70 88 160 94 240 106S360 94 400 100V120H0Z" fill="#f3e2c4" />
            </svg>
        </section>

        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-4 pb-16">
            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'desert-countdown'" class="grid gap-5">
                <h2 v-if="!dayOver" id="desert-countdown" class="text-center text-sm tracking-[0.25em] text-gold uppercase rtl:text-base rtl:tracking-normal">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-2 border-b-2 border-gold">
                    <div v-for="(value, unit) in countdown" :key="unit" class="grid aspect-[1/0.9] content-end justify-items-center rounded-t-full border border-b-0 border-gold-light bg-card pb-2 text-center">
                        <dd class="display text-3xl leading-none tabular-nums sm:text-4xl">{{ value }}</dd>
                        <dt class="mt-1 text-xs text-muted">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl leading-relaxed text-gold">{{ celebration }}</p>
            </section>

            <section :class="card" aria-labelledby="desert-details">
                <h2 id="desert-details" :class="[heading, 'text-center']">{{ t.detailsTitle }}</h2>
                <ol class="ms-2 mt-7 grid gap-7 border-s-2 border-gold-light">
                    <li v-for="item in agenda" :key="item.key" class="relative grid gap-0.5 ps-6 text-start">
                        <span class="absolute -start-[9px] top-1.5 size-4 rounded-full bg-gold ring-4 ring-card" aria-hidden="true"></span>
                        <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                        <h3 v-if="item.title" class="font-medium text-rose">{{ item.title }}</h3>
                        <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                        <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                        <a v-if="item.map" class="mt-1 text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                    </li>
                </ol>
                <div v-if="notes.length" class="mt-7 grid gap-3 sm:grid-cols-2">
                    <div v-for="note in notes" :key="note.label" class="rounded-2xl bg-gold-wash px-4 py-3 text-start">
                        <p class="text-xs tracking-[0.2em] text-rose uppercase rtl:text-sm rtl:tracking-normal">{{ note.label }}</p>
                        <p class="mt-0.5">{{ note.text }}</p>
                    </div>
                </div>
                <div v-if="calendarUrl" class="mt-7 flex justify-center">
                    <a :class="[button, 'border-gold bg-gold text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" aria-labelledby="desert-rsvp">
                <svg viewBox="0 0 400 40" preserveAspectRatio="none" class="block h-10 w-full text-card" aria-hidden="true">
                    <path d="M0 40V26C70 6 150 4 210 18S340 30 400 10V40Z" fill="currentColor" />
                </svg>
                <div class="grid gap-6 rounded-b-[2rem] bg-card px-6 pb-8 sm:px-8">
                    <div class="text-center">
                        <h2 id="desert-rsvp" :class="heading">{{ t.rsvp }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-muted">{{ t.rsvpLede }}</p>
                    </div>
                    <RsvpForm :t="t" />
                </div>
            </section>

            <section id="wishes" aria-labelledby="desert-wishes">
                <svg viewBox="0 0 400 40" preserveAspectRatio="none" class="block h-10 w-full text-card" aria-hidden="true">
                    <path d="M0 40V26C70 6 150 4 210 18S340 30 400 10V40Z" fill="currentColor" />
                </svg>
                <div class="grid gap-6 rounded-b-[2rem] bg-card px-6 pb-8 sm:px-8">
                    <div class="text-center">
                        <h2 id="desert-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-muted">{{ t.wishesLede }}</p>
                    </div>
                    <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                    <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                </div>
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <svg viewBox="0 0 120 34" class="w-24 text-gold" aria-hidden="true">
                    <path d="M36 28a24 24 0 0 1 48 0Z" fill="currentColor" opacity="0.8" />
                    <path d="M0 30C30 22 50 26 64 30S100 24 120 28" fill="none" stroke="currentColor" stroke-width="1.5" />
                </svg>
                <p class="display text-3xl text-gold rtl:leading-relaxed"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

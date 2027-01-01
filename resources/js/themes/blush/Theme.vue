<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Blush floral: a centred column of rounded cards beneath a spray of flowers. */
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

const pill =
    'cursor-pointer rounded-full border border-gold px-5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const card = 'rounded-[28px] border border-line bg-card p-6 shadow-[0_24px_48px_-36px_rgba(156,74,90,0.55)] sm:p-8';
const heading = 'display text-center text-3xl text-gold';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Playfair+Display:ital,wght@1,400;1,500&display=swap" />
    </Head>

    <div class="theme-blush min-h-screen bg-paper text-ink">
        <svg class="hidden" aria-hidden="true">
            <symbol id="blush-flower" viewBox="-20 -20 40 40">
                <g fill="#e8a5ad">
                    <ellipse v-for="turn in [0, 72, 144, 216, 288]" :key="turn" cx="0" cy="-9" rx="6" ry="9" :transform="`rotate(${turn})`" />
                </g>
                <circle r="4" fill="#f3d9a4" />
            </symbol>
            <symbol id="blush-sprig" viewBox="0 0 120 60">
                <path d="M4 52C40 46 78 30 116 6" fill="none" stroke="#7d9b83" stroke-width="1.6" stroke-linecap="round" />
                <g fill="#9bb7a0">
                    <path d="M30 47c2-10 10-14 18-13-2 9-9 14-18 13Z" />
                    <path d="M56 38c0-10 7-16 15-17 0 9-6 16-15 17Z" />
                    <path d="M82 25c-1-9 4-16 12-18 1 9-4 16-12 18Z" />
                    <path d="M44 44c8 4 12 11 10 14-8-1-12-7-10-14Z" />
                    <path d="M70 32c9 3 13 9 12 13-8 0-13-6-12-13Z" />
                </g>
            </symbol>
        </svg>

        <div class="mx-auto grid max-w-xl gap-7 px-4 pt-5 pb-20">
            <nav class="flex items-center justify-between" aria-label="Language and music">
                <div class="inline-flex overflow-hidden rounded-full border border-line bg-card" role="group" aria-label="Language">
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-gold text-card' : 'text-gold'" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-gold text-card' : 'text-gold'" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[pill, playing ? 'bg-gold text-card' : 'bg-card text-gold']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header :class="[card, 'relative grid justify-items-center gap-4 overflow-hidden pt-24 text-center sm:pt-28']">
                <div class="pointer-events-none absolute inset-x-0 top-0 flex justify-center" aria-hidden="true">
                    <svg class="-me-6 mt-6 w-36 -scale-x-100"><use href="#blush-sprig" /></svg>
                    <svg class="mt-3 size-16"><use href="#blush-flower" /></svg>
                    <svg class="-mx-3 mt-7 size-11"><use href="#blush-flower" /></svg>
                    <svg class="mt-2 size-14"><use href="#blush-flower" /></svg>
                    <svg class="-ms-6 mt-6 w-36"><use href="#blush-sprig" /></svg>
                </div>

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
                <h1 class="display flex flex-wrap items-baseline justify-center gap-x-4 text-6xl leading-tight text-gold sm:text-7xl rtl:leading-[1.7]">
                    <span><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="text-3xl text-rose">{{ t.and }}</span>
                        <span><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>
                <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>
                <p class="rounded-full bg-gold-wash px-6 py-2.5 text-lg tabular-nums">
                    {{ formatDate({ weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }) }}
                </p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'blush-countdown'" class="grid gap-3">
                <h2 v-if="!dayOver" id="blush-countdown" class="display text-center text-xl text-gold">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-2.5">
                    <div v-for="(value, unit) in countdown" :key="unit" class="rounded-3xl border border-line bg-card py-4 text-center">
                        <dd class="display text-3xl tabular-nums sm:text-4xl">{{ value }}</dd>
                        <dt class="text-xs text-muted">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl text-gold">{{ celebration }}</p>
            </section>

            <section :class="card" aria-labelledby="blush-details">
                <h2 id="blush-details" :class="heading">{{ t.detailsTitle }}</h2>
                <div v-for="item in agenda" :key="item.key" class="mt-5 grid justify-items-center gap-1 text-center">
                    <h3 v-if="item.title" class="text-sm text-rose">{{ item.title }}</h3>
                    <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                    <p v-if="item.place" class="text-lg font-medium">{{ item.place }}</p>
                    <p v-if="item.address" class="text-muted">{{ item.address }}</p>
                    <a v-if="item.map" class="mt-1 text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                </div>
                <p v-for="note in notes" :key="note.label" class="mt-4 text-center text-sm text-muted">{{ note.label }}: {{ note.text }}</p>
                <div class="mt-6 flex justify-center">
                    <a :class="[pill, 'bg-gold text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="[card, 'grid gap-6']" aria-labelledby="blush-rsvp">
                <div>
                    <h2 id="blush-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[card, 'grid gap-6']" aria-labelledby="blush-wishes">
                <div>
                    <h2 id="blush-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-1 text-center text-sm text-muted">
                <svg class="size-9" aria-hidden="true"><use href="#blush-flower" /></svg>
                <p class="display text-3xl text-gold"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

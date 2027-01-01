<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Lavender field: watercolour washes of lilac behind soft bubble cards, with crossed lavender sprigs over the names. */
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

const buds = Array.from({ length: 10 }, (_, index) => 10 + index * 7);

const pill =
    'cursor-pointer rounded-full text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const glass = 'border border-white/70 bg-card/75 shadow-[0_30px_60px_-40px_rgba(122,94,168,0.6)] backdrop-blur-md';
const bubble = `${glass} rounded-[2.5rem] p-6 sm:p-9`;
const heading = 'display text-center text-3xl text-gold sm:text-4xl';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Italiana&display=swap" />
    </Head>

    <div class="theme-lavender relative min-h-screen overflow-hidden bg-paper text-ink">
        <svg class="hidden" aria-hidden="true">
            <symbol id="lavender-sprig" viewBox="0 0 40 170">
                <path d="M20 168C22 130 18 90 20 12" fill="none" stroke="#7f9a78" stroke-width="1.8" stroke-linecap="round" />
                <path d="M20 150c-10-6-15-18-14-30 8 7 13 17 14 30Z" fill="#9cb594" />
                <path d="M20 138c9-5 14-16 13-27-8 6-12 16-13 27Z" fill="#8aa883" />
                <g v-for="y in buds" :key="y">
                    <ellipse cx="15.5" :cy="y + 4" rx="3.6" ry="5.6" fill="#9d84cf" :transform="`rotate(-8 20 ${y})`" />
                    <ellipse cx="24.5" :cy="y + 7" rx="3.4" ry="5.2" fill="#b7a1e0" :transform="`rotate(8 20 ${y})`" />
                </g>
                <ellipse cx="20" cy="8" rx="3" ry="5" fill="#c6b4e8" />
            </symbol>
        </svg>

        <div class="pointer-events-none absolute inset-0" aria-hidden="true">
            <div class="lavender-blob absolute -top-24 -start-24 size-80 rounded-full bg-[#d9c8f2]"></div>
            <div class="lavender-blob lavender-blob-slow absolute top-[28rem] -end-28 size-96 rounded-full bg-[#cfe0c9]"></div>
            <div class="lavender-blob absolute top-[60rem] -start-32 size-96 rounded-full bg-[#e6d6f6]"></div>
            <div class="lavender-blob lavender-blob-slow absolute bottom-40 -end-20 size-80 rounded-full bg-[#d8cdf0]"></div>
        </div>

        <div class="relative mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-20">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex gap-1 rounded-full bg-card/70 p-1 backdrop-blur" role="group" aria-label="Language">
                    <button type="button" :class="[pill, 'px-4 py-1.5', lang === 'ar' ? 'bg-gold text-card' : 'text-gold']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" :class="[pill, 'px-4 py-1.5', lang === 'en' ? 'bg-gold text-card' : 'text-gold']" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[pill, 'px-5 py-2', playing ? 'bg-gold text-card' : 'bg-card/70 text-gold backdrop-blur']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <div class="grid justify-items-center gap-3 text-center">
                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted">{{ verse.translation }}</p>
                    <p class="text-xs text-muted">{{ verse.reference }}</p>
                </template>
            </div>

            <header :class="[glass, 'relative mt-16 grid justify-items-center gap-4 rounded-[3.5rem] px-6 pt-24 pb-10 text-center sm:px-10']">
                <div class="pointer-events-none absolute inset-x-0 -top-20 flex justify-center" aria-hidden="true">
                    <svg class="lavender-sway h-44 w-10 -rotate-[24deg]"><use href="#lavender-sprig" /></svg>
                    <svg class="lavender-sway lavender-sway-late -mx-3 h-48 w-11"><use href="#lavender-sprig" /></svg>
                    <svg class="lavender-sway h-44 w-10 rotate-[24deg]"><use href="#lavender-sprig" /></svg>
                </div>

                <p v-if="families.first || families.second" class="text-sm text-muted">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[38ch]">{{ copy.invite }}</p>
                <p v-if="copy.title" class="rounded-full bg-gold-wash px-4 py-1 text-sm tracking-[0.18em] text-gold uppercase rtl:tracking-normal">{{ copy.title }}</p>
                <h1 class="display grid justify-items-center text-6xl leading-[1.05] text-ink sm:text-7xl rtl:leading-[1.6]">
                    <span><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="my-1 text-3xl text-gold rtl:my-0">{{ t.and }}</span>
                        <span><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>
                <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>
                <div class="mt-2 grid justify-items-center gap-1 rounded-[2rem] bg-gold-wash px-8 py-4 tabular-nums">
                    <span class="text-sm text-muted">{{ formatDate({ weekday: 'long' }) }}</span>
                    <span class="display text-3xl text-gold">{{ formatDate({ day: 'numeric', month: 'long' }) }}</span>
                    <span class="text-sm text-muted">{{ formatDate({ year: 'numeric' }) }}</span>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'lavender-countdown'" class="grid gap-4">
                <h2 v-if="!dayOver" id="lavender-countdown" class="display text-center text-2xl text-gold">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 items-center rounded-full bg-card/75 px-2 py-4 shadow-[0_20px_40px_-30px_rgba(122,94,168,0.7)] backdrop-blur-md">
                    <div v-for="(value, unit, index) in countdown" :key="unit" class="relative grid text-center">
                        <span v-if="index > 0" class="absolute top-1/2 -start-1 size-1.5 -translate-y-1/2 rounded-full bg-gold-light" aria-hidden="true"></span>
                        <dd class="display text-3xl tabular-nums sm:text-4xl">{{ value }}</dd>
                        <dt class="text-xs text-muted">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display rounded-[2rem] bg-card/75 px-6 py-5 text-center text-2xl text-gold backdrop-blur-md">{{ celebration }}</p>
            </section>

            <section :class="bubble" aria-labelledby="lavender-details">
                <h2 id="lavender-details" :class="heading">{{ t.detailsTitle }}</h2>
                <svg class="mx-auto mt-2 h-10 w-8 rotate-90" aria-hidden="true"><use href="#lavender-sprig" /></svg>
                <div class="mt-4 grid gap-4">
                    <div v-for="item in agenda" :key="item.key" class="flex gap-3 rounded-[2rem] bg-paper/70 p-5">
                        <svg class="h-14 w-4 flex-none" aria-hidden="true"><use href="#lavender-sprig" /></svg>
                        <div class="grid min-w-0 gap-1 text-start">
                            <h3 v-if="item.title" class="text-sm text-gold">{{ item.title }}</h3>
                            <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                            <p v-if="item.place" class="text-lg font-medium">{{ item.place }}</p>
                            <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                            <a v-if="item.map" class="mt-1 text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                        </div>
                    </div>
                </div>
                <div v-if="notes.length" class="mt-5 flex flex-wrap justify-center gap-2">
                    <p v-for="note in notes" :key="note.label" class="rounded-full bg-gold-wash px-4 py-1.5 text-sm">
                        <span class="text-gold">{{ note.label }}:</span> {{ note.text }}
                    </p>
                </div>
                <div class="mt-6 flex justify-center">
                    <a :class="[pill, 'bg-gold px-5 py-2 text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="[bubble, 'grid gap-6']" aria-labelledby="lavender-rsvp">
                <div>
                    <h2 id="lavender-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[bubble, 'grid gap-6']" aria-labelledby="lavender-wishes">
                <div>
                    <h2 id="lavender-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <div class="flex" aria-hidden="true">
                    <svg class="h-16 w-6 -rotate-12"><use href="#lavender-sprig" /></svg>
                    <svg class="h-16 w-6 rotate-12"><use href="#lavender-sprig" /></svg>
                </div>
                <p class="display text-3xl text-gold rtl:leading-relaxed"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

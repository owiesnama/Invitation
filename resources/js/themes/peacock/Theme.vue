<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Peacock: jewel teal and indigo, a fan of feathers behind iridescent names, eye-shaped countdown and leaf-cut cards. */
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

const fan = [-64, -48, -32, -16, 0, 16, 32, 48, 64];

const pill =
    'cursor-pointer rounded-full border border-gold px-5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const card = 'peacock-card rounded-ss-[3rem] rounded-se-md rounded-ee-[3rem] rounded-es-md border border-line p-6 sm:p-9';
const heading = 'display peacock-iris text-center text-3xl sm:text-4xl rtl:leading-relaxed';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cinzel:wght@400;600&display=swap" />
    </Head>

    <div class="theme-peacock min-h-screen overflow-hidden bg-paper text-ink">
        <svg class="absolute size-0 overflow-hidden" aria-hidden="true">
            <defs>
                <linearGradient id="peacock-vane" x1="0" y1="1" x2="0" y2="0">
                    <stop offset="0" stop-color="#1fa89a" stop-opacity="0.1" />
                    <stop offset="0.55" stop-color="#3fbf86" stop-opacity="0.55" />
                    <stop offset="1" stop-color="#2f6fd6" stop-opacity="0.7" />
                </linearGradient>
                <radialGradient id="peacock-ring" cx="0.5" cy="0.55" r="0.5">
                    <stop offset="0.3" stop-color="#16226e" />
                    <stop offset="0.5" stop-color="#1fa89a" />
                    <stop offset="0.78" stop-color="#5fd39a" />
                    <stop offset="0.8" stop-color="#d9b45a" />
                    <stop offset="1" stop-color="#b8923e" />
                </radialGradient>
            </defs>
            <symbol id="peacock-eye" viewBox="-24 -30 48 60">
                <ellipse rx="23" ry="29" fill="url(#peacock-ring)" />
                <ellipse cy="3" rx="9" ry="12" fill="#0a1235" />
                <ellipse cx="-3" cy="-1" rx="2.5" ry="3.5" fill="#7fe0d0" opacity="0.7" />
            </symbol>
            <symbol id="peacock-feather" viewBox="-40 -210 80 214">
                <path d="M0 -40C-32 -90 -38 -160 0 -208 38 -160 32 -90 0 -40Z" fill="url(#peacock-vane)" />
                <path d="M0 2V-196" stroke="#d9b45a" stroke-width="1.6" stroke-linecap="round" opacity="0.8" />
                <use href="#peacock-eye" x="-22" y="-192" width="44" height="55" />
            </symbol>
        </svg>

        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-20">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex overflow-hidden rounded-full border border-gold" role="group" aria-label="Language">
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

            <header class="grid justify-items-center gap-4 text-center">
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

                <p v-if="copy.title" class="text-xs tracking-[0.3em] text-gold uppercase rtl:text-sm rtl:tracking-normal">{{ copy.title }}</p>
                <div class="relative grid w-full justify-items-center pt-36 sm:pt-44">
                    <svg viewBox="-210 -215 420 225" class="absolute inset-x-0 top-0 mx-auto w-full max-w-md" aria-hidden="true">
                        <g class="peacock-fan">
                            <use v-for="turn in fan" :key="turn" href="#peacock-feather" x="-40" y="-210" width="80" height="214" :transform="`rotate(${turn})`" />
                        </g>
                    </svg>
                    <div class="peacock-halo relative grid justify-items-center gap-2 px-4 py-4">
                        <h1 class="display flex flex-wrap items-baseline justify-center gap-x-3 text-5xl leading-tight sm:text-6xl rtl:leading-[1.7]">
                            <span class="peacock-iris"><span class="couple-name">{{ names.first }}</span></span>
                            <template v-if="names.second">
                                <span class="text-2xl text-gold">{{ t.and }}</span>
                                <span class="peacock-iris"><span class="couple-name">{{ names.second }}</span></span>
                            </template>
                        </h1>
                    </div>
                </div>

                <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>

                <div class="mt-4 grid justify-items-center gap-6 tabular-nums">
                    <div class="grid size-24 rotate-45 place-content-center border-2 border-gold bg-card shadow-[0_0_30px_rgba(31,168,154,0.35)]">
                        <span class="display -rotate-45 text-4xl text-gold">{{ formatDate({ day: 'numeric' }) }}</span>
                    </div>
                    <p class="text-sm">
                        {{ formatDate({ weekday: 'long' }) }} <span class="mx-1 text-gold" aria-hidden="true">✦</span> {{ formatDate({ month: 'long', year: 'numeric' }) }}
                    </p>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'peacock-countdown'" class="grid gap-5">
                <h2 v-if="!dayOver" id="peacock-countdown" class="text-center text-sm tracking-[0.25em] text-gold uppercase rtl:text-base rtl:tracking-normal">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-3 sm:gap-5">
                    <div v-for="(value, unit) in countdown" :key="unit" class="grid justify-items-center gap-2 text-center">
                        <dd class="peacock-eye display grid aspect-[3/4] w-full place-content-center rounded-[50%] text-2xl text-ink tabular-nums sm:text-3xl">{{ value }}</dd>
                        <dt class="text-xs text-muted">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display peacock-iris text-center text-2xl rtl:leading-relaxed">{{ celebration }}</p>
            </section>

            <section :class="card" aria-labelledby="peacock-details">
                <h2 id="peacock-details" :class="heading">{{ t.detailsTitle }}</h2>
                <svg class="mx-auto mt-2 h-14 w-6 rotate-90" aria-hidden="true"><use href="#peacock-feather" /></svg>
                <ul class="mt-2 grid gap-6">
                    <li v-for="item in agenda" :key="item.key" class="flex gap-4">
                        <svg class="mt-1 h-9 w-7 flex-none" aria-hidden="true"><use href="#peacock-eye" /></svg>
                        <div class="grid min-w-0 gap-1 text-start">
                            <h3 v-if="item.title" class="text-sm text-gold">{{ item.title }}</h3>
                            <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                            <p v-if="item.place" class="text-lg font-medium">{{ item.place }}</p>
                            <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                            <a v-if="item.map" class="mt-1 w-fit text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                        </div>
                    </li>
                </ul>
                <div v-if="notes.length" class="mt-6 grid gap-1 border-t border-line pt-4 text-start text-sm">
                    <p v-for="note in notes" :key="note.label"><span class="text-gold">{{ note.label }}:</span> {{ note.text }}</p>
                </div>
                <div class="mt-6 flex justify-center">
                    <a :class="[pill, 'bg-gold text-paper']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="[card, 'grid gap-6']" aria-labelledby="peacock-rsvp">
                <div>
                    <h2 id="peacock-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[card, 'grid gap-6']" aria-labelledby="peacock-wishes">
                <div>
                    <h2 id="peacock-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <svg class="h-12 w-10" aria-hidden="true"><use href="#peacock-eye" /></svg>
                <p class="display peacock-iris text-3xl rtl:leading-relaxed"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

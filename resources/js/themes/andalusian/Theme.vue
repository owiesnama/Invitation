<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Andalusian courtyard: zellige bands on whitewashed plaster, the names under a horseshoe arch, tile-edged cards. */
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

const star = 'M10 10h20v20H10ZM20 5.86 34.14 20 20 34.14 5.86 20Z';

const button =
    'cursor-pointer rounded-(--radius-button) border border-gold px-5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const tiled = 'andalusian-tile p-2';
const card = 'bg-card p-6 sm:p-8';
const heading = 'display text-center text-3xl text-gold rtl:leading-relaxed';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:wght@500;600&display=swap" />
    </Head>

    <div class="theme-andalusian min-h-screen bg-paper text-ink">
        <svg class="block h-12 w-full" aria-hidden="true">
            <defs>
                <pattern id="andalusian-zellige" width="40" height="40" patternUnits="userSpaceOnUse" patternTransform="scale(1.2)">
                    <rect width="40" height="40" fill="#f7f3ea" />
                    <path :d="star" fill="#1f4e9c" />
                    <path d="M20 13l7 7-7 7-7-7Z" fill="#e0a526" />
                    <path d="M0 6 6 0H0ZM34 0l6 6V0ZM0 34l6 6H0ZM40 34l-6 6h6Z" fill="#b5532f" />
                </pattern>
            </defs>
            <rect width="100%" height="100%" fill="url(#andalusian-zellige)" />
        </svg>
        <div class="h-1 bg-gold"></div>

        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-16">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex overflow-hidden rounded-(--radius-button) border border-gold" role="group" aria-label="Language">
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-gold text-card' : 'text-gold'" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-gold text-card' : 'text-gold'" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[button, playing ? 'bg-gold text-card' : 'text-gold']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid justify-items-center gap-5 text-center">
                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted">{{ verse.translation }}</p>
                    <p class="text-xs text-rose">{{ verse.reference }}</p>
                </template>

                <p v-if="families.first || families.second" class="mt-2 text-sm text-muted">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-rose">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[38ch]">{{ copy.invite }}</p>

                <div class="w-full max-w-sm border-2 border-gold bg-card p-1.5">
                    <svg viewBox="0 0 200 150" class="block w-full" aria-hidden="true">
                        <defs>
                            <pattern id="andalusian-spandrel" width="40" height="40" patternUnits="userSpaceOnUse" patternTransform="scale(0.5)">
                                <rect width="40" height="40" fill="#f7f3ea" />
                                <path :d="star" fill="#1f4e9c" />
                                <path d="M20 13l7 7-7 7-7-7Z" fill="#e0a526" />
                                <path d="M0 6 6 0H0ZM34 0l6 6V0ZM0 34l6 6H0ZM40 34l-6 6h6Z" fill="#b5532f" />
                            </pattern>
                        </defs>
                        <path d="M0 0h200v150H0ZM40 150V145A80 80 0 1 1 160 145V150Z" fill="url(#andalusian-spandrel)" fill-rule="evenodd" />
                        <path d="M40 150V145A80 80 0 1 1 160 145V150" fill="none" stroke="#fffdf8" stroke-width="14" />
                        <path d="M40 150V145A80 80 0 1 1 160 145V150" fill="none" stroke="#b5532f" stroke-width="14" stroke-dasharray="9 7" />
                        <path d="M40 150V145A80 80 0 1 1 160 145V150" fill="none" stroke="#1f4e9c" stroke-width="1.5" />
                        <g transform="translate(88 62) scale(0.6)">
                            <path class="andalusian-glint" :d="star" fill="#e0a526" />
                        </g>
                    </svg>
                    <div class="grid grid-cols-[16.5%_7%_1fr_7%_16.5%]">
                        <div class="andalusian-tile"></div>
                        <div class="bg-rose"></div>
                        <div class="grid min-w-0 justify-items-center gap-3 bg-card px-1 pt-2 pb-8">
                            <p v-if="copy.title" class="text-xs tracking-[0.2em] text-rose uppercase rtl:text-sm rtl:tracking-normal">{{ copy.title }}</p>
                            <h1 class="display grid gap-1 text-4xl leading-tight font-semibold text-gold sm:text-5xl rtl:leading-[1.6]">
                                <span class="wrap-anywhere"><span class="couple-name">{{ names.first }}</span></span>
                                <template v-if="names.second">
                                    <span class="text-2xl text-rose">{{ t.and }}</span>
                                    <span class="wrap-anywhere"><span class="couple-name">{{ names.second }}</span></span>
                                </template>
                            </h1>
                            <svg viewBox="0 0 40 40" class="size-5" aria-hidden="true"><path :d="star" fill="#e0a526" /></svg>
                            <p class="grid text-sm tabular-nums">
                                <span>{{ formatDate({ weekday: 'long' }) }}</span>
                                <span class="display text-2xl font-semibold text-gold">{{ formatDate({ day: 'numeric', month: 'long' }) }}</span>
                                <span>{{ formatDate({ year: 'numeric' }) }}</span>
                            </p>
                        </div>
                        <div class="bg-rose"></div>
                        <div class="andalusian-tile"></div>
                    </div>
                </div>

                <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'andalusian-countdown'" class="grid gap-4">
                <h2 v-if="!dayOver" id="andalusian-countdown" class="display text-center text-2xl text-gold rtl:leading-relaxed">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-2">
                    <div v-for="(value, unit) in countdown" :key="unit" class="grid justify-items-center gap-1 text-center">
                        <dd class="relative grid aspect-square w-full max-w-24 place-content-center">
                            <svg viewBox="0 0 40 40" class="absolute inset-0 size-full" aria-hidden="true">
                                <path :d="star" fill="#1f4e9c" />
                                <path :d="star" fill="none" stroke="#e0a526" stroke-width="0.8" transform="translate(20 20) scale(0.82) translate(-20 -20)" />
                            </svg>
                            <span class="relative text-xl font-semibold text-card tabular-nums sm:text-2xl">{{ value }}</span>
                        </dd>
                        <dt class="text-xs text-rose">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl leading-relaxed text-gold">{{ celebration }}</p>
            </section>

            <section :class="tiled" aria-labelledby="andalusian-details">
                <div :class="card">
                    <h2 id="andalusian-details" :class="heading">{{ t.detailsTitle }}</h2>
                    <ul class="mt-6 grid gap-6">
                        <li v-for="item in agenda" :key="item.key" class="flex gap-3 text-start">
                            <svg viewBox="0 0 40 40" class="mt-1 size-5 shrink-0" aria-hidden="true"><path :d="star" fill="#b5532f" /></svg>
                            <div class="grid gap-0.5">
                                <h3 v-if="item.title" class="font-medium text-rose">{{ item.title }}</h3>
                                <p class="display text-xl font-semibold text-gold tabular-nums">{{ item.when }}</p>
                                <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                                <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                                <a v-if="item.map" class="mt-1 text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                            </div>
                        </li>
                    </ul>
                    <dl v-if="notes.length" class="mt-6 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 border-t border-line pt-5 text-sm">
                        <template v-for="note in notes" :key="note.label">
                            <dt class="font-medium text-gold">{{ note.label }}</dt>
                            <dd>{{ note.text }}</dd>
                        </template>
                    </dl>
                    <div v-if="calendarUrl" class="mt-7 flex justify-center">
                        <a :class="[button, 'bg-gold text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                    </div>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="tiled" aria-labelledby="andalusian-rsvp">
                <div :class="[card, 'grid gap-6']">
                    <div>
                        <h2 id="andalusian-rsvp" :class="heading">{{ t.rsvp }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                    </div>
                    <RsvpForm :t="t" />
                </div>
            </section>

            <section id="wishes" :class="tiled" aria-labelledby="andalusian-wishes">
                <div :class="[card, 'grid gap-6']">
                    <div>
                        <h2 id="andalusian-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                    </div>
                    <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                    <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                </div>
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <svg viewBox="0 0 40 40" class="size-6" aria-hidden="true"><path :d="star" fill="#1f4e9c" /></svg>
                <p class="display text-3xl font-semibold text-gold rtl:leading-relaxed"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>

        <div class="h-1 bg-gold"></div>
        <svg class="block h-12 w-full" aria-hidden="true"><rect width="100%" height="100%" fill="url(#andalusian-zellige)" /></svg>
    </div>
</template>

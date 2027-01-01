<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Burgundy velvet: champagne type on deep wine, the names stacked inside a double-ruled frame with flourished corners. */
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

const corners = ['top-1.5 left-1.5', 'top-1.5 right-1.5 -scale-x-100', 'bottom-1.5 left-1.5 -scale-y-100', 'bottom-1.5 right-1.5 -scale-100'];

const button =
    'cursor-pointer border border-gold px-5 py-2 text-sm tracking-[0.12em] uppercase rtl:tracking-normal focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const panel = 'border-[3px] border-double border-gold-light bg-card/80 p-6 sm:p-9';
const heading = 'display text-center text-3xl text-gold sm:text-4xl';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:ital,wght@0,500;0,600;1,500&display=swap" />
    </Head>

    <div class="theme-burgundy min-h-screen bg-paper text-ink">
        <svg class="hidden" aria-hidden="true">
            <symbol id="burgundy-corner" viewBox="0 0 64 64">
                <g fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
                    <path d="M3 61V14Q3 3 14 3h47" />
                    <path d="M9 61V18q0-9 9-9h43" stroke-width="0.8" />
                    <path d="M16 40c0-14 10-24 24-24" />
                    <path d="M24 30c3-4 8-6 12-5-1 5-6 8-12 5Z" fill="currentColor" stroke="none" />
                    <path d="M30 24c4-3 9-3 12 0-4 3-8 3-12 0Z" fill="currentColor" stroke="none" opacity="0.7" />
                </g>
                <circle cx="16" cy="16" r="3" fill="currentColor" />
            </symbol>
            <symbol id="burgundy-flourish" viewBox="0 0 220 24">
                <g fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round">
                    <path d="M4 12h72M144 12h72" />
                    <path d="M76 12c10-10 22-10 28 0-6 8-16 6-16 0M144 12c-10-10-22-10-28 0 6 8 16 6 16 0" />
                </g>
                <path d="M110 4l6 8-6 8-6-8Z" fill="currentColor" />
            </symbol>
        </svg>

        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-20">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex border border-gold-light" role="group" aria-label="Language">
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-gold text-paper' : 'text-gold'" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-gold text-paper' : 'text-gold'" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[button, playing ? 'bg-gold text-paper' : 'text-gold']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="burgundy-sheen relative border-[3px] border-double border-gold p-2">
                <svg v-for="corner in corners" :key="corner" class="absolute size-14 text-gold sm:size-16" :class="corner" aria-hidden="true"><use href="#burgundy-corner" /></svg>
                <div class="grid justify-items-center gap-4 border border-gold-light px-3 py-14 text-center min-[360px]:px-5 sm:px-10">
                    <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                    <template v-if="verse">
                        <p class="verse max-w-[32ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                        <p v-if="verse.translation" class="max-w-[42ch] text-sm text-muted italic">{{ verse.translation }}</p>
                        <p class="text-xs text-muted">{{ verse.reference }}</p>
                    </template>

                    <svg class="my-2 w-full max-w-56 text-gold-light" aria-hidden="true" viewBox="0 0 220 24"><use href="#burgundy-flourish" /></svg>

                    <p v-if="families.first || families.second" class="text-sm text-muted">
                        {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                    </p>
                    <p v-if="copy.invite" class="max-w-[36ch]">{{ copy.invite }}</p>
                    <p v-if="copy.title" class="text-xs tracking-[0.35em] text-gold uppercase rtl:text-sm rtl:tracking-normal">{{ copy.title }}</p>
                    <h1 class="display grid justify-items-center text-6xl leading-none text-gold sm:text-7xl rtl:leading-[1.5]">
                        <span><span class="couple-name">{{ names.first }}</span></span>
                        <template v-if="names.second">
                            <span class="display-italic my-2 text-3xl text-rose rtl:my-0">{{ t.and }}</span>
                            <span><span class="couple-name">{{ names.second }}</span></span>
                        </template>
                    </h1>
                    <p v-if="copy.blessing" class="max-w-[38ch] text-muted italic">{{ copy.blessing }}</p>

                    <div class="mt-3 grid justify-items-center gap-2 tabular-nums">
                        <p class="text-xs tracking-[0.3em] text-gold uppercase rtl:text-sm rtl:tracking-normal">{{ formatDate({ weekday: 'long' }) }}</p>
                        <div class="flex items-center gap-2 min-[360px]:gap-3 sm:gap-5">
                            <span class="w-[4.5rem] text-end text-sm min-[360px]:w-20 sm:w-24">{{ formatDate({ month: 'long' }) }}</span>
                            <span class="display grid size-20 place-content-center rounded-full border-[3px] border-double border-gold text-4xl text-gold">
                                {{ formatDate({ day: 'numeric' }) }}
                            </span>
                            <span class="w-[4.5rem] text-start text-sm min-[360px]:w-20 sm:w-24">{{ formatDate({ year: 'numeric' }) }}</span>
                        </div>
                    </div>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'burgundy-countdown'" class="grid gap-5 border-y-[3px] border-double border-gold-light py-6">
                <h2 v-if="!dayOver" id="burgundy-countdown" class="display-italic text-center text-2xl text-gold">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="flex items-start justify-center">
                    <template v-for="(value, unit, index) in countdown" :key="unit">
                        <span v-if="index > 0" class="mt-3 size-2 rotate-45 bg-gold-light sm:mx-2" aria-hidden="true"></span>
                        <div class="grid max-w-[4.5rem] min-w-0 flex-1 text-center sm:max-w-20">
                            <dd class="display text-4xl tabular-nums sm:text-5xl">{{ value }}</dd>
                            <dt class="text-[11px] tracking-[0.1em] text-gold uppercase min-[360px]:tracking-[0.2em] rtl:text-xs rtl:tracking-normal">{{ t[unit] }}</dt>
                        </div>
                    </template>
                </dl>
                <p v-else class="display-italic text-center text-2xl text-gold">{{ celebration }}</p>
            </section>

            <section :class="panel" aria-labelledby="burgundy-details">
                <h2 id="burgundy-details" :class="heading">{{ t.detailsTitle }}</h2>
                <template v-for="(item, index) in agenda" :key="item.key">
                    <svg v-if="index > 0" class="mx-auto mt-6 w-full max-w-40 text-gold-light" aria-hidden="true" viewBox="0 0 220 24"><use href="#burgundy-flourish" /></svg>
                    <div class="mt-6 grid justify-items-center gap-1 text-center">
                        <h3 v-if="item.title" class="text-xs tracking-[0.3em] text-rose uppercase rtl:text-sm rtl:tracking-normal">{{ item.title }}</h3>
                        <p class="display text-3xl tabular-nums">{{ item.when }}</p>
                        <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                        <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                        <a v-if="item.map" class="mt-1 text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                    </div>
                </template>
                <div v-if="notes.length" class="mt-8 grid gap-1 border-t border-line pt-5 text-center text-sm">
                    <p v-for="note in notes" :key="note.label"><span class="text-gold">{{ note.label }}</span> · {{ note.text }}</p>
                </div>
                <div class="mt-7 flex justify-center">
                    <a :class="[button, 'bg-gold text-paper']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="[panel, 'grid gap-6']" aria-labelledby="burgundy-rsvp">
                <div>
                    <h2 id="burgundy-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <svg class="mx-auto mt-3 w-full max-w-40 text-gold-light" aria-hidden="true" viewBox="0 0 220 24"><use href="#burgundy-flourish" /></svg>
                    <p class="mx-auto mt-3 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[panel, 'grid gap-6']" aria-labelledby="burgundy-wishes">
                <div>
                    <h2 id="burgundy-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <svg class="mx-auto mt-3 w-full max-w-40 text-gold-light" aria-hidden="true" viewBox="0 0 220 24"><use href="#burgundy-flourish" /></svg>
                    <p class="mx-auto mt-3 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <svg class="w-full max-w-48 text-gold-light" aria-hidden="true" viewBox="0 0 220 24"><use href="#burgundy-flourish" /></svg>
                <p class="display text-3xl text-gold rtl:leading-relaxed"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing" class="italic">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

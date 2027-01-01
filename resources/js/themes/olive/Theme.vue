<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Olive grove: the names inside a hand-drawn olive wreath, a deep olive countdown band, sprig-topped cards. */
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

const leaf = 'M0 0C5-6 15-7 24 0C15 7 5 6 0 0Z';
const onCircle = (degrees: number, radius = 150) => {
    const angle = (degrees * Math.PI) / 180;

    return [180 + radius * Math.cos(angle), 180 + radius * Math.sin(angle)];
};

const wreathLeaves = Array.from({ length: 12 }, (_, index) => {
    const degrees = 104 + index * 12;
    const [x, y] = onCircle(degrees);
    const tilt = index % 2 ? 38 : -38;

    return {
        transform: `translate(${x} ${y}) rotate(${degrees + 90 + tilt}) scale(${1.25 - index * 0.04})`,
        light: index % 3 === 1,
    };
});

const wreathOlives = [3, 6, 9].map((index) => {
    const degrees = 110 + index * 12;
    const [x, y] = onCircle(degrees, index % 2 ? 160 : 140);

    return { x, y, rotate: degrees, ripe: index === 6 };
});

const sprigLeaves = [20, 38, 56, 74, 92].flatMap((x, index) => [
    `translate(${x} 20) rotate(${-40 + index * 2})`,
    `translate(${x + 9} 20) rotate(${40 - index * 2})`,
]);

const button =
    'cursor-pointer rounded-(--radius-button) border border-gold px-5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const card = 'relative rounded-md border border-gold-light bg-card px-6 pt-9 pb-7 sm:px-8';
const heading = 'display text-center text-3xl text-gold rtl:leading-relaxed';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=EB+Garamond:ital,wght@0,400;0,500;1,400;1,500&display=swap" />
    </Head>

    <div class="theme-olive min-h-screen bg-paper text-ink">
        <svg class="hidden" aria-hidden="true">
            <symbol id="olive-sprig" viewBox="0 0 124 40">
                <path d="M4 21C34 19 70 22 104 20c6 0 10-1 14-2" fill="none" stroke="#4b5a2a" stroke-width="1.4" stroke-linecap="round" />
                <g fill="#8f9e5f" stroke="#4b5a2a" stroke-width="0.7">
                    <path v-for="transform in sprigLeaves" :key="transform" :d="leaf" :transform="transform" />
                    <path :d="leaf" transform="translate(104 20) rotate(-6)" />
                </g>
                <ellipse cx="48" cy="28" rx="3.4" ry="4.4" fill="#4b5a2a" />
                <ellipse cx="80" cy="12" rx="3.4" ry="4.4" fill="#5c4458" />
            </symbol>
        </svg>

        <div class="mx-auto grid max-w-4xl gap-10 px-4 pt-5 pb-16">
            <nav class="mx-auto flex w-full max-w-xl items-center justify-between gap-3" aria-label="Language and music">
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

            <header class="mx-auto grid w-full max-w-xl justify-items-center gap-4 text-center">
                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted">{{ verse.translation }}</p>
                    <p class="text-xs text-(--olive-gold)">{{ verse.reference }}</p>
                </template>

                <p v-if="families.first || families.second" class="mt-3 text-sm text-muted">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-(--olive-gold)">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[38ch]">{{ copy.invite }}</p>

                <div class="grid w-full max-w-[24rem] place-items-center">
                    <svg viewBox="0 0 360 360" class="col-start-1 row-start-1 aspect-square w-full" aria-hidden="true">
                        <g class="olive-branch">
                            <path d="M154 328A150 150 0 0 1 128.7 39" fill="none" stroke="#4b5a2a" stroke-width="2" stroke-linecap="round" />
                            <path d="M160 331A152 152 0 0 1 60 92" fill="none" stroke="#4b5a2a" stroke-width="0.8" stroke-linecap="round" opacity="0.6" />
                            <g stroke="#4b5a2a" stroke-width="0.8">
                                <path v-for="(item, index) in wreathLeaves" :key="index" :d="leaf" :transform="item.transform" :fill="item.light ? '#b5bf93' : '#8f9e5f'" />
                            </g>
                            <ellipse v-for="olive in wreathOlives" :key="olive.rotate" :cx="olive.x" :cy="olive.y" rx="5" ry="7" :transform="`rotate(${olive.rotate} ${olive.x} ${olive.y})`" :fill="olive.ripe ? '#5c4458' : '#4b5a2a'" />
                        </g>
                        <g class="olive-branch olive-branch-mirror" transform="matrix(-1 0 0 1 360 0)">
                            <path d="M154 328A150 150 0 0 1 128.7 39" fill="none" stroke="#4b5a2a" stroke-width="2" stroke-linecap="round" />
                            <path d="M160 331A152 152 0 0 1 60 92" fill="none" stroke="#4b5a2a" stroke-width="0.8" stroke-linecap="round" opacity="0.6" />
                            <g stroke="#4b5a2a" stroke-width="0.8">
                                <path v-for="(item, index) in wreathLeaves" :key="index" :d="leaf" :transform="item.transform" :fill="item.light ? '#8f9e5f' : '#b5bf93'" />
                            </g>
                            <ellipse v-for="olive in wreathOlives" :key="olive.rotate" :cx="olive.x" :cy="olive.y" rx="5" ry="7" :transform="`rotate(${olive.rotate} ${olive.x} ${olive.y})`" :fill="olive.ripe ? '#4b5a2a' : '#5c4458'" />
                        </g>
                        <path d="M154 328 180 340 206 328M180 340c-14-12-26-2-14 6 6 4 10-2 14-6Zm0 0c14-12 26-2 14 6-6 4-10-2-14-6Zm0 0-8 16m8-16 8 16" fill="none" stroke="#b08d3a" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
                    </svg>
                    <div class="col-start-1 row-start-1 grid justify-items-center gap-2 px-[19%] py-14">
                        <p v-if="copy.title" class="text-xs tracking-[0.25em] text-(--olive-gold) uppercase rtl:text-sm rtl:tracking-normal">{{ copy.title }}</p>
                        <h1 class="display grid text-4xl leading-tight text-gold sm:text-5xl rtl:leading-[1.7]">
                            <span class="wrap-anywhere"><span class="couple-name">{{ names.first }}</span></span>
                            <template v-if="names.second">
                                <span class="text-2xl text-(--olive-gold)">{{ t.and }}</span>
                                <span class="wrap-anywhere"><span class="couple-name">{{ names.second }}</span></span>
                            </template>
                        </h1>
                    </div>
                </div>

                <p class="flex flex-wrap items-center justify-center gap-x-3 gap-y-1 text-lg tabular-nums">
                    <span>{{ formatDate({ weekday: 'long' }) }}</span>
                    <span class="text-(--olive-gold)" aria-hidden="true">❧</span>
                    <span class="display text-2xl text-gold">{{ formatDate({ day: 'numeric', month: 'long', year: 'numeric' }) }}</span>
                </p>
                <p v-if="copy.blessing" class="max-w-[40ch] text-muted italic rtl:not-italic">{{ copy.blessing }}</p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'olive-countdown'" class="mx-auto grid w-full max-w-xl gap-4 rounded-lg bg-gold px-4 py-6 text-card">
                <h2 v-if="!dayOver" id="olive-countdown" class="display text-center text-xl rtl:leading-relaxed">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4">
                    <div v-for="(value, unit, index) in countdown" :key="unit" class="relative grid text-center">
                        <svg v-if="index" viewBox="0 0 24 24" class="absolute -start-2 top-3 size-4 text-gold-light sm:top-4" aria-hidden="true">
                            <path :d="leaf" transform="translate(0 12)" fill="currentColor" />
                        </svg>
                        <dd class="display text-3xl tabular-nums sm:text-4xl">{{ value }}</dd>
                        <dt class="text-xs opacity-90">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl leading-relaxed">{{ celebration }}</p>
            </section>

            <svg viewBox="0 0 124 40" class="olive-sway mx-auto w-full max-w-44" aria-hidden="true"><use href="#olive-sprig" /></svg>

            <section aria-labelledby="olive-details" class="grid gap-6">
                <h2 id="olive-details" :class="heading">{{ t.detailsTitle }}</h2>
                <div class="mx-auto grid w-full max-w-xl gap-8" :class="notes.length ? 'lg:max-w-4xl lg:grid-cols-2 lg:items-start' : ''">
                    <div :class="card">
                        <svg viewBox="0 0 124 40" class="absolute -top-4 start-5 w-20 bg-paper px-1 rtl:-scale-x-100" aria-hidden="true"><use href="#olive-sprig" /></svg>
                        <div v-for="(item, index) in agenda" :key="item.key" class="grid gap-1 text-start" :class="index ? 'mt-5 border-t border-line pt-5' : ''">
                            <h3 v-if="item.title" class="text-sm font-medium text-(--olive-gold)">{{ item.title }}</h3>
                            <p class="display text-2xl text-gold tabular-nums">{{ item.when }}</p>
                            <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                            <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                            <a v-if="item.map" class="mt-1 w-fit text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                        </div>
                        <div v-if="calendarUrl" class="mt-7">
                            <a :class="[button, 'inline-block bg-gold text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                        </div>
                    </div>
                    <dl v-if="notes.length" :class="[card, 'grid gap-5']">
                        <svg viewBox="0 0 124 40" class="absolute -top-4 start-5 w-20 bg-paper px-1 rtl:-scale-x-100" aria-hidden="true"><use href="#olive-sprig" /></svg>
                        <div v-for="note in notes" :key="note.label" class="text-start">
                            <dt class="text-sm font-medium text-(--olive-gold)">{{ note.label }}</dt>
                            <dd class="mt-0.5 text-lg">{{ note.text }}</dd>
                        </div>
                    </dl>
                </div>
            </section>

            <svg viewBox="0 0 124 40" class="olive-sway mx-auto w-full max-w-44 -scale-x-100" aria-hidden="true"><use href="#olive-sprig" /></svg>

            <section v-if="rsvpsOpen" id="rsvp" :class="[card, 'mx-auto grid w-full max-w-xl gap-6']" aria-labelledby="olive-rsvp">
                <svg viewBox="0 0 124 40" class="absolute -top-4 start-5 w-20 bg-paper px-1 rtl:-scale-x-100" aria-hidden="true"><use href="#olive-sprig" /></svg>
                <div>
                    <h2 id="olive-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[card, 'mx-auto grid w-full max-w-xl gap-6']" aria-labelledby="olive-wishes">
                <svg viewBox="0 0 124 40" class="absolute -top-4 start-5 w-20 bg-paper px-1 rtl:-scale-x-100" aria-hidden="true"><use href="#olive-sprig" /></svg>
                <div>
                    <h2 id="olive-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 text-center text-sm text-muted">
                <svg viewBox="0 0 124 40" class="w-24" aria-hidden="true"><use href="#olive-sprig" /></svg>
                <p class="display text-3xl text-gold rtl:leading-relaxed"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

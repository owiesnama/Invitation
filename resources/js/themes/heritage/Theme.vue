<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Sudanese heritage: square panels between woven bands, with a round woven medallion carrying the date. */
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

const rays = Array.from({ length: 24 }, (_, index) => index * 15);

const button =
    'cursor-pointer rounded-sm border-2 border-ink px-5 py-2 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const panel = 'border-2 border-ink bg-card';
const heading = 'display text-center text-3xl text-gold';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Reem+Kufi:wght@400;600&display=swap" />
    </Head>

    <div class="theme-heritage min-h-screen bg-paper text-ink">
        <div class="band" aria-hidden="true"></div>

        <div class="mx-auto grid max-w-xl gap-8 px-4 pt-5 pb-16">
            <nav class="flex items-center justify-between" aria-label="Language and music">
                <div class="inline-flex border-2 border-ink" role="group" aria-label="Language">
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-ink text-paper' : ''" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-ink text-paper' : ''" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[button, playing ? 'bg-ink text-paper' : '']" :aria-pressed="playing" @click="toggleMusic">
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
                <p v-if="copy.title" class="text-sm tracking-[0.2em] text-(--heritage-teal) uppercase rtl:tracking-normal">{{ copy.title }}</p>
                <h1 class="display flex flex-wrap items-baseline justify-center gap-x-4 text-6xl leading-tight font-semibold text-gold sm:text-7xl rtl:leading-[1.5]">
                    <span><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="text-3xl text-(--heritage-teal)">{{ t.and }}</span>
                        <span><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>
                <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>

                <div class="relative mt-2 grid size-56 place-content-center text-center">
                    <svg viewBox="-100 -100 200 200" class="absolute inset-0 size-full" aria-hidden="true">
                        <circle r="98" style="fill: var(--color-ink)" />
                        <circle r="92" style="fill: var(--color-gold-light)" />
                        <path v-for="turn in rays" :key="turn" d="M0-92 12-68H-12Z" :style="{ fill: turn % 30 ? 'var(--color-sage)' : 'var(--color-gold)' }" :transform="`rotate(${turn})`" />
                        <circle r="68" style="fill: var(--color-ink)" />
                        <circle r="64" style="fill: var(--color-card)" />
                        <circle r="58" fill="none" style="stroke: var(--color-gold)" stroke-width="1.5" stroke-dasharray="3 5" />
                    </svg>
                    <p class="relative text-sm">{{ formatDate({ weekday: 'long' }) }}</p>
                    <p class="display relative text-5xl leading-none font-semibold text-gold tabular-nums">{{ formatDate({ day: 'numeric' }) }}</p>
                    <p class="relative text-sm">{{ formatDate({ month: 'long', year: 'numeric' }) }}</p>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'heritage-countdown'" :class="panel">
                <div class="band narrow" aria-hidden="true"></div>
                <div class="grid gap-4 p-5">
                    <h2 v-if="!dayOver" id="heritage-countdown" class="display text-center text-xl text-gold">{{ t.countdownTitle }}</h2>
                    <dl v-if="remaining > 0" class="grid grid-cols-4 divide-x-2 divide-ink rtl:divide-x-reverse">
                        <div v-for="(value, unit) in countdown" :key="unit" class="text-center">
                            <dd class="display text-3xl font-semibold tabular-nums sm:text-4xl">{{ value }}</dd>
                            <dt class="text-xs text-muted">{{ t[unit] }}</dt>
                        </div>
                    </dl>
                    <p v-else class="display text-center text-2xl text-gold">{{ celebration }}</p>
                </div>
            </section>

            <section :class="panel" aria-labelledby="heritage-details">
                <div class="band narrow" aria-hidden="true"></div>
                <div class="p-6 sm:p-8">
                    <h2 id="heritage-details" :class="heading">{{ t.detailsTitle }}</h2>
                    <div v-for="item in agenda" :key="item.key" class="mt-5 grid justify-items-center gap-1 text-center">
                        <h3 v-if="item.title" class="text-sm font-medium text-(--heritage-teal)">{{ item.title }}</h3>
                        <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                        <p v-if="item.place" class="text-lg font-medium">{{ item.place }}</p>
                        <p v-if="item.address" class="text-muted">{{ item.address }}</p>
                        <a v-if="item.map" class="mt-1 text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                    </div>
                    <p v-for="note in notes" :key="note.label" class="mt-4 text-center text-sm text-muted">{{ note.label }}: {{ note.text }}</p>
                    <div class="mt-6 flex justify-center">
                        <a :class="[button, 'bg-gold text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                    </div>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="panel" aria-labelledby="heritage-rsvp">
                <div class="band narrow" aria-hidden="true"></div>
                <div class="grid gap-6 p-6 sm:p-8">
                    <div>
                        <h2 id="heritage-rsvp" :class="heading">{{ t.rsvp }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                    </div>
                    <RsvpForm :t="t" />
                </div>
            </section>

            <section id="wishes" :class="panel" aria-labelledby="heritage-wishes">
                <div class="band narrow" aria-hidden="true"></div>
                <div class="grid gap-6 p-6 sm:p-8">
                    <div>
                        <h2 id="heritage-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                    </div>
                    <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                    <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                </div>
            </section>

            <footer class="grid justify-items-center gap-1 text-center text-sm text-muted">
                <p class="display text-3xl font-semibold text-gold"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>

        <div class="band" aria-hidden="true"></div>
    </div>
</template>

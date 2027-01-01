<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Bold modern: black on off-white with one vermilion accent, names that fill the width and numbered, start-aligned sections. */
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
    'cursor-pointer border-2 border-ink text-sm font-bold uppercase focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold-light';
const small = 'px-4 py-2';
const section = 'grid gap-5 border-t-[6px] border-ink pt-5 sm:grid-cols-[7rem_minmax(0,1fr)] sm:gap-8';
const number = 'display text-6xl leading-none text-gold-light sm:text-7xl';
const heading = 'display text-4xl leading-none uppercase sm:text-5xl rtl:leading-[1.4]';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Anton&family=Cairo:wght@700;900&display=swap" />
    </Head>

    <div class="theme-bold min-h-screen bg-paper text-ink">
        <div class="h-3 bg-gold-light" aria-hidden="true"></div>

        <div class="mx-auto grid max-w-3xl gap-14 px-5 pt-5 pb-16 sm:px-8">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex" role="group" aria-label="Language">
                    <button type="button" :class="[button, small, lang === 'ar' ? 'bg-ink text-paper' : '']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">عربي</button>
                    <button type="button" :class="[button, small, '-ms-0.5', lang === 'en' ? 'bg-ink text-paper' : '']" :aria-pressed="lang === 'en'" @click="setLang('en')">EN</button>
                </div>
                <button v-if="hasMusic" type="button" :class="[button, small, playing ? 'bg-gold-light text-ink' : '']" :aria-pressed="playing" @click="toggleMusic">
                    <span class="me-2 inline-block size-2.5 align-middle" :class="playing ? 'bg-ink' : 'bg-gold-light'" aria-hidden="true"></span>{{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid gap-8">
                <div class="grid gap-3 border-s-[6px] border-gold-light ps-4 text-start">
                    <p class="verse text-xl">بسم الله الرحمن الرحيم</p>
                    <template v-if="verse">
                        <p class="verse max-w-[36ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                        <p v-if="verse.translation" class="max-w-[52ch] text-sm text-muted">{{ verse.translation }}</p>
                        <p class="text-xs font-bold tracking-widest uppercase rtl:tracking-normal">{{ verse.reference }}</p>
                    </template>
                </div>

                <div class="grid gap-2 text-start">
                    <p v-if="families.first || families.second" class="text-sm font-bold uppercase rtl:text-base">
                        {{ families.first }} <span v-if="families.first && families.second" class="bg-gold-light px-1">{{ t.and }}</span> {{ families.second }}
                    </p>
                    <p v-if="copy.invite" class="max-w-[40ch] text-lg">{{ copy.invite }}</p>
                    <p v-if="copy.title" class="w-fit bg-ink px-2 py-0.5 text-sm font-bold tracking-widest text-paper uppercase rtl:tracking-normal">{{ copy.title }}</p>
                </div>

                <h1 class="display bold-names grid text-start uppercase">
                    <span><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="text-gold-light">{{ t.and }}</span>
                        <span><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>

                <p v-if="copy.blessing" class="max-w-[44ch] border-t-2 border-ink pt-3 text-lg">{{ copy.blessing }}</p>

                <div class="grid grid-cols-[auto_minmax(0,1fr)] items-end gap-x-4 border-y-[6px] border-ink py-4 tabular-nums">
                    <span class="display text-[clamp(5rem,30vw,10rem)] leading-[0.8] rtl:leading-none">{{ formatDate({ day: 'numeric' }) }}</span>
                    <span class="grid gap-1 pb-1 text-start">
                        <span class="w-fit bg-gold-light px-1.5 text-sm font-bold uppercase">{{ formatDate({ weekday: 'long' }) }}</span>
                        <span class="display text-3xl leading-none uppercase sm:text-5xl rtl:leading-snug">{{ formatDate({ month: 'long' }) }}</span>
                        <span class="text-lg font-bold">{{ formatDate({ year: 'numeric' }) }}</span>
                    </span>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :class="section" :aria-labelledby="dayOver ? undefined : 'bold-countdown'">
                <p :class="number" aria-hidden="true">01</p>
                <div class="grid gap-6">
                    <h2 v-if="!dayOver" id="bold-countdown" :class="heading">{{ t.countdownTitle }}</h2>
                    <dl v-if="remaining > 0" class="grid grid-cols-2 gap-x-4 gap-y-6 sm:grid-cols-4">
                        <div v-for="(value, unit) in countdown" :key="unit" class="grid border-s-4 border-gold-light ps-3 text-start">
                            <dd class="display text-6xl leading-none tabular-nums sm:text-7xl rtl:leading-tight">{{ value }}</dd>
                            <dt class="mt-1 text-xs font-bold tracking-widest uppercase rtl:text-sm rtl:tracking-normal">{{ t[unit] }}</dt>
                        </div>
                    </dl>
                    <p v-else class="display text-3xl leading-tight uppercase rtl:leading-normal">{{ celebration }}</p>
                </div>
            </section>

            <section :class="section" aria-labelledby="bold-details">
                <p :class="number" aria-hidden="true">02</p>
                <div class="grid gap-6">
                    <h2 id="bold-details" :class="heading">{{ t.detailsTitle }}</h2>
                    <div class="grid">
                        <div v-for="item in agenda" :key="item.key" class="grid gap-2 border-t-2 border-ink py-4 sm:grid-cols-[11rem_minmax(0,1fr)] sm:gap-6">
                            <p class="display text-2xl text-gold-light tabular-nums">{{ item.when }}</p>
                            <div class="grid gap-1 text-start">
                                <h3 v-if="item.title" class="text-xl font-bold uppercase">{{ item.title }}</h3>
                                <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                                <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                                <a v-if="item.map" class="mt-1 w-fit border-b-2 border-gold-light text-sm font-bold uppercase" :href="item.map" target="_blank" rel="noopener">
                                    {{ t.directions }} <span class="inline-block rtl:-scale-x-100" aria-hidden="true">→</span>
                                </a>
                            </div>
                        </div>
                    </div>
                    <dl v-if="notes.length" class="grid gap-3 border-t-2 border-ink pt-4 sm:grid-cols-2">
                        <div v-for="note in notes" :key="note.label" class="text-start">
                            <dt class="flex items-center gap-2 text-xs font-bold tracking-widest uppercase rtl:text-sm rtl:tracking-normal"><span class="size-2.5 bg-gold-light" aria-hidden="true"></span>{{ note.label }}</dt>
                            <dd class="text-lg">{{ note.text }}</dd>
                        </div>
                    </dl>
                    <a :class="[button, 'w-fit bg-ink px-6 py-3 text-paper']" :href="calendarUrl" target="_blank" rel="noopener">
                        {{ t.addCal }} <span class="inline-block rtl:-scale-x-100" aria-hidden="true">→</span>
                    </a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="section" aria-labelledby="bold-rsvp">
                <p :class="number" aria-hidden="true">03</p>
                <div class="grid min-w-0 gap-6">
                    <div class="grid gap-3 text-start">
                        <h2 id="bold-rsvp" :class="heading">{{ t.rsvp }}</h2>
                        <p class="max-w-[50ch] text-muted">{{ t.rsvpLede }}</p>
                    </div>
                    <div class="border-2 border-ink bg-card p-5 sm:p-7">
                        <RsvpForm :t="t" />
                    </div>
                </div>
            </section>

            <section id="wishes" :class="section" aria-labelledby="bold-wishes">
                <p :class="number" aria-hidden="true">{{ rsvpsOpen ? '04' : '03' }}</p>
                <div class="grid min-w-0 gap-6">
                    <div class="grid gap-3 text-start">
                        <h2 id="bold-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                        <p class="max-w-[50ch] text-muted">{{ t.wishesLede }}</p>
                    </div>
                    <div class="border-2 border-ink bg-card p-5 sm:p-7">
                        <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                    </div>
                    <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                </div>
            </section>
        </div>

        <footer class="bg-ink text-paper">
            <div class="mx-auto grid max-w-3xl gap-3 px-5 py-12 text-start sm:px-8">
                <p class="display text-[clamp(2.5rem,12vw,5rem)] leading-none uppercase [overflow-wrap:anywhere] rtl:leading-[1.4]">
                    <span class="couple-name">{{ names.first }}</span> <template v-if="names.second"><span class="text-gold-light">{{ t.and }}</span> <span class="couple-name">{{ names.second }}</span></template>
                </p>
                <p v-if="copy.closing" class="max-w-[44ch] text-sm text-paper/75">{{ copy.closing }}</p>
            </div>
        </footer>
    </div>
</template>

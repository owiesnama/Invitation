<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Letterpress: thick cotton cards on a grey-blue desk, pressed ink-blue type, printer's fleurons, and a perforated reply stub above the wishes. */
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

const leaf = 'M12 21C6 16 3 12 3 8.5 3 5.5 5.4 3.5 8 3.5c1.7 0 3.2.9 4 2.3.8-1.4 2.3-2.3 4-2.3 2.6 0 5 2 5 5 0 3.5-3 7.5-9 12.5Z';

const chip =
    'cursor-pointer rounded-[3px] bg-card px-4 py-1.5 text-sm text-ink shadow-[0_2px_0_rgba(0,0,0,0.18)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-card';
const sheet = 'letterpress-card relative bg-card px-6 py-10 sm:px-10';
const smallCaps = 'text-xs tracking-[0.3em] uppercase rtl:text-sm rtl:tracking-normal';
const heading = 'display letterpress-press text-center text-3xl text-ink rtl:leading-[1.7]';
</script>

<template>
    <Head>
        <link
            rel="stylesheet"
            href="https://fonts.googleapis.com/css2?family=Libre+Caslon+Display&family=Libre+Caslon+Text:ital,wght@0,400;0,700;1,400&display=swap"
        />
    </Head>

    <div class="theme-letterpress min-h-screen bg-(--letterpress-desk) text-ink">
        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-16">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex gap-2" role="group" aria-label="Language">
                    <button type="button" :class="[chip, lang === 'ar' ? 'underline decoration-2 underline-offset-4' : 'opacity-75']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" :class="[chip, lang === 'en' ? 'underline decoration-2 underline-offset-4' : 'opacity-75']" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[chip, playing ? 'bg-gold text-card' : '']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header :class="sheet">
                <div class="letterpress-frame grid justify-items-center gap-4 px-4 py-8 text-center sm:px-8">
                    <p class="verse letterpress-press text-xl text-gold">بسم الله الرحمن الرحيم</p>
                    <template v-if="verse">
                        <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                        <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted ltr:italic">{{ verse.translation }}</p>
                        <p class="text-xs text-muted">{{ verse.reference }}</p>
                    </template>

                    <div class="flex w-full max-w-60 items-center gap-2 text-rose" aria-hidden="true">
                        <span class="h-px flex-1 bg-current"></span>
                        <svg viewBox="0 0 24 24" class="size-4 -rotate-90"><path :d="leaf" fill="currentColor" /></svg>
                        <svg viewBox="0 0 24 24" class="size-4 rotate-90"><path :d="leaf" fill="currentColor" /></svg>
                        <span class="h-px flex-1 bg-current"></span>
                    </div>

                    <p v-if="families.first || families.second" :class="[smallCaps, 'text-muted']">
                        {{ families.first }} <span v-if="families.first && families.second" class="text-rose">{{ t.and }}</span> {{ families.second }}
                    </p>
                    <p v-if="copy.invite" class="max-w-[34ch] text-lg leading-relaxed ltr:italic">{{ copy.invite }}</p>
                    <p v-if="copy.title" :class="[smallCaps, 'text-rose']">{{ copy.title }}</p>

                    <h1 class="display letterpress-press grid justify-items-center py-2 text-5xl leading-tight text-ink sm:text-6xl rtl:leading-[1.6] rtl:font-bold">
                        <span class="max-w-full break-words"><span class="couple-name">{{ names.first }}</span></span>
                        <template v-if="names.second">
                            <span class="text-2xl text-rose ltr:italic">{{ t.and }}</span>
                            <span class="max-w-full break-words"><span class="couple-name">{{ names.second }}</span></span>
                        </template>
                    </h1>

                    <p v-if="copy.blessing" class="max-w-[38ch] text-muted">{{ copy.blessing }}</p>
                    <p class="letterpress-press w-full max-w-sm border-y border-ink/40 py-3 text-lg tabular-nums">
                        {{ formatDate({ weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }) }}
                    </p>

                    <section :aria-labelledby="dayOver ? undefined : 'letterpress-countdown'" class="mt-2 grid w-full gap-3">
                        <h2 v-if="!dayOver" id="letterpress-countdown" :class="[smallCaps, 'text-muted']">{{ t.countdownTitle }}</h2>
                        <dl v-if="remaining > 0" class="grid grid-cols-4 gap-1.5 sm:gap-3">
                            <div v-for="(value, unit) in countdown" :key="unit" class="grid gap-0.5 border-[3px] border-double border-ink/60 px-1 py-3">
                                <dd class="display letterpress-press text-3xl tabular-nums">{{ value }}</dd>
                                <dt class="text-[0.7rem] text-muted">{{ t[unit] }}</dt>
                            </div>
                        </dl>
                        <p v-else class="display letterpress-press text-2xl text-gold">{{ celebration }}</p>
                    </section>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :class="[sheet, 'letterpress-corners']" aria-labelledby="letterpress-details">
                <h2 id="letterpress-details" :class="heading">{{ t.detailsTitle }}</h2>
                <div class="mt-6 grid divide-y divide-line">
                    <div v-for="item in agenda" :key="item.key" class="grid gap-1 py-4 text-center">
                        <h3 v-if="item.title" :class="[smallCaps, 'text-rose']">{{ item.title }}</h3>
                        <p class="display letterpress-press text-2xl tabular-nums">{{ item.when }}</p>
                        <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                        <p v-if="item.address" class="text-muted">{{ item.address }}</p>
                        <a v-if="item.map" class="justify-self-center text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                    </div>
                </div>
                <p v-for="note in notes" :key="note.label" class="mt-3 text-center text-sm">
                    <span :class="[smallCaps, 'text-muted']">{{ note.label }}</span>
                    <span class="block">{{ note.text }}</span>
                </p>
                <div class="mt-6 flex justify-center">
                    <a
                        class="rounded-[3px] border border-gold bg-gold px-5 py-2 text-sm text-card shadow-[inset_0_1px_0_rgba(255,255,255,0.2)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
                        :href="calendarUrl"
                        target="_blank"
                        rel="noopener"
                    >
                        {{ t.addCal }}
                    </a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" class="letterpress-card bg-card" aria-labelledby="letterpress-rsvp">
                <div class="grid justify-items-center gap-1 px-6 py-5 text-center">
                    <svg viewBox="0 0 24 24" class="size-5 text-rose" aria-hidden="true"><path :d="leaf" fill="currentColor" /></svg>
                    <h2 id="letterpress-rsvp" :class="heading">{{ t.rsvp }}</h2>
                </div>
                <div class="letterpress-perforation" aria-hidden="true"></div>
                <div class="grid gap-6 px-6 pt-6 pb-8 sm:px-10">
                    <p class="mx-auto max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                    <RsvpForm :t="t" />
                </div>
            </section>

            <section id="wishes" class="letterpress-card bg-card" aria-labelledby="letterpress-wishes">
                <div class="grid justify-items-center gap-1 px-6 py-5 text-center">
                    <svg viewBox="0 0 24 24" class="size-5 text-rose" aria-hidden="true"><path :d="leaf" fill="currentColor" /></svg>
                    <h2 id="letterpress-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                </div>
                <div class="letterpress-perforation" aria-hidden="true"></div>
                <div class="grid gap-6 px-6 pt-6 pb-8 sm:px-10">
                    <p class="mx-auto max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                    <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                    <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                </div>
            </section>

            <footer class="grid justify-items-center gap-1 text-center text-card">
                <p class="display text-3xl rtl:leading-[1.7]"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing" class="text-sm">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

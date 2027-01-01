<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Kraft & twine: cream luggage tags hung on twine over brown kraft paper, a rubber-stamped date and typewritten details. */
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
    'type cursor-pointer rounded-(--radius-button) border-2 px-4 py-1.5 text-sm font-bold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink';
const tagBody = 'kraft-tag-body relative grid bg-card px-6 sm:px-9';
const hole = 'kraft-hole absolute top-5 left-1/2 size-5 -translate-x-1/2 rounded-full';
const heading = 'display text-center text-4xl text-ink rtl:leading-relaxed';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Courier+Prime:wght@400;700&family=Caveat:wght@600;700&display=swap" />
    </Head>

    <div class="theme-kraft min-h-screen overflow-hidden text-ink">
        <svg class="hidden" aria-hidden="true">
            <symbol id="kraft-loop" viewBox="0 0 120 72">
                <g fill="none" stroke-linecap="round">
                    <path d="M2 2C34 18 52 40 60 70M118 2C86 18 68 40 60 70" stroke="#6b4a2a" stroke-width="3.4" />
                    <path d="M2 2C34 18 52 40 60 70M118 2C86 18 68 40 60 70" stroke="#e5cf9f" stroke-width="2" stroke-dasharray="3 2.4" />
                </g>
            </symbol>
        </svg>

        <svg viewBox="0 0 400 24" preserveAspectRatio="none" class="block h-6 w-full" aria-hidden="true">
            <path d="M0 6C80 22 160 22 200 14S320 2 400 10" fill="none" stroke="#6b4a2a" stroke-width="3.4" />
            <path d="M0 6C80 22 160 22 200 14S320 2 400 10" fill="none" stroke="#e5cf9f" stroke-width="2" stroke-dasharray="3 2.4" />
        </svg>

        <div class="mx-auto grid max-w-xl gap-12 px-4 pt-3 pb-20">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex gap-2" role="group" aria-label="Language">
                    <button type="button" :class="[button, 'border-ink', lang === 'ar' ? 'bg-ink text-card' : 'bg-card/80']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">عربي</button>
                    <button type="button" :class="[button, 'border-ink', lang === 'en' ? 'bg-ink text-card' : 'bg-card/80']" :aria-pressed="lang === 'en'" @click="setLang('en')">EN</button>
                </div>
                <button v-if="hasMusic" type="button" :class="[button, 'border-ink', playing ? 'bg-ink text-card' : 'bg-card/80']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="kraft-tag kraft-swing relative mx-auto mt-8 w-full max-w-md -rotate-1">
                <svg class="absolute -top-11 left-1/2 z-10 h-[75px] w-32 -translate-x-1/2" aria-hidden="true"><use href="#kraft-loop" /></svg>
                <div :class="[tagBody, 'justify-items-center gap-4 pt-16 pb-9 text-center']">
                    <span :class="hole" aria-hidden="true"></span>
                    <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                    <template v-if="verse">
                        <p class="verse max-w-[32ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                        <p v-if="verse.translation" class="type max-w-[42ch] text-sm text-muted">{{ verse.translation }}</p>
                        <p class="type text-xs text-muted">{{ verse.reference }}</p>
                    </template>

                    <hr class="my-1 w-full border-t-2 border-dashed border-line" />

                    <p v-if="families.first || families.second" class="type text-sm text-muted">
                        {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                    </p>
                    <p v-if="copy.invite" class="type max-w-[36ch]">{{ copy.invite }}</p>
                    <p v-if="copy.title" class="type text-sm font-bold tracking-[0.2em] text-gold uppercase rtl:tracking-normal">{{ copy.title }}</p>
                    <h1 class="display grid justify-items-center text-6xl leading-none sm:text-7xl rtl:leading-[1.6]">
                        <span><span class="couple-name">{{ names.first }}</span></span>
                        <template v-if="names.second">
                            <span class="text-4xl text-gold">{{ t.and }}</span>
                            <span><span class="couple-name">{{ names.second }}</span></span>
                        </template>
                    </h1>
                    <p v-if="copy.blessing" class="type max-w-[38ch] text-sm text-muted">{{ copy.blessing }}</p>

                    <div class="kraft-stamp type mt-4 grid -rotate-6 justify-items-center gap-0.5 rounded-md border-[3px] border-gold px-6 py-3 text-gold uppercase tabular-nums">
                        <span class="text-xs font-bold tracking-[0.25em] rtl:tracking-normal">{{ formatDate({ weekday: 'long' }) }}</span>
                        <span class="text-4xl leading-tight font-bold">{{ formatDate({ day: 'numeric' }) }}</span>
                        <span class="text-sm font-bold tracking-[0.2em] rtl:tracking-normal">{{ formatDate({ month: 'long', year: 'numeric' }) }}</span>
                    </div>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'kraft-countdown'" class="grid gap-4">
                <h2 v-if="!dayOver" id="kraft-countdown" :class="heading">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="kraft-ticket type grid rotate-1 grid-cols-4 divide-x-2 divide-dashed divide-line bg-card px-4 py-4 rtl:divide-x-reverse">
                    <div v-for="(value, unit) in countdown" :key="unit" class="text-center">
                        <dd class="text-3xl font-bold tabular-nums sm:text-4xl">{{ value }}</dd>
                        <dt class="text-xs text-muted uppercase">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="kraft-ticket type rotate-1 bg-card px-8 py-5 text-center text-lg font-bold text-gold">{{ celebration }}</p>
            </section>

            <section aria-labelledby="kraft-details" class="grid gap-10">
                <h2 id="kraft-details" :class="heading">{{ t.detailsTitle }}</h2>
                <div class="grid gap-12 sm:grid-cols-2 sm:gap-x-6">
                    <div v-for="(item, index) in agenda" :key="item.key" class="kraft-tag relative" :class="index % 2 ? 'rotate-1' : '-rotate-1'">
                        <svg class="absolute -top-9 left-1/2 z-10 h-[60px] w-24 -translate-x-1/2" aria-hidden="true"><use href="#kraft-loop" /></svg>
                        <div :class="[tagBody, 'gap-1.5 pt-14 pb-7 text-center']">
                            <span :class="hole" aria-hidden="true"></span>
                            <h3 v-if="item.title" class="display text-3xl text-gold rtl:leading-relaxed">{{ item.title }}</h3>
                            <p class="type text-lg font-bold tabular-nums">{{ item.when }}</p>
                            <p v-if="item.place" class="type">{{ item.place }}</p>
                            <p v-if="item.address" class="type text-sm text-muted">{{ item.address }}</p>
                            <a v-if="item.map" class="type mt-1 text-sm font-bold text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                        </div>
                    </div>
                </div>
                <div class="kraft-label relative grid justify-items-center gap-3 bg-card px-6 pt-8 pb-6 text-center">
                    <span class="kraft-tape absolute -top-3 left-1/2 h-6 w-24 -translate-x-1/2 -rotate-2" aria-hidden="true"></span>
                    <p v-for="note in notes" :key="note.label" class="type text-sm">
                        <span class="font-bold text-gold uppercase">{{ note.label }}:</span> {{ note.text }}
                    </p>
                    <a :class="[button, 'mt-1 border-gold bg-gold text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" class="kraft-tag relative mt-6" aria-labelledby="kraft-rsvp">
                <svg class="absolute -top-11 left-1/2 z-10 h-[75px] w-32 -translate-x-1/2" aria-hidden="true"><use href="#kraft-loop" /></svg>
                <div :class="[tagBody, 'gap-6 pt-16 pb-9']">
                    <span :class="hole" aria-hidden="true"></span>
                    <div class="text-center">
                        <h2 id="kraft-rsvp" class="display text-4xl text-gold rtl:leading-relaxed">{{ t.rsvp }}</h2>
                        <p class="type mx-auto mt-2 max-w-[46ch] text-sm text-muted">{{ t.rsvpLede }}</p>
                    </div>
                    <RsvpForm :t="t" />
                </div>
            </section>

            <section id="wishes" class="kraft-tag relative mt-6" aria-labelledby="kraft-wishes">
                <svg class="absolute -top-11 left-1/2 z-10 h-[75px] w-32 -translate-x-1/2" aria-hidden="true"><use href="#kraft-loop" /></svg>
                <div :class="[tagBody, 'gap-6 pt-16 pb-9']">
                    <span :class="hole" aria-hidden="true"></span>
                    <div class="text-center">
                        <h2 id="kraft-wishes" class="display text-4xl text-gold rtl:leading-relaxed">{{ t.wishesTitle }}</h2>
                        <p class="type mx-auto mt-2 max-w-[46ch] text-sm text-muted">{{ t.wishesLede }}</p>
                    </div>
                    <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                    <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                </div>
            </section>

            <footer class="grid justify-items-center gap-1 text-center">
                <p class="display text-4xl rtl:leading-relaxed"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing" class="type text-sm">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

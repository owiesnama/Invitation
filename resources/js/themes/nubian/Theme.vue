<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Nubian colours: a sand wall with painted bands, the names inside a painted arched doorway, the countdown in four little windows. */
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

const windows = {
    days: 'bg-(--nubian-blue) text-white',
    hours: 'bg-(--nubian-turquoise) text-(--nubian-night)',
    minutes: 'bg-(--nubian-sun) text-(--nubian-night)',
    seconds: 'bg-(--nubian-clay) text-white',
} as const;

const stripes = ['border-(--nubian-blue)', 'border-(--nubian-turquoise)', 'border-(--nubian-sun)', 'border-(--nubian-clay)'];

const crown = Array.from({ length: 9 }, (_, index) => ({
    x: index * 20,
    fill: ['#1f6fb2', '#f4c430', '#2bb3a8'][index % 3],
}));

const block =
    'cursor-pointer rounded-lg border-2 border-(--nubian-night) px-4 py-1.5 text-sm font-medium shadow-[3px_3px_0_var(--nubian-night)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const panel = 'overflow-hidden rounded-xl border-4 border-(--nubian-night) bg-card';
const heading = 'display text-center text-3xl text-gold';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Lalezar&display=swap" />
    </Head>

    <div class="theme-nubian min-h-screen bg-paper text-ink">
        <div class="nubian-zigzag" aria-hidden="true"></div>
        <div class="nubian-teeth" aria-hidden="true"></div>

        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-16">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex gap-2" role="group" aria-label="Language">
                    <button type="button" :class="[block, lang === 'ar' ? 'bg-(--nubian-blue) text-white' : 'bg-card']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" :class="[block, lang === 'en' ? 'bg-(--nubian-blue) text-white' : 'bg-card']" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[block, playing ? 'bg-(--nubian-sun)' : 'bg-card']" :aria-pressed="playing" @click="toggleMusic">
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

                <p v-if="families.first || families.second" class="mt-2 rounded-full bg-card px-4 py-1 text-sm font-medium">
                    {{ families.first }} <span v-if="families.first && families.second" class="text-(--nubian-clay)">{{ t.and }}</span> {{ families.second }}
                </p>
                <p v-if="copy.invite" class="max-w-[38ch] text-lg">{{ copy.invite }}</p>

                <div class="mt-6 grid w-full justify-items-center">
                    <svg viewBox="0 0 180 22" class="w-40" aria-hidden="true">
                        <path v-for="tooth in crown" :key="tooth.x" :d="`M${tooth.x} 22 L${tooth.x + 10} 0 L${tooth.x + 20} 22Z`" :fill="tooth.fill" />
                    </svg>
                    <div class="nubian-door mt-8 grid w-[calc(100%-3.5rem)] max-w-sm justify-items-center gap-3 px-5 pt-20 pb-8">
                        <p v-if="copy.title" class="text-sm font-medium tracking-[0.2em] text-(--nubian-clay) uppercase rtl:tracking-normal">{{ copy.title }}</p>
                        <h1 class="display grid justify-items-center text-5xl leading-tight text-gold sm:text-6xl rtl:leading-[1.5]">
                            <span class="max-w-full break-words"><span class="couple-name">{{ names.first }}</span></span>
                            <template v-if="names.second">
                                <span class="my-1 grid size-12 place-content-center rounded-full bg-(--nubian-sun) text-2xl text-(--nubian-night)">{{ t.and }}</span>
                                <span class="max-w-full break-words"><span class="couple-name">{{ names.second }}</span></span>
                            </template>
                        </h1>
                    </div>
                    <div class="nubian-chequer w-full max-w-md" aria-hidden="true"></div>
                </div>

                <p v-if="copy.blessing" class="mt-2 max-w-[40ch]">{{ copy.blessing }}</p>
                <p class="flex flex-wrap items-center justify-center gap-x-3 gap-y-1 rounded-xl bg-(--nubian-blue) px-5 py-3 text-white tabular-nums">
                    <span>{{ formatDate({ weekday: 'long' }) }}</span>
                    <span class="display text-4xl text-(--nubian-sun)">{{ formatDate({ day: 'numeric' }) }}</span>
                    <span>{{ formatDate({ month: 'long', year: 'numeric' }) }}</span>
                </p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section :aria-labelledby="dayOver ? undefined : 'nubian-countdown'" class="grid gap-4">
                <h2 v-if="!dayOver" id="nubian-countdown" class="display text-center text-2xl text-(--nubian-night)">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-2 sm:gap-3">
                    <div v-for="(value, unit) in countdown" :key="unit" :class="['grid gap-0.5 rounded-t-full border-4 border-white px-1 pt-7 pb-3 text-center', windows[unit]]">
                        <dd class="display text-3xl tabular-nums sm:text-4xl">{{ value }}</dd>
                        <dt class="text-xs font-medium">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl text-gold">{{ celebration }}</p>
            </section>

            <section :class="panel" aria-labelledby="nubian-details">
                <div class="nubian-zigzag" aria-hidden="true"></div>
                <div class="grid gap-5 p-6 sm:p-8">
                    <h2 id="nubian-details" :class="heading">{{ t.detailsTitle }}</h2>
                    <div v-for="item in agenda" :key="item.key" :class="['grid gap-1 border-s-8 ps-4 text-start', stripes[item.key % stripes.length]]">
                        <h3 v-if="item.title" class="text-sm font-medium text-(--nubian-clay)">{{ item.title }}</h3>
                        <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                        <p v-if="item.place" class="text-lg font-medium">{{ item.place }}</p>
                        <p v-if="item.address" class="text-muted">{{ item.address }}</p>
                        <a v-if="item.map" class="justify-self-start text-gold underline decoration-2 underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                    </div>
                    <div v-if="notes.length" class="flex flex-wrap justify-center gap-2">
                        <p v-for="note in notes" :key="note.label" class="rounded-lg bg-(--nubian-sun) px-3 py-1 text-sm text-(--nubian-night)">{{ note.label }}: {{ note.text }}</p>
                    </div>
                    <div class="flex justify-center">
                        <a :class="[block, 'bg-gold px-5 py-2 text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                    </div>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="panel" aria-labelledby="nubian-rsvp">
                <div class="nubian-chequer" aria-hidden="true"></div>
                <div class="grid gap-6 p-6 sm:p-8">
                    <div>
                        <h2 id="nubian-rsvp" :class="heading">{{ t.rsvp }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                    </div>
                    <RsvpForm :t="t" />
                </div>
            </section>

            <section id="wishes" :class="panel" aria-labelledby="nubian-wishes">
                <div class="nubian-chequer" aria-hidden="true"></div>
                <div class="grid gap-6 p-6 sm:p-8">
                    <div>
                        <h2 id="nubian-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                        <p class="mx-auto mt-2 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                    </div>
                    <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                    <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                </div>
                <div class="nubian-chequer" aria-hidden="true"></div>
            </section>

            <footer class="grid justify-items-center gap-1 text-center">
                <p class="display text-3xl text-gold rtl:leading-[1.6]"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></p>
                <p v-if="copy.closing" class="text-sm">{{ copy.closing }}</p>
            </footer>
        </div>

        <div class="nubian-teeth rotate-180" aria-hidden="true"></div>
        <div class="nubian-zigzag" aria-hidden="true"></div>
    </div>
</template>

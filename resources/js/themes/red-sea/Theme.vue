<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Red Sea: an airy page fading from sea to sand, a start-aligned header with a round date, waves between sections. */
const props = defineProps<ThemeProps>();

const {
    lang,
    setLang,
    t,
    locale,
    formatDate,
    couple,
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
} = useInvitation(props);

const button =
    'cursor-pointer rounded-(--radius-button) border border-gold px-5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const card = 'rounded-3xl bg-card p-6 shadow-[0_18px_40px_-28px_rgba(11,114,133,0.45)] sm:p-8';
const heading = 'display text-3xl text-gold rtl:leading-relaxed';
const wave = 'red-sea-wave h-5 w-full';
</script>

<template>
    <Head>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Josefin+Sans:wght@300;400&family=Lemonada:wght@400;500&display=swap" />
    </Head>

    <div class="theme-red-sea min-h-screen text-ink">
        <div class="mx-auto grid max-w-xl gap-9 px-4 pt-5 pb-16">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex gap-1 rounded-(--radius-button) bg-card/80 p-1" role="group" aria-label="Language">
                    <button type="button" class="cursor-pointer rounded-xl px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-gold text-card' : 'text-gold'" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" class="cursor-pointer rounded-xl px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-gold text-card' : 'text-gold'" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[button, playing ? 'bg-gold text-card' : 'bg-card/80 text-gold']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <div class="grid justify-items-center gap-3 rounded-[2.5rem] bg-card/70 px-5 py-7 text-center">
                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">
                    ﴿وَمِنْ آيَاتِهِ أَنْ خَلَقَ لَكُم مِّنْ أَنْفُسِكُمْ أَزْوَاجًا لِّتَسْكُنُوا إِلَيْهَا وَجَعَلَ بَيْنَكُم مَّوَدَّةً
                    وَرَحْمَةً﴾
                </p>
                <p v-if="t.verseEn" class="max-w-[44ch] text-sm text-muted">{{ t.verseEn }}</p>
                <p class="text-xs text-rose">{{ t.verseRef }}</p>
            </div>

            <div :class="wave" aria-hidden="true"></div>

            <header class="grid gap-6 text-start sm:grid-cols-[1fr_auto] sm:items-center">
                <div class="grid gap-3">
                    <p v-if="copy.groomFamily || copy.brideFamily" class="text-sm text-muted">
                        {{ copy.groomFamily }} <span class="text-rose">{{ t.and }}</span> {{ copy.brideFamily }}
                    </p>
                    <p v-if="copy.invite" class="max-w-[38ch]">{{ copy.invite }}</p>
                    <p v-if="copy.title" class="w-fit rounded-full bg-rose/10 px-3 py-1 text-sm text-rose">{{ copy.title }}</p>
                    <h1 class="display grid text-5xl leading-tight text-gold sm:text-6xl rtl:text-4xl rtl:leading-[1.8] sm:rtl:text-5xl">
                        <span class="wrap-anywhere"><span class="couple-name">{{ couple.groom }}</span></span>
                        <span class="ps-6 text-3xl text-rose rtl:text-2xl">{{ t.and }}</span>
                        <span class="wrap-anywhere"><span class="couple-name">{{ couple.bride }}</span></span>
                    </h1>
                    <p v-if="copy.blessing" class="max-w-[40ch] text-muted">{{ copy.blessing }}</p>
                </div>
                <div class="red-sea-porthole grid size-40 place-content-center justify-self-center rounded-full bg-gold text-center text-card tabular-nums sm:justify-self-end">
                    <span class="text-sm">{{ formatDate({ weekday: 'long' }) }}</span>
                    <span class="display text-5xl leading-tight">{{ formatDate({ day: 'numeric' }) }}</span>
                    <span class="text-sm">{{ formatDate({ month: 'long', year: 'numeric' }) }}</span>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="`${couple.groom} ${t.and} ${couple.bride}`" class="mx-auto w-full max-w-xs" />

            <div :class="wave" aria-hidden="true"></div>

            <section :aria-labelledby="dayOver ? undefined : 'red-sea-countdown'" class="grid gap-4">
                <h2 v-if="!dayOver" id="red-sea-countdown" :class="heading">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-2 gap-3 sm:grid-cols-4">
                    <div v-for="(value, unit) in countdown" :key="unit" class="red-sea-water grid gap-1 rounded-3xl bg-card px-4 pt-4 pb-7 text-center">
                        <dd class="display text-4xl text-gold tabular-nums">{{ value }}</dd>
                        <dt class="text-sm text-rose">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="display text-2xl leading-relaxed text-gold">{{ celebration }}</p>
            </section>

            <div :class="wave" aria-hidden="true"></div>

            <section aria-labelledby="red-sea-details" class="grid gap-4">
                <h2 id="red-sea-details" :class="heading">{{ t.detailsTitle }}</h2>
                <article v-for="item in agenda" :key="item.key" :class="[card, 'grid gap-1 text-start']">
                    <h3 v-if="item.title" class="mb-1 w-fit rounded-full bg-rose px-3 py-0.5 text-sm text-card">{{ item.title }}</h3>
                    <p class="display text-2xl text-gold tabular-nums">{{ item.when }}</p>
                    <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                    <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                    <a v-if="item.map" class="mt-1 w-fit text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                </article>
                <ul v-if="notes.length" class="flex flex-wrap gap-2">
                    <li v-for="note in notes" :key="note.label" class="rounded-2xl bg-card px-4 py-2 text-sm">
                        <span class="text-gold">{{ note.label }}:</span> {{ note.text }}
                    </li>
                </ul>
                <div v-if="calendarUrl">
                    <a :class="[button, 'inline-block bg-gold text-card']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <div :class="wave" aria-hidden="true"></div>

            <section v-if="rsvpsOpen" id="rsvp" :class="[card, 'grid gap-6']" aria-labelledby="red-sea-rsvp">
                <div>
                    <h2 id="red-sea-rsvp" :class="heading">{{ t.rsvp }}</h2>
                    <p class="mt-2 max-w-[46ch] text-muted">{{ t.rsvpLede }}</p>
                </div>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" :class="[card, 'grid gap-6']" aria-labelledby="red-sea-wishes">
                <div>
                    <h2 id="red-sea-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                    <p class="mt-2 max-w-[46ch] text-muted">{{ t.wishesLede }}</p>
                </div>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="grid justify-items-center gap-2 pt-2 text-center text-sm text-muted">
                <div :class="[wave, 'max-w-40']" aria-hidden="true"></div>
                <p class="display text-3xl text-gold rtl:text-2xl rtl:leading-loose"><span class="couple-name">{{ couple.groom }}</span> {{ t.and }} <span class="couple-name">{{ couple.bride }}</span></p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

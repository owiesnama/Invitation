<script setup lang="ts">
import './theme.css';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Minimal white: one narrow column, start-aligned, large light type, and hairlines between sections. */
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
} = useInvitation(props);

const link = 'cursor-pointer underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink';
const label = 'text-xs tracking-[0.2em] text-muted uppercase rtl:text-sm rtl:tracking-normal';
</script>

<template>
    <div class="theme-minimal min-h-screen bg-paper text-ink">
        <div class="mx-auto grid max-w-xl gap-14 px-6 pt-8 pb-24 sm:pt-14">
            <nav class="flex items-center justify-between text-sm" aria-label="Language and music">
                <div class="flex gap-4" role="group" aria-label="Language">
                    <button type="button" :class="[link, lang === 'ar' ? 'font-medium' : 'text-muted no-underline']" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" :class="[link, lang === 'en' ? 'font-medium' : 'text-muted no-underline']" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        English
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="link" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid gap-7">
                <p v-if="families.first || families.second" :class="label">{{ families.first }} <template v-if="families.first && families.second">{{ t.and }}</template> {{ families.second }}</p>
                <p v-if="copy.title" class="text-lg">{{ copy.title }}</p>
                <p v-if="copy.invite" class="max-w-[38ch] text-lg text-muted">{{ copy.invite }}</p>
                <h1 class="text-6xl leading-[1.05] font-light sm:text-8xl rtl:leading-[1.35]">
                    <span class="couple-name">{{ names.first }}</span>
                    <template v-if="names.second">
                        <br />
                        <span class="text-muted">{{ t.and }}</span> <span class="couple-name">{{ names.second }}</span>
                    </template>
                </h1>
                <p class="text-2xl tabular-nums sm:text-3xl">
                    {{ formatDate({ weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }) }}
                </p>
                <p v-if="copy.blessing" class="max-w-[42ch] text-muted">{{ copy.blessing }}</p>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <section class="grid gap-4 border-t border-ink pt-6" :aria-labelledby="dayOver ? undefined : 'minimal-countdown'">
                <h2 v-if="!dayOver" id="minimal-countdown" :class="label">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-2 min-[360px]:gap-4">
                    <div v-for="(value, unit) in countdown" :key="unit">
                        <dd class="text-4xl font-light tabular-nums sm:text-5xl">{{ value }}</dd>
                        <dt class="text-sm text-muted">{{ t[unit] }}</dt>
                    </div>
                </dl>
                <p v-else class="text-3xl font-light">{{ celebration }}</p>
            </section>

            <section class="grid gap-5 border-t border-ink pt-6" aria-labelledby="minimal-details">
                <h2 id="minimal-details" :class="label">{{ t.detailsTitle }}</h2>
                <div v-for="item in agenda" :key="item.key" class="grid gap-1">
                    <p v-if="item.title" :class="label">{{ item.title }}</p>
                    <p v-if="item.place" class="text-2xl">{{ item.place }}</p>
                    <p class="tabular-nums">{{ item.when }}</p>
                    <p v-if="item.address" class="text-muted">{{ item.address }}</p>
                </div>
                <p v-for="note in notes" :key="note.label" class="text-muted">{{ note.label }}: {{ note.text }}</p>
                <div class="flex flex-wrap gap-x-8 gap-y-3">
                    <template v-for="item in agenda" :key="item.key">
                        <a v-if="item.map" :class="link" :href="item.map" target="_blank" rel="noopener">
                            {{ t.directions }}<template v-if="agenda.length > 1"> · {{ item.title }}</template>
                        </a>
                    </template>
                    <a :class="link" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" class="grid gap-6 border-t border-ink pt-6" aria-labelledby="minimal-rsvp">
                <h2 id="minimal-rsvp" :class="label">{{ t.rsvp }}</h2>
                <p class="-mt-2 text-muted">{{ t.rsvpLede }}</p>
                <RsvpForm :t="t" />
            </section>

            <section id="wishes" class="grid gap-6 border-t border-ink pt-6" aria-labelledby="minimal-wishes">
                <h2 id="minimal-wishes" :class="label">{{ t.wishesTitle }}</h2>
                <p class="-mt-2 text-muted">{{ t.wishesLede }}</p>
                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
            </section>

            <footer class="border-t border-line pt-6 text-sm text-muted">
                <span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template><template v-if="copy.closing"> · {{ copy.closing }}</template>
            </footer>
        </div>
    </div>
</template>

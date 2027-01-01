<script setup lang="ts">
import './theme.css';

import { Head } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted, ref } from 'vue';

import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { startGoldDust } from '@/invitation/goldDust';
import { revealOnScroll } from '@/invitation/revealOnScroll';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Gold: paper ground with a star lattice, an arched card under a hanging lamp, candles and drifting gold dust. */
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
    mapUrl,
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

const dust = ref<HTMLCanvasElement | null>(null);
const page = ref<HTMLElement | null>(null);
const wishes = ref<HTMLElement | null>(null);
const cleanups: Array<() => void> = [];

onMounted(() => {
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;

    if (dust.value) cleanups.push(startGoldDust(dust.value));
    if (page.value) cleanups.push(revealOnScroll(page.value));
});

onBeforeUnmount(() => cleanups.forEach((cleanup) => cleanup()));
</script>

<template>
    <Head>
        <!-- For the Naskh font pair; the default pair is loaded for every page. -->
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:wght@500;600&display=swap" />
    </Head>

    <div ref="page" class="invitation theme-gold">
        <canvas id="dust" ref="dust" aria-hidden="true"></canvas>

        <div class="wrap">
            <div class="topbar">
                <div class="lang" role="group" aria-label="Language">
                    <button type="button" data-l="ar" :aria-pressed="lang === 'ar'" @click="setLang('ar')">عربي</button>
                    <button type="button" data-l="en" :aria-pressed="lang === 'en'" @click="setLang('en')">EN</button>
                </div>
            </div>

            <header class="invite">
                <div class="lamp" aria-hidden="true">
                    <svg viewBox="0 0 120 150" class="lamp-svg">
                        <defs>
                            <linearGradient id="shade" x1="0" x2="0" y1="0" y2="1">
                                <stop offset="0" style="stop-color: color-mix(in srgb, var(--color-gold) 50%, white)" />
                                <stop offset="1" style="stop-color: var(--color-gold)" />
                            </linearGradient>
                        </defs>
                        <line x1="60" y1="0" x2="60" y2="58" style="stroke: var(--color-gold)" stroke-width="1.2" />
                        <circle cx="60" cy="60" r="3" style="fill: var(--color-gold)" />
                        <path d="M60 63 C52 66 50 72 48 76 L72 76 C70 72 68 66 60 63 Z" fill="url(#shade)" />
                        <path
                            d="M30 104 C32 88 44 78 60 76 C76 78 88 88 90 104 Z"
                            fill="url(#shade)"
                            style="stroke: color-mix(in srgb, var(--color-gold), black 15%)"
                            stroke-width=".8"
                        />
                        <path d="M30 104 Q60 112 90 104" fill="none" style="stroke: color-mix(in srgb, var(--color-gold), black 15%)" stroke-width="1" />
                        <g fill="#fffaf0" opacity=".85">
                            <path d="M60 82 l3 6 -3 6 -3 -6 z" />
                            <circle cx="45" cy="95" r="1.6" />
                            <circle cx="75" cy="95" r="1.6" />
                            <circle cx="52" cy="88" r="1.2" />
                            <circle cx="68" cy="88" r="1.2" />
                        </g>
                        <g style="stroke: var(--color-gold)" stroke-width=".8">
                            <line x1="36" y1="106" x2="36" y2="114" />
                            <line x1="48" y1="108" x2="48" y2="117" />
                            <line x1="60" y1="109" x2="60" y2="119" />
                            <line x1="72" y1="108" x2="72" y2="117" />
                            <line x1="84" y1="106" x2="84" y2="114" />
                        </g>
                        <g style="fill: var(--color-gold)">
                            <circle cx="36" cy="115" r="1.6" />
                            <circle cx="48" cy="118" r="1.6" />
                            <circle cx="60" cy="120" r="2" />
                            <circle cx="72" cy="118" r="1.6" />
                            <circle cx="84" cy="115" r="1.6" />
                        </g>
                        <ellipse cx="60" cy="106" rx="9" ry="3" fill="#fff4d6" class="bulb" />
                    </svg>
                    <div class="beam"></div>
                </div>

                <div class="basmala">بسم الله الرحمن الرحيم</div>
                <template v-if="verse">
                    <p class="verse" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="verse-en">{{ verse.translation }}</p>
                    <div class="verse-ref">{{ verse.reference }}</div>
                </template>

                <svg class="divider" viewBox="0 0 220 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1">
                    <path d="M0 12 H86" />
                    <path d="M134 12 H220" />
                    <path d="M110 2 L120 12 L110 22 L100 12 Z" />
                    <circle cx="110" cy="12" r="2.5" fill="currentColor" stroke="none" />
                    <circle cx="92" cy="12" r="2" />
                    <circle cx="128" cy="12" r="2" />
                </svg>

                <div v-if="families.first || families.second" class="families">
                    <span v-if="families.first">{{ families.first }}</span>
                    <span v-if="families.first && families.second" class="amp">{{ t.and }}</span>
                    <span v-if="families.second">{{ families.second }}</span>
                </div>
                <p v-if="copy.invite" class="invite-line">{{ copy.invite }}</p>
                <div v-if="copy.title" class="occasion">{{ copy.title }}</div>
                <h1 class="names disp">
                    <span id="groom"><span class="couple-name">{{ names.first }}</span></span>
                    <template v-if="names.second">
                        <span class="amp">{{ t.and }}</span>
                        <span id="bride"><span class="couple-name">{{ names.second }}</span></span>
                    </template>
                </h1>
                <p v-if="copy.blessing" class="dua">{{ copy.blessing }}</p>
                <div v-if="copy.closing" class="presence">
                    <span>{{ copy.closing }}</span>
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                        <path
                            fill="currentColor"
                            d="M12 21s-7.5-4.6-9.6-9.2C.9 8.4 3 4.5 6.7 4.5c2.1 0 3.6 1.2 4.3 2.4.7-1.2 2.2-2.4 4.3-2.4 3.7 0 5.8 3.9 4.3 7.3C19.5 16.4 12 21 12 21z"
                        />
                    </svg>
                </div>

                <div class="date-strip">
                    <span>{{ formatDate({ weekday: 'long' }) }}</span>
                    <span class="rule"></span>
                    <span class="big">{{ formatDate({ day: 'numeric' }) }}</span>
                    <span class="rule"></span>
                    <span>{{ formatDate({ month: 'long', year: 'numeric' }) }}</span>
                </div>

                <button v-if="hasMusic" type="button" class="music-pill" :aria-pressed="playing" @click="toggleMusic">
                    <span class="bars" aria-hidden="true"><i></i><i></i><i></i></span>
                    <span>{{ playing ? t.pauseMusic : t.playMusic }}</span>
                </button>

                <svg class="candles" viewBox="0 0 300 90" aria-hidden="true">
                    <g class="flames">
                        <path class="flame f1" d="M40 18 q-5 9 0 14 q5 -5 0 -14z" />
                        <path class="flame f2" d="M90 6 q-5 9 0 14 q5 -5 0 -14z" />
                        <path class="flame f3" d="M150 0 q-6 10 0 16 q6 -6 0 -16z" />
                        <path class="flame f2" d="M210 6 q-5 9 0 14 q5 -5 0 -14z" />
                        <path class="flame f1" d="M260 18 q-5 9 0 14 q5 -5 0 -14z" />
                    </g>
                    <g class="wax">
                        <rect x="35" y="34" width="10" height="56" rx="2" />
                        <rect x="85" y="22" width="10" height="68" rx="2" />
                        <rect x="144" y="18" width="12" height="72" rx="2" />
                        <rect x="205" y="22" width="10" height="68" rx="2" />
                        <rect x="255" y="34" width="10" height="56" rx="2" />
                    </g>
                    <g class="glow">
                        <circle cx="40" cy="26" r="12" />
                        <circle cx="90" cy="14" r="12" />
                        <circle cx="150" cy="9" r="14" />
                        <circle cx="210" cy="14" r="12" />
                        <circle cx="260" cy="26" r="12" />
                    </g>
                </svg>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="reveal mx-auto w-full max-w-xs" />

            <section class="reveal" :aria-labelledby="dayOver ? undefined : 'cd-title'">
                <h2 v-if="!dayOver" id="cd-title" class="cd-title">{{ t.countdownTitle }}</h2>
                <div v-if="remaining > 0" class="countdown">
                    <div class="unit">
                        <b>{{ countdown.days }}</b><span>{{ t.days }}</span>
                    </div>
                    <div class="unit">
                        <b>{{ countdown.hours }}</b><span>{{ t.hours }}</span>
                    </div>
                    <div class="unit">
                        <b>{{ countdown.minutes }}</b><span>{{ t.minutes }}</span>
                    </div>
                    <div class="unit">
                        <b :key="countdown.seconds" class="tick">{{ countdown.seconds }}</b><span>{{ t.seconds }}</span>
                    </div>
                </div>
                <p v-else class="cd-done disp">{{ celebration }}</p>
            </section>

            <section class="card reveal" aria-labelledby="det-title">
                <h2 id="det-title" class="disp">{{ t.detailsTitle }}</h2>
                <div class="events">
                    <div v-for="item in agenda" :key="item.key" class="event">
                        <h3 v-if="item.title">{{ item.title }}</h3>
                        <div class="when">{{ item.when }}</div>
                        <div v-if="item.place" class="place">{{ item.place }}</div>
                        <p v-if="item.address">{{ item.address }}</p>
                        <a v-if="item.map" :href="item.map" target="_blank" rel="noopener">
                            {{ t.directions }} {{ lang === 'ar' ? '←' : '→' }}
                        </a>
                    </div>
                </div>
                <div v-if="notes.length" class="notes">
                    <span v-for="note in notes" :key="note.label">
                        <strong>{{ note.label }}: </strong>{{ note.text }}
                    </span>
                </div>
                <div class="actions">
                    <a class="btn solid" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" class="card reveal" aria-labelledby="r-title">
                <h2 id="r-title" class="disp">{{ t.rsvp }}</h2>
                <p class="lede">{{ t.rsvpLede }}</p>

                <RsvpForm :t="t" />
            </section>

            <section id="wishes" ref="wishes" class="card reveal" aria-labelledby="w-title">
                <h2 id="w-title" class="disp">{{ t.wishesTitle }}</h2>
                <p class="lede">{{ t.wishesLede }}</p>

                <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />

                <ApprovedWishes
                    class="mt-6.5"
                    :approved-wishes="approved_wishes"
                    :t="t"
                    :locale="locale"
                    :time-zone="wedding.time_zone"
                />
            </section>

            <footer class="foot reveal">
                <div class="disp"><span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template></div>
                <div v-if="copy.closing">{{ copy.closing }}</div>
            </footer>
        </div>

        <nav class="dock" aria-label="Quick actions">
            <button type="button" id="nav-wish" @click="wishes?.scrollIntoView({ behavior: 'smooth', block: 'start' })">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path
                        d="M12 20s-7-4.3-9-8.6C1.6 8.2 3.6 4.8 7 4.8c2 0 3.4 1.1 5 2.9 1.6-1.8 3-2.9 5-2.9 3.4 0 5.4 3.4 4 6.6-2 4.3-9 8.6-9 8.6z"
                    />
                </svg>
                <span>{{ t.navWish }}</span>
            </button>
            <a :href="mapUrl" target="_blank" rel="noopener">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M12 21s-6.5-6-6.5-11a6.5 6.5 0 0 1 13 0c0 5-6.5 11-6.5 11z" />
                    <circle cx="12" cy="10" r="2.3" />
                </svg>
                <span>{{ t.navMap }}</span>
            </a>
            <button v-if="hasMusic" type="button" class="center" :aria-pressed="playing" @click="toggleMusic">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M9 18V6l10-2v12" />
                    <circle cx="6.5" cy="18" r="2.5" />
                    <circle cx="16.5" cy="16" r="2.5" />
                </svg>
                <span>{{ t.navMusic }}</span>
            </button>
            <a :href="calendarUrl" target="_blank" rel="noopener">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <rect x="4" y="5.5" width="16" height="14.5" rx="2" />
                    <path d="M4 10h16M8.5 3.5v4M15.5 3.5v4" />
                </svg>
                <span>{{ t.navCal }}</span>
            </a>
        </nav>
    </div>
</template>

<script setup lang="ts">
import './theme.css';


import ApprovedWishes from '@/components/ApprovedWishes.vue';
import InvitationPhoto from '@/components/InvitationPhoto.vue';
import RsvpForm from '@/components/RsvpForm.vue';
import WishForm from '@/components/WishForm.vue';
import { useInvitation } from '@/invitation/useInvitation';
import type { ThemeProps } from '@/types';

/* Art deco: a gold sunburst crowns a strictly symmetric column of stepped, double-ruled frames on black. */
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

const rays = Array.from({ length: 25 }, (_, index) => {
    const angle = Math.PI + (index * Math.PI) / 24;
    const outer = index % 2 ? 128 : 172;

    return {
        x1: 180 + 52 * Math.cos(angle),
        y1: 190 + 52 * Math.sin(angle),
        x2: 180 + outer * Math.cos(angle),
        y2: 190 + outer * Math.sin(angle),
        long: index % 2 === 0,
    };
});

const button =
    'cursor-pointer border border-gold px-5 py-2 text-xs tracking-[0.2em] uppercase rtl:text-sm rtl:tracking-normal focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const ruleOuter = 'art-deco-step bg-gold p-px';
const ruleGap = 'art-deco-step bg-paper p-[5px]';
const ruleInner = 'art-deco-step bg-gold p-px';
const panel = 'art-deco-step bg-card px-6 py-9 sm:px-10';
const heading = 'display text-center text-2xl tracking-[0.3em] text-gold uppercase rtl:text-3xl rtl:tracking-normal';
</script>

<template>
    <div class="theme-art-deco min-h-screen bg-paper text-ink">
        <div class="mx-auto grid max-w-xl gap-10 px-4 pt-5 pb-16">
            <nav class="flex items-center justify-between gap-3" aria-label="Language and music">
                <div class="inline-flex border border-gold" role="group" aria-label="Language">
                    <button type="button" class="cursor-pointer px-4 py-1.5 text-sm" :class="lang === 'ar' ? 'bg-gold text-paper' : 'text-gold'" :aria-pressed="lang === 'ar'" @click="setLang('ar')">
                        عربي
                    </button>
                    <button type="button" class="cursor-pointer border-s border-gold px-4 py-1.5 text-sm" :class="lang === 'en' ? 'bg-gold text-paper' : 'text-gold'" :aria-pressed="lang === 'en'" @click="setLang('en')">
                        EN
                    </button>
                </div>
                <button v-if="hasMusic" type="button" :class="[button, playing ? 'bg-gold text-paper' : 'text-gold']" :aria-pressed="playing" @click="toggleMusic">
                    {{ playing ? t.pauseMusic : t.playMusic }}
                </button>
            </nav>

            <header class="grid justify-items-center gap-6 text-center">
                <svg viewBox="0 0 360 200" class="w-full max-w-sm" aria-hidden="true">
                    <defs>
                        <linearGradient id="art-deco-metal" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2="200">
                            <stop offset="0" stop-color="#f7e7a1" />
                            <stop offset="0.45" stop-color="#d4af37" />
                            <stop offset="0.75" stop-color="#9c7a2b" />
                            <stop offset="1" stop-color="#f1d98a" />
                        </linearGradient>
                    </defs>
                    <g stroke="url(#art-deco-metal)" stroke-linecap="square">
                        <line
                            v-for="(ray, index) in rays"
                            :key="index"
                            class="art-deco-ray"
                            :x1="ray.x1"
                            :y1="ray.y1"
                            :x2="ray.x2"
                            :y2="ray.y2"
                            :stroke-width="ray.long ? 2.4 : 1.2"
                        />
                    </g>
                    <path d="M8 190a172 172 0 0 1 344 0" fill="none" stroke="url(#art-deco-metal)" stroke-width="1" />
                    <path d="M136 190a44 44 0 0 1 88 0Z" fill="url(#art-deco-metal)" />
                    <path d="M150 190a30 30 0 0 1 60 0" fill="none" stroke="#111" stroke-width="2" />
                    <path d="M0 194h360M60 199h240" stroke="url(#art-deco-metal)" stroke-width="1.5" />
                </svg>

                <p class="verse text-xl text-gold">بسم الله الرحمن الرحيم</p>
                <template v-if="verse">
                    <p class="verse max-w-[34ch] text-xl leading-loose" lang="ar" dir="rtl">{{ verse.arabic }}</p>
                    <p v-if="verse.translation" class="max-w-[44ch] text-sm text-muted">{{ verse.translation }}</p>
                    <p class="text-xs tracking-[0.2em] text-gold uppercase rtl:tracking-normal">{{ verse.reference }}</p>
                </template>

                <div :class="[ruleOuter, 'w-full']">
                    <div :class="ruleGap">
                        <div :class="ruleInner">
                            <div :class="[panel, 'grid justify-items-center gap-5']">
                                <p v-if="families.first || families.second" class="text-sm text-muted">
                                    {{ families.first }} <span v-if="families.first && families.second" class="text-gold">{{ t.and }}</span> {{ families.second }}
                                </p>
                                <p v-if="copy.invite" class="max-w-[36ch] leading-relaxed">{{ copy.invite }}</p>
                                <p v-if="copy.title" class="text-xs tracking-[0.35em] text-gold uppercase rtl:text-base rtl:tracking-normal">{{ copy.title }}</p>
                                <h1 class="display grid justify-items-center gap-3 text-[clamp(1.9rem,8vw,3.25rem)] leading-tight tracking-[0.22em] uppercase rtl:text-[clamp(2.5rem,11vw,4rem)] rtl:leading-[1.7] rtl:tracking-normal">
                                    <span class="art-deco-metal wrap-anywhere"><span class="couple-name">{{ names.first }}</span></span>
                                    <template v-if="names.second">
                                        <span class="flex w-full max-w-60 items-center gap-3 text-xl text-gold rtl:text-2xl">
                                            <span class="h-px flex-1 bg-gold-light"></span>
                                            <span class="art-deco-diamond grid size-9 place-content-center border border-gold">
                                                <span class="art-deco-undiamond">{{ t.and }}</span>
                                            </span>
                                            <span class="h-px flex-1 bg-gold-light"></span>
                                        </span>
                                        <span class="art-deco-metal wrap-anywhere"><span class="couple-name">{{ names.second }}</span></span>
                                    </template>
                                </h1>
                                <p v-if="copy.blessing" class="max-w-[38ch] text-muted">{{ copy.blessing }}</p>
                            </div>
                        </div>
                    </div>
                </div>

                <div class="grid w-full grid-cols-[1fr_auto_1fr] items-center gap-5 tabular-nums">
                    <p class="text-end text-sm tracking-[0.15em] uppercase rtl:text-base rtl:tracking-normal">{{ formatDate({ weekday: 'long' }) }}</p>
                    <p class="art-deco-diamond m-3 grid size-16 place-content-center border border-gold outline outline-1 outline-offset-4 outline-gold-light">
                        <span class="art-deco-undiamond display text-3xl text-gold">{{ formatDate({ day: 'numeric' }) }}</span>
                    </p>
                    <p class="text-start text-sm tracking-[0.15em] uppercase rtl:text-base rtl:tracking-normal">{{ formatDate({ month: 'long', year: 'numeric' }) }}</p>
                </div>
            </header>

            <InvitationPhoto :src="photo" :alt="names.joined" class="mx-auto w-full max-w-xs" />

            <svg viewBox="0 0 320 24" class="mx-auto w-full max-w-xs text-gold" aria-hidden="true">
                <path d="M0 12h128M192 12h128M40 7h88M192 7h88M40 17h88M192 17h88" stroke="currentColor" stroke-width="1" />
                <path d="M160 1l11 11-11 11-11-11Z" fill="currentColor" />
                <path d="M138 12l5-5 5 5-5 5ZM172 12l5-5 5 5-5 5Z" fill="currentColor" />
            </svg>

            <section :aria-labelledby="dayOver ? undefined : 'art-deco-countdown'" class="grid gap-5">
                <h2 v-if="!dayOver" id="art-deco-countdown" :class="heading">{{ t.countdownTitle }}</h2>
                <dl v-if="remaining > 0" class="grid grid-cols-4 gap-2 sm:gap-3">
                    <div v-for="(value, unit) in countdown" :key="unit" class="art-deco-octagon bg-gold p-px">
                        <div class="art-deco-octagon grid aspect-square place-content-center bg-card text-center">
                            <dd class="display text-2xl text-gold tabular-nums sm:text-4xl">{{ value }}</dd>
                            <dt class="text-[10px] tracking-[0.2em] text-muted uppercase sm:text-xs rtl:text-xs rtl:tracking-normal">{{ t[unit] }}</dt>
                        </div>
                    </div>
                </dl>
                <p v-else class="display text-center text-2xl leading-relaxed text-gold">{{ celebration }}</p>
            </section>

            <section :class="ruleOuter" aria-labelledby="art-deco-details">
                <div :class="ruleGap">
                    <div :class="ruleInner">
                        <div :class="panel">
                            <h2 id="art-deco-details" :class="heading">{{ t.detailsTitle }}</h2>
                            <div v-for="item in agenda" :key="item.key" class="mt-7 grid justify-items-center gap-1.5 text-center">
                                <span class="art-deco-diamond mb-2 size-2 bg-gold" aria-hidden="true"></span>
                                <h3 v-if="item.title" class="text-xs tracking-[0.3em] text-gold uppercase rtl:text-base rtl:tracking-normal">{{ item.title }}</h3>
                                <p class="display text-2xl tabular-nums">{{ item.when }}</p>
                                <p v-if="item.place" class="text-lg">{{ item.place }}</p>
                                <p v-if="item.address" class="text-sm text-muted">{{ item.address }}</p>
                                <a v-if="item.map" class="mt-1 text-sm text-gold underline underline-offset-4" :href="item.map" target="_blank" rel="noopener">{{ t.directions }}</a>
                            </div>
                            <dl v-if="notes.length" class="mt-8 grid gap-3 border-y border-line py-5 text-center">
                                <div v-for="note in notes" :key="note.label">
                                    <dt class="text-xs tracking-[0.3em] text-gold uppercase rtl:text-sm rtl:tracking-normal">{{ note.label }}</dt>
                                    <dd class="mt-1">{{ note.text }}</dd>
                                </div>
                            </dl>
                            <div v-if="calendarUrl" class="mt-8 flex justify-center">
                                <a :class="[button, 'bg-gold text-paper']" :href="calendarUrl" target="_blank" rel="noopener">{{ t.addCal }}</a>
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            <section v-if="rsvpsOpen" id="rsvp" :class="ruleOuter" aria-labelledby="art-deco-rsvp">
                <div :class="ruleGap">
                    <div :class="ruleInner">
                        <div :class="[panel, 'grid gap-7']">
                            <div>
                                <h2 id="art-deco-rsvp" :class="heading">{{ t.rsvp }}</h2>
                                <p class="mx-auto mt-3 max-w-[46ch] text-center text-muted">{{ t.rsvpLede }}</p>
                            </div>
                            <RsvpForm :t="t" />
                        </div>
                    </div>
                </div>
            </section>

            <section id="wishes" :class="ruleOuter" aria-labelledby="art-deco-wishes">
                <div :class="ruleGap">
                    <div :class="ruleInner">
                        <div :class="[panel, 'grid gap-7']">
                            <div>
                                <h2 id="art-deco-wishes" :class="heading">{{ t.wishesTitle }}</h2>
                                <p class="mx-auto mt-3 max-w-[46ch] text-center text-muted">{{ t.wishesLede }}</p>
                            </div>
                            <WishForm :own-wish="own_wish" :t="t" @recording="quietMusic" />
                            <ApprovedWishes :approved-wishes="approved_wishes" :t="t" :locale="locale" :time-zone="wedding.time_zone" />
                        </div>
                    </div>
                </div>
            </section>

            <footer class="grid justify-items-center gap-3 text-center text-sm text-muted">
                <svg viewBox="0 0 120 40" class="w-24 text-gold" aria-hidden="true">
                    <path d="M60 2 60 38M60 38 20 2M60 38 100 2M60 38 40 2M60 38 80 2M4 38h112" fill="none" stroke="currentColor" stroke-width="1" />
                </svg>
                <p class="display text-2xl tracking-[0.2em] text-gold uppercase rtl:text-3xl rtl:leading-relaxed rtl:tracking-normal">
                    <span class="couple-name">{{ names.first }}</span> <template v-if="names.second">{{ t.and }} <span class="couple-name">{{ names.second }}</span></template>
                </p>
                <p v-if="copy.closing">{{ copy.closing }}</p>
            </footer>
        </div>
    </div>
</template>

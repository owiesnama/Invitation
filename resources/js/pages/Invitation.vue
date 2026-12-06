<script setup lang="ts">
import { Head, router, useForm } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref, watchEffect } from 'vue';

import WishMedia from '@/components/WishMedia.vue';
import WishMediaPicker from '@/components/WishMediaPicker.vue';
import { startGoldDust } from '@/invitation/goldDust';
import { createMusic } from '@/invitation/music';
import { translations } from '@/invitation/translations';
import type { ApprovedWish, ChosenMedia, Lang, OwnWish, Wedding } from '@/types';

const props = defineProps<{
    wedding: Wedding;
    approved_wishes: ApprovedWish[];
    own_wish: OwnWish | null;
}>();

/* ---------------- Language ---------------- */
const lang = ref<Lang>('ar');
const t = computed(() => translations[lang.value]);
const locale = computed(() => (lang.value === 'ar' ? 'ar-SD-u-ca-gregory' : 'en-GB'));

function setLang(next: Lang) {
    lang.value = next;
    try {
        localStorage.setItem('wedding-lang', next);
    } catch {
        // The choice just won't be remembered.
    }
}

watchEffect(() => {
    document.documentElement.lang = lang.value;
    document.documentElement.dir = lang.value === 'ar' ? 'rtl' : 'ltr';
});

/* ---------------- Dates ---------------- */
const target = computed(() => new Date(props.wedding.date));

function formatDate(options: Intl.DateTimeFormatOptions) {
    return new Intl.DateTimeFormat(locale.value, { timeZone: props.wedding.time_zone, ...options }).format(target.value);
}

function formatTime(clock: string) {
    const [hours, minutes] = clock.split(':').map(Number);

    return new Intl.DateTimeFormat(locale.value, {
        hour: 'numeric',
        minute: '2-digit',
        hour12: true,
        timeZone: 'UTC',
    }).format(new Date(Date.UTC(2000, 0, 1, hours, minutes)));
}

const couple = computed(() => ({
    groom: props.wedding.groom[lang.value],
    bride: props.wedding.bride[lang.value],
}));

const events = computed(() =>
    props.wedding.events.map((event) => ({
        key: event.kind,
        title: t.value[event.kind],
        when: `${formatTime(event.start)} – ${formatTime(event.end)}`,
        place: event.place[lang.value],
        address: event.address[lang.value],
        map: event.map,
    })),
);

const notes = computed(() =>
    [
        { label: t.value.dress, value: props.wedding.dress_code },
        { label: t.value.rsvp, value: props.wedding.rsvp_by },
    ].flatMap((note) => (note.value ? [{ label: note.label, text: note.value[lang.value] }] : [])),
);

const mapUrl = computed(() => props.wedding.events[0]?.map);

const calendarUrl = computed(() => {
    const first = props.wedding.events[0];
    const last = props.wedding.events[props.wedding.events.length - 1];
    if (!first || !last) return undefined;

    const day = props.wedding.date.slice(0, 10);
    const offset = props.wedding.date.slice(19);
    const stamp = (clock: string) => new Date(`${day}T${clock}:00${offset}`).toISOString().replace(/[-:]|\.\d{3}/g, '');
    const params = new URLSearchParams({
        action: 'TEMPLATE',
        text: t.value.calTitle(couple.value.groom, couple.value.bride),
        dates: `${stamp(first.start)}/${stamp(last.end)}`,
        location: `${first.place[lang.value]}, ${first.address[lang.value]}`,
        details: `${t.value.invite} ${couple.value.groom} ${t.value.and} ${couple.value.bride}`,
    });

    return `https://calendar.google.com/calendar/render?${params.toString()}`;
});

/* ---------------- Countdown ---------------- */
const now = ref(Date.now());
const remaining = computed(() => Math.floor((target.value.getTime() - now.value) / 1000));
const countdown = computed(() => {
    const seconds = Math.max(0, remaining.value);
    const format = new Intl.NumberFormat(lang.value === 'ar' ? 'ar-SD' : 'en-GB', {
        minimumIntegerDigits: 2,
        useGrouping: false,
    });

    return {
        days: format.format(Math.floor(seconds / 86400)),
        hours: format.format(Math.floor(seconds / 3600) % 24),
        minutes: format.format(Math.floor(seconds / 60) % 60),
        seconds: format.format(seconds % 60),
    };
});

/* ---------------- Wishes ---------------- */
const form = useForm({
    name: props.own_wish?.name ?? '',
    message: props.own_wish?.message ?? '',
    wish: null,
    media: null,
    message_is_public: props.own_wish?.message_is_public ?? true,
    media_is_public: props.own_wish?.media_is_public ?? true,
});

const chosenMedia = ref<ChosenMedia | null>(null);

type Feedback = 'none' | 'incomplete' | 'sent' | 'updated' | 'expired' | 'failed';
const feedback = ref<Feedback>('none');

const approvedWishDate = computed(
    () => new Intl.DateTimeFormat(locale.value, { day: 'numeric', month: 'short', timeZone: props.wedding.time_zone }),
);

const formFeedback = computed(() => {
    if (form.processing && form.progress) return `${t.value.uploading} ${form.progress.percentage}%`;
    if (form.processing) return t.value.sending;
    if (form.errors.media === 'too_large') return t.value.mediaTooLarge;
    if (form.errors.media === 'unsupported') return t.value.mediaUnsupported;
    if (form.errors.wish === 'throttled') return t.value.tooMany;
    if (form.errors.wish === 'already_sent') return t.value.alreadySent;
    if (form.errors.wish === 'not_editable') return t.value.notEditable;
    if (form.hasErrors || feedback.value === 'incomplete') return t.value.needBoth;
    const saved = feedback.value === 'sent' || feedback.value === 'updated';
    if (saved && props.own_wish && !props.own_wish.message_is_public) return t.value.savedPrivately;
    if (feedback.value === 'sent') return t.value.sent;
    if (feedback.value === 'updated') return t.value.updated;
    if (feedback.value === 'expired') return t.value.expired;
    if (feedback.value === 'failed') return t.value.failed;

    return '';
});

const ownWishStatus = computed(() => {
    if (!props.own_wish) return '';
    if (!props.own_wish.message_is_public) return t.value.ownWishPrivate;
    if (props.own_wish.status === 'approved') return t.value.ownWishApproved;
    if (props.own_wish.status === 'rejected') return t.value.ownWishRejected;

    return t.value.ownWishPending;
});

const ownMediaStatus = computed(() => {
    const status = props.own_wish?.media?.status;
    if (!props.own_wish?.media_is_public) return t.value.ownMediaPrivate;
    if (status === 'approved') return t.value.ownMediaApproved;
    if (status === 'rejected') return t.value.ownMediaRejected;

    return t.value.ownMediaPending;
});

function removeOwnMedia() {
    router.delete('/wishes/mine/media', { preserveScroll: true, preserveState: true });
}

function submitWish() {
    form.clearErrors();
    if (!form.name.trim() || !form.message.trim()) {
        feedback.value = 'incomplete';
        return;
    }

    feedback.value = 'none';
    form.transform((wish) => ({
        name: wish.name.trim(),
        message: wish.message.trim(),
        message_is_public: wish.message_is_public,
        media_is_public: wish.media_is_public,
        ...(chosenMedia.value && { media_kind: chosenMedia.value.kind, media: chosenMedia.value.file }),
    }));

    if (props.own_wish) saveChanges();
    else sendWish();
}

function sendWish() {
    form.post('/wishes', confirmedByServer);
}

function saveChanges() {
    form.patch('/wishes/mine', confirmedByServer);
}

const confirmedByServer = {
    preserveScroll: true,
    preserveState: true,
    // Only the server's own confirmation counts: an expired form also redirects back without errors...
    onSuccess: (page: { flash?: Record<string, unknown>; props: Record<string, unknown> }) => {
        if (page.flash?.wish === 'sent') feedback.value = 'sent';
        else if (page.flash?.wish === 'updated') feedback.value = 'updated';
        else if (page.props.status === 'expired') feedback.value = 'expired';

        // Once saved, the wish shows the stored copy; an unsaved choice stays in the form to try again.
        if (feedback.value === 'sent' || feedback.value === 'updated') chosenMedia.value = null;
    },
    onFinish: () => {
        if (feedback.value === 'none' && !form.hasErrors) feedback.value = 'failed';
    },
};

/* ---------------- Music, gold dust, scroll reveals ---------------- */
const music = createMusic();
const playing = ref(false);
const dust = ref<HTMLCanvasElement | null>(null);
const page = ref<HTMLElement | null>(null);
const wishes = ref<HTMLElement | null>(null);

function quietForRecording() {
    if (playing.value) {
        music.pause();
        playing.value = false;
    }
}

async function toggleMusic() {
    if (playing.value) {
        music.pause();
        playing.value = false;
    } else {
        playing.value = await music.play();
    }
}

function pauseWhenHidden() {
    if (document.hidden && playing.value) {
        music.pause();
        playing.value = false;
    }
}

function revealOnScroll(root: HTMLElement): () => void {
    if (!('IntersectionObserver' in window)) return () => {};

    const observer = new IntersectionObserver(
        (entries) => {
            for (const entry of entries) {
                if (!entry.isIntersecting) continue;
                entry.target.classList.remove('pre');
                observer.unobserve(entry.target);
            }
        },
        { threshold: 0.12 },
    );

    root.querySelectorAll('.reveal').forEach((element) => {
        if (element.getBoundingClientRect().top > window.innerHeight * 0.9) {
            element.classList.add('pre');
            observer.observe(element);
        }
    });

    return () => observer.disconnect();
}

const cleanups: Array<() => void> = [];

onMounted(() => {
    try {
        const saved = localStorage.getItem('wedding-lang');
        if (saved === 'ar' || saved === 'en') lang.value = saved;
    } catch {
        // Arabic stays the default.
    }

    const timer = setInterval(() => (now.value = Date.now()), 1000);
    cleanups.push(() => clearInterval(timer));

    document.addEventListener('visibilitychange', pauseWhenHidden);
    cleanups.push(() => document.removeEventListener('visibilitychange', pauseWhenHidden));

    if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
        if (dust.value) cleanups.push(startGoldDust(dust.value));
        if (page.value) cleanups.push(revealOnScroll(page.value));
    }
});

onBeforeUnmount(() => {
    cleanups.forEach((cleanup) => cleanup());
    music.dispose();
});
</script>

<template>
    <Head>
        <title>دعوة زفاف أويس وإسراء · Owies &amp; Israa's Wedding</title>
    </Head>

    <div ref="page" class="invitation">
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
                                <stop offset="0" stop-color="#e6cf98" />
                                <stop offset="1" stop-color="#a9853a" />
                            </linearGradient>
                        </defs>
                        <line x1="60" y1="0" x2="60" y2="58" stroke="#a9853a" stroke-width="1.2" />
                        <circle cx="60" cy="60" r="3" fill="#a9853a" />
                        <path d="M60 63 C52 66 50 72 48 76 L72 76 C70 72 68 66 60 63 Z" fill="url(#shade)" />
                        <path
                            d="M30 104 C32 88 44 78 60 76 C76 78 88 88 90 104 Z"
                            fill="url(#shade)"
                            stroke="#8f6f2c"
                            stroke-width=".8"
                        />
                        <path d="M30 104 Q60 112 90 104" fill="none" stroke="#8f6f2c" stroke-width="1" />
                        <g fill="#fffaf0" opacity=".85">
                            <path d="M60 82 l3 6 -3 6 -3 -6 z" />
                            <circle cx="45" cy="95" r="1.6" />
                            <circle cx="75" cy="95" r="1.6" />
                            <circle cx="52" cy="88" r="1.2" />
                            <circle cx="68" cy="88" r="1.2" />
                        </g>
                        <g stroke="#a9853a" stroke-width=".8">
                            <line x1="36" y1="106" x2="36" y2="114" />
                            <line x1="48" y1="108" x2="48" y2="117" />
                            <line x1="60" y1="109" x2="60" y2="119" />
                            <line x1="72" y1="108" x2="72" y2="117" />
                            <line x1="84" y1="106" x2="84" y2="114" />
                        </g>
                        <g fill="#a9853a">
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
                <p class="verse" lang="ar" dir="rtl">
                    ﴿وَمِنْ آيَاتِهِ أَنْ خَلَقَ لَكُم مِّنْ أَنْفُسِكُمْ أَزْوَاجًا لِّتَسْكُنُوا إِلَيْهَا وَجَعَلَ بَيْنَكُم مَّوَدَّةً
                    وَرَحْمَةً﴾
                </p>
                <p v-if="t.verseEn" class="verse-en">{{ t.verseEn }}</p>
                <div class="verse-ref">{{ t.verseRef }}</div>

                <svg class="divider" viewBox="0 0 220 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1">
                    <path d="M0 12 H86" />
                    <path d="M134 12 H220" />
                    <path d="M110 2 L120 12 L110 22 L100 12 Z" />
                    <circle cx="110" cy="12" r="2.5" fill="currentColor" stroke="none" />
                    <circle cx="92" cy="12" r="2" />
                    <circle cx="128" cy="12" r="2" />
                </svg>

                <div class="families">
                    <span>{{ wedding.groom_family[lang] }}</span>
                    <span class="amp">{{ t.and }}</span>
                    <span>{{ wedding.bride_family[lang] }}</span>
                </div>
                <p class="invite-line">{{ t.invite }}</p>
                <div v-if="t.occasion" class="occasion">{{ t.occasion }}</div>
                <h1 class="names disp">
                    <span id="groom">{{ couple.groom }}</span>
                    <span class="amp">{{ t.and }}</span>
                    <span id="bride">{{ couple.bride }}</span>
                </h1>
                <p class="dua">{{ t.dua }}</p>
                <div class="presence">
                    <span>{{ t.presence }}</span>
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

                <button type="button" class="music-pill" :aria-pressed="playing" @click="toggleMusic">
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

            <section class="reveal" aria-labelledby="cd-title">
                <h2 id="cd-title" class="cd-title">{{ t.countdownTitle }}</h2>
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
                <p v-else class="cd-done disp">{{ t.married }}</p>
            </section>

            <section class="card reveal" aria-labelledby="det-title">
                <h2 id="det-title" class="disp">{{ t.detailsTitle }}</h2>
                <div class="events">
                    <div v-for="event in events" :key="event.key" class="event">
                        <h3>{{ event.title }}</h3>
                        <div class="when">{{ event.when }}</div>
                        <div class="place">{{ event.place }}</div>
                        <p>{{ event.address }}</p>
                        <a :href="event.map" target="_blank" rel="noopener">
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

            <section id="wishes" ref="wishes" class="card reveal" aria-labelledby="w-title">
                <h2 id="w-title" class="disp">{{ t.wishesTitle }}</h2>
                <p class="lede">{{ t.wishesLede }}</p>

                <form novalidate @submit.prevent="submitWish">
                    <label for="w-name">
                        <span>{{ t.yourName }}</span>
                        <input id="w-name" v-model="form.name" name="name" maxlength="60" autocomplete="name" required />
                    </label>
                    <label for="w-msg">
                        <span>{{ t.yourWish }}</span>
                        <textarea id="w-msg" v-model="form.message" name="message" maxlength="600" required></textarea>
                    </label>
                    <span class="count">{{ form.message.length }} / 600</span>
                    <label class="flex! cursor-pointer items-center gap-2 text-sm! text-ink!">
                        <input v-model="form.message_is_public" type="checkbox" class="size-4 w-4! flex-none accent-gold" />
                        {{ t.showMessage }}
                    </label>

                    <div v-if="own_wish?.media && !chosenMedia" class="grid gap-2" data-testid="own-media">
                        <WishMedia :kind="own_wish.media.kind" :url="own_wish.media.url" :label="t.yourMedia" />
                        <div class="flex flex-wrap items-center justify-between gap-2 text-[13px] text-muted">
                            <span>{{ ownMediaStatus }}</span>
                            <button
                                type="button"
                                class="cursor-pointer underline underline-offset-2"
                                :disabled="form.processing"
                                @click="removeOwnMedia"
                            >
                                {{ t.removeMedia }}
                            </button>
                        </div>
                    </div>
                    <WishMediaPicker
                        v-model="chosenMedia"
                        :t="t"
                        :disabled="form.processing"
                        @recording="quietForRecording"
                    />

                    <label
                        v-if="chosenMedia || own_wish?.media"
                        class="flex! cursor-pointer items-center gap-2 text-sm! text-ink!"
                    >
                        <input v-model="form.media_is_public" type="checkbox" class="size-4 w-4! flex-none accent-gold" />
                        {{ t.showMedia }}
                    </label>
                    <p class="m-0 text-[13px] text-muted">{{ t.privateHint }}</p>

                    <div class="form-row justify-end!">
                        <button class="btn solid" type="submit" :disabled="form.processing">
                            {{ own_wish ? t.saveChanges : t.send }}
                        </button>
                    </div>
                    <p class="status" role="status">{{ formFeedback }}</p>
                    <p
                        v-if="own_wish"
                        class="own-wish"
                        :class="{ approved: own_wish.message_is_public && own_wish.status === 'approved' }"
                    >
                        {{ ownWishStatus }}
                    </p>
                </form>

                <div class="approved-wishes" aria-live="polite">
                    <div v-if="!approved_wishes.length" class="empty">{{ t.empty }}</div>
                    <article v-for="(wish, index) in approved_wishes" :key="index" class="wish">
                        <p v-if="wish.message">{{ wish.message }}</p>
                        <WishMedia
                            v-if="wish.media"
                            :kind="wish.media.kind"
                            :url="wish.media.url"
                            :label="t.mediaFrom(wish.name)"
                        />
                        <footer>
                            <span>— <b>{{ wish.name }}</b></span>
                            <span>{{ approvedWishDate.format(new Date(wish.created_at)) }}</span>
                        </footer>
                    </article>
                </div>
            </section>

            <footer class="foot reveal">
                <div class="disp">{{ couple.groom }} {{ t.and }} {{ couple.bride }}</div>
                <div>{{ t.presence }}</div>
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
            <button type="button" class="center" :aria-pressed="playing" @click="toggleMusic">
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

import { computed, inject, onBeforeUnmount, onMounted, ref, toRef, watch, watchEffect } from 'vue';

import { createMusic, pieceFor } from '@/invitation/music';
import { RSVPS_OPEN, START_LANG } from '@/invitation/preview';
import { wordsFor } from '@/invitation/translations';
import { joinedNames, verseFor } from '@/occasions';
import type { Lang, ThemeProps } from '@/types';

/* Everything a theme needs to present the invitation: language, dates, the countdown and the music.
   Themes differ in how they look, never in what they know. */
export function useInvitation(props: ThemeProps) {
    const wedding = toRef(props, 'wedding');

    /* ---------------- Language ---------------- */
    /* A demo opens in its address's language and leaves the choice a guest made on a real invitation alone. */
    const startLang = inject(START_LANG, null);
    const remembers = startLang === null;
    const lang = ref<Lang>(startLang ?? 'ar');
    const t = computed(() => wordsFor(props.occasion, lang.value));
    const verse = computed(() => verseFor(props.occasion, lang.value));
    const locale = computed(() => (lang.value === 'ar' ? 'ar-SD-u-ca-gregory' : 'en-GB'));

    function setLang(next: Lang) {
        lang.value = next;
        if (!remembers) return;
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
    const target = computed(() => {
        const { day, time_zone, agenda } = wedding.value;

        return zonedInstant(day, agenda[0]?.start || '00:00', time_zone);
    });

    function formatDate(options: Intl.DateTimeFormatOptions) {
        if (Number.isNaN(target.value.getTime())) return '';

        return new Intl.DateTimeFormat(locale.value, { timeZone: wedding.value.time_zone, ...options }).format(target.value);
    }

    function formatTime(clock: string | null) {
        const parsed = parseClock(clock);
        if (!parsed) return '';

        const [hours, minutes] = parsed;

        return new Intl.DateTimeFormat(locale.value, {
            hour: 'numeric',
            minute: '2-digit',
            hour12: true,
            timeZone: 'UTC',
        }).format(new Date(Date.UTC(2000, 0, 1, hours, minutes)));
    }

    /** Whom the invitation is for: a couple's two names, or one, with no `second`. */
    const names = computed(() => {
        const { groom, bride, honoree } = wedding.value;

        return {
            first: (honoree ?? groom)?.[lang.value] ?? '',
            second: honoree ? undefined : bride?.[lang.value],
            joined: joinedNames(wedding.value)[lang.value],
        };
    });

    /** Their families, or the one family or host. Either may be blank, so write `t.and` only between two. */
    const families = computed(() => {
        const { honoree, honoree_family, groom_family, bride_family } = wedding.value;

        return honoree
            ? { first: honoree_family?.[lang.value], second: null }
            : { first: groom_family[lang.value], second: bride_family[lang.value] };
    });

    /** The couple's own wording in the current language. Any of it may be blank, so show each only when it is set. */
    const copy = computed(() => ({
        title: wedding.value.title[lang.value],
        invite: wedding.value.invite[lang.value],
        blessing: wedding.value.blessing[lang.value],
        closing: wedding.value.closing[lang.value],
    }));

    const agenda = computed(() =>
        wedding.value.agenda.map((item, index) => ({
            key: index,
            title: item.title[lang.value],
            when: [formatTime(item.start), formatTime(item.end)].filter(Boolean).join(' – '),
            place: item.place[lang.value],
            address: item.address[lang.value],
            map: item.map || undefined,
        })),
    );

    const notes = computed(() =>
        [
            { label: t.value.dress, text: wedding.value.dress_code[lang.value] },
            { label: t.value.rsvp, text: wedding.value.rsvp_by[lang.value] },
        ].filter((note) => note.text),
    );

    /* Whether the theme shows its RSVP section: once the couple take answers, until the day ends. Once shown it stays
       for the page's life, so a guest whose answer is refused as closed reads why rather than losing the section. */
    const rsvpsOpenNow = inject(RSVPS_OPEN, ref(false));
    const rsvpsOpen = ref(rsvpsOpenNow.value);
    watch(rsvpsOpenNow, (open) => {
        if (open) rsvpsOpen.value = true;
    });

    const mapUrl = computed(() => wedding.value.agenda.find((item) => item.map)?.map ?? undefined);

    const calendarUrl = computed(() => {
        const { day, time_zone, agenda } = wedding.value;
        const first = agenda[0];
        const last = agenda[agenda.length - 1];
        if (!first || !last) return undefined;

        const starts = zonedInstant(day, first.start, time_zone);
        let ends = zonedInstant(day, last.end || last.start, time_zone);
        if (ends <= starts) ends = new Date(ends.getTime() + (last.end ? 24 : 1) * 3600_000);
        if (Number.isNaN(starts.getTime()) || Number.isNaN(ends.getTime())) return undefined;

        const stamp = (at: Date) => at.toISOString().replace(/[-:]|\.\d{3}/g, '');
        const place = agenda.find((item) => item.place[lang.value]);
        const params = new URLSearchParams({
            action: 'TEMPLATE',
            text: t.value.calTitle(names.value.joined),
            dates: `${stamp(starts)}/${stamp(ends)}`,
            location: place ? [place.place[lang.value], place.address[lang.value]].filter(Boolean).join(', ') : '',
            details: `${copy.value.invite ?? ''} ${names.value.joined}`.trim(),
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

    /* From the day after the wedding, where it takes place, the countdown's place says it took place, without the
       heading that counted down to it. */
    const dayOver = computed(() => {
        const { day, time_zone } = wedding.value;
        const [year, month, date] = day.split('-').map(Number);
        const dayAfter = new Date(Date.UTC(year, month - 1, date + 1));
        if (Number.isNaN(dayAfter.getTime())) return false;
        const next = dayAfter.toISOString().slice(0, 10);

        return now.value >= zonedInstant(next, '00:00', time_zone).getTime();
    });
    const celebration = computed(() => (dayOver.value ? t.value.celebrated : t.value.married));

    /* ---------------- Music ---------------- */
    /* Nothing plays until a guest asks, and an invitation without music shows no button for it. */
    const piece = computed(() => pieceFor(props.music));
    const hasMusic = computed(() => piece.value !== null);
    const music = piece.value ? createMusic(piece.value) : null;
    const playing = ref(false);

    async function toggleMusic() {
        if (playing.value) {
            music?.pause();
            playing.value = false;
        } else if (music) {
            playing.value = await music.play();
        }
    }

    function quietMusic() {
        if (playing.value) {
            music?.pause();
            playing.value = false;
        }
    }

    function quietWhenHidden() {
        if (document.hidden) quietMusic();
    }

    let clock: ReturnType<typeof setInterval> | undefined;

    onMounted(() => {
        if (remembers) {
            try {
                const saved = localStorage.getItem('wedding-lang');
                if (saved === 'ar' || saved === 'en') lang.value = saved;
            } catch {
                // Arabic stays the default.
            }
        }

        clock = setInterval(() => (now.value = Date.now()), 1000);
        document.addEventListener('visibilitychange', quietWhenHidden);
    });

    onBeforeUnmount(() => {
        clearInterval(clock);
        document.removeEventListener('visibilitychange', quietWhenHidden);
        music?.dispose();
    });

    return {
        lang,
        setLang,
        t,
        verse,
        locale,
        formatDate,
        names,
        families,
        copy,
        agenda,
        notes,
        rsvpsOpen,
        mapUrl,
        calendarUrl,
        remaining,
        countdown,
        dayOver,
        celebration,
        hasMusic,
        playing,
        toggleMusic,
        quietMusic,
    };
}

export type Invitation = ReturnType<typeof useInvitation>;

/** The moment a wall clock in `timeZone` shows `clock` on `day`. */
function zonedInstant(day: string, clock: string, timeZone: string): Date {
    const [year, month, date] = day.split('-').map(Number);
    const [hours, minutes] = parseClock(clock) ?? [0, 0];
    const wallClock = Date.UTC(year, month - 1, date, hours, minutes);
    if (Number.isNaN(wallClock)) return new Date(NaN);

    const offsetAt = (instant: number) => {
        const parts = new Intl.DateTimeFormat('en-US', {
            timeZone,
            hourCycle: 'h23',
            year: 'numeric',
            month: 'numeric',
            day: 'numeric',
            hour: 'numeric',
            minute: 'numeric',
        }).formatToParts(instant);
        const part = (type: Intl.DateTimeFormatPartTypes) => Number(parts.find((p) => p.type === type)?.value);

        return Date.UTC(part('year'), part('month') - 1, part('day'), part('hour'), part('minute')) - instant;
    };

    // Asking twice settles the offset on days the clocks change...
    const guess = wallClock - offsetAt(wallClock);

    return new Date(wallClock - offsetAt(guess));
}

/** Hours and minutes from "HH:MM", or nothing while the couple are still typing it. */
function parseClock(clock: string | null): [number, number] | undefined {
    const match = /^(\d{1,2}):(\d{2})/.exec(clock ?? '');

    return match ? [Number(match[1]), Number(match[2])] : undefined;
}

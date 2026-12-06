import { computed, onBeforeUnmount, onMounted, ref, watchEffect } from 'vue';
import type { Ref } from 'vue';

import { createMusic } from '@/invitation/music';
import { translations } from '@/invitation/translations';
import type { Lang, Wedding } from '@/types';

/* Everything a theme needs to present the invitation: language, dates, the countdown and the music.
   Themes differ in how they look, never in what they know. */
export function useInvitation(wedding: Ref<Wedding>) {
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
    const target = computed(() => new Date(wedding.value.date));

    function formatDate(options: Intl.DateTimeFormatOptions) {
        return new Intl.DateTimeFormat(locale.value, { timeZone: wedding.value.time_zone, ...options }).format(target.value);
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
        groom: wedding.value.groom[lang.value],
        bride: wedding.value.bride[lang.value],
    }));

    const events = computed(() =>
        wedding.value.events.map((event) => ({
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
            { label: t.value.dress, value: wedding.value.dress_code },
            { label: t.value.rsvp, value: wedding.value.rsvp_by },
        ].flatMap((note) => (note.value ? [{ label: note.label, text: note.value[lang.value] }] : [])),
    );

    const mapUrl = computed(() => wedding.value.events[0]?.map);

    const calendarUrl = computed(() => {
        const first = wedding.value.events[0];
        const last = wedding.value.events[wedding.value.events.length - 1];
        if (!first || !last) return undefined;

        const day = wedding.value.date.slice(0, 10);
        const offset = wedding.value.date.slice(19);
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

    /* ---------------- Music ---------------- */
    const music = createMusic();
    const playing = ref(false);

    async function toggleMusic() {
        if (playing.value) {
            music.pause();
            playing.value = false;
        } else {
            playing.value = await music.play();
        }
    }

    function quietMusic() {
        if (playing.value) {
            music.pause();
            playing.value = false;
        }
    }

    function quietWhenHidden() {
        if (document.hidden) quietMusic();
    }

    let clock: ReturnType<typeof setInterval> | undefined;

    onMounted(() => {
        try {
            const saved = localStorage.getItem('wedding-lang');
            if (saved === 'ar' || saved === 'en') lang.value = saved;
        } catch {
            // Arabic stays the default.
        }

        clock = setInterval(() => (now.value = Date.now()), 1000);
        document.addEventListener('visibilitychange', quietWhenHidden);
    });

    onBeforeUnmount(() => {
        clearInterval(clock);
        document.removeEventListener('visibilitychange', quietWhenHidden);
        music.dispose();
    });

    return {
        lang,
        setLang,
        t,
        locale,
        formatDate,
        couple,
        events,
        notes,
        mapUrl,
        calendarUrl,
        remaining,
        countdown,
        playing,
        toggleMusic,
        quietMusic,
    };
}

export type Invitation = ReturnType<typeof useInvitation>;

import { occasions } from '@/occasions';
import type { AgendaItem, Bilingual, Occasion, Wedding } from '@/types';

/** The details as a draft keeps them: like a `Wedding`, but any required field may be missing. */
export interface WeddingDraft extends Omit<Wedding, 'groom' | 'bride' | 'honoree' | 'day' | 'time_zone' | 'agenda'> {
    groom?: Partial<Record<keyof Bilingual, string | null>>;
    bride?: Partial<Record<keyof Bilingual, string | null>>;
    honoree?: Partial<Record<keyof Bilingual, string | null>>;
    day: string | null;
    time_zone: string | null;
    agenda: (Omit<AgendaItem, 'title' | 'start'> & { title: Partial<Record<keyof Bilingual, string | null>>; start: string | null })[];
}

/** What the builder's form holds: the names of every kind of occasion, though it shows only those of its own. */
export type WeddingForm = Required<Wedding>;

/** The form always holds strings where a draft, or applied details, may hold nothing, so every input has a value to show. */
export function toForm(draft: WeddingDraft | Wedding): WeddingForm {
    const name = (value: WeddingDraft['groom']): Bilingual => ({ en: value?.en ?? '', ar: value?.ar ?? '' });

    return {
        ...draft,
        groom: name(draft.groom),
        bride: name(draft.bride),
        honoree: name(draft.honoree),
        groom_family: { ...draft.groom_family },
        bride_family: { ...draft.bride_family },
        honoree_family: { en: null, ar: null, ...draft.honoree_family },
        title: { ...draft.title },
        invite: { ...draft.invite },
        blessing: { ...draft.blessing },
        closing: { ...draft.closing },
        dress_code: { ...draft.dress_code },
        rsvp_by: { ...draft.rsvp_by },
        day: draft.day ?? '',
        time_zone: draft.time_zone ?? '',
        agenda: draft.agenda.map((item) => ({ ...item, place: { ...item.place }, address: { ...item.address }, title: name(item.title), start: item.start ?? '' })),
    };
}

/**
 * Only the names the occasion has, as the placeholder for it shows, since details are applied for one occasion.
 */
export function forOccasion(form: WeddingForm, placeholder: Wedding): Wedding {
    const { groom, bride, honoree, groom_family, bride_family, honoree_family, ...rest } = form;
    const none = { en: null, ar: null };

    return placeholder.honoree
        ? { ...rest, honoree, honoree_family, groom_family: none, bride_family: none }
        : { ...rest, groom, bride, groom_family, bride_family };
}

/**
 * Themes are written for complete details, so the preview fills what the draft still lacks from the placeholder: a
 * blank name shows "اسم العريس", a missing day the placeholder's day, an empty programme the placeholder's.
 */
export function previewable(form: WeddingForm, placeholder: Wedding): Wedding {
    const wedding = forOccasion(form, placeholder);
    const name = (value: Bilingual, fallback: Bilingual): Bilingual => ({
        en: value.en.trim() || fallback.en,
        ar: value.ar.trim() || fallback.ar,
    });
    const [first] = placeholder.agenda as [AgendaItem];
    const agenda = form.agenda.length ? form.agenda : placeholder.agenda;

    return {
        ...wedding,
        groom: placeholder.groom && name(form.groom, placeholder.groom),
        bride: placeholder.bride && name(form.bride, placeholder.bride),
        honoree: placeholder.honoree && name(form.honoree, placeholder.honoree),
        day: form.day || placeholder.day,
        time_zone: form.time_zone || placeholder.time_zone,
        agenda: agenda.map((item) => ({ ...item, title: name(item.title, first.title), start: item.start || first.start })),
    };
}

/** What the builder calls each required field the draft lacks, as `WeddingDraft::missing` names them. */
export function missingLabel(path: string, occasion: Occasion): string {
    const language = path.endsWith('.ar') ? 'بالعربية' : 'بالإنجليزية';
    const item = /^agenda\.(\d+)\.(title|start)/.exec(path);

    if (item) {
        const number = Number(item[1]) + 1;

        return item[2] === 'start' ? `وقت بداية الفقرة ${number}` : `اسم الفقرة ${number} ${language}`;
    }
    if (path.startsWith('groom.')) return `اسم العريس ${language}`;
    if (path.startsWith('bride.')) return `اسم العروس ${language}`;
    if (path.startsWith('honoree.')) return `${occasions[occasion].honoree?.label} ${language}`;
    if (path === 'day') return occasions[occasion].day;
    if (path === 'time_zone') return 'المنطقة الزمنية';
    if (path === 'agenda') return 'فقرة واحدة على الأقل في البرنامج';

    return path;
}

export type DraftAnswer =
    | { kind: 'saved'; missing: string[] }
    | { kind: 'refused'; errors: Record<string, string> }
    /** The session ended or its token went stale: saving again works only after signing in. */
    | { kind: 'signed-out' }
    | { kind: 'offline' };

/**
 * Saves the draft without a page visit, so typing goes on undisturbed. `keepalive` lets the last save finish while
 * the page is being left, which an Inertia visit can't.
 */
export async function sendDraft(url: string, wedding: Wedding, keepalive = false): Promise<DraftAnswer> {
    try {
        const response = await fetch(url, {
            method: 'PUT',
            keepalive,
            credentials: 'same-origin',
            headers: {
                Accept: 'application/json',
                'Content-Type': 'application/json',
                'X-Requested-With': 'XMLHttpRequest',
                'X-XSRF-TOKEN': xsrfToken(),
            },
            body: JSON.stringify(wedding),
        });

        if (response.ok) return { kind: 'saved', missing: ((await response.json()) as { missing: string[] }).missing };
        if (response.status === 401 || response.headers.get('X-CSRF-Error') === 'token-mismatch') return { kind: 'signed-out' };
        if (response.status === 422) {
            const body = (await response.json()) as { errors?: Record<string, string[] | string> };
            const errors = Object.fromEntries(
                Object.entries(body.errors ?? {}).map(([field, messages]) => [field, Array.isArray(messages) ? (messages[0] ?? '') : messages]),
            );

            return { kind: 'refused', errors };
        }
    } catch {
        // A dropped connection, or a page from something between us and the server instead of the app's answer.
    }

    return { kind: 'offline' };
}

function xsrfToken(): string {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

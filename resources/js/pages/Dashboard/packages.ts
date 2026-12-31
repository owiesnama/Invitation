import { answersLimit, spoken } from '@/pages/Dashboard/counts';
import type { MediaKind, PackageLimits, PackageOffer, PricedOffer } from '@/types';

const mediaNames: Record<MediaKind, string> = { photo: 'الصور', audio: 'الرسائل الصوتية', video: 'الفيديو' };

/** What a package includes, line by line, in the dashboard's words. */
/** What a package includes; `withPeriod: false` for the active one, whose real end the panel states instead. */
export function includes(limits: PackageLimits, withPeriod = true): string[] {
    const media = limits.wish_media.map((kind) => mediaNames[kind]);

    return [
        limits.themes === null ? 'كل المظاهر' : `${limits.themes.length} من المظاهر`,
        limits.looks ? 'اختيار ألوان المظهر وخطوطه' : 'ألوان المظهر وخطوطه الأصلية',
        limits.music ? 'الموسيقى' : 'بلا موسيقى',
        media.length > 0 ? `يرفق الضيوف ${media.join(' و')}` : 'رسائل الضيوف بلا مرفقات',
        limits.wishes === null ? 'رسائل الضيوف بلا حد' : `حتى ${limits.wishes} رسالة من الضيوف`,
        rsvpLimit(limits.rsvps),
        ...(withPeriod ? [limits.days === null ? 'تبقى الدعوة بلا نهاية' : `تبقى الدعوة ${limits.days} يوماً من التفعيل`] : []),
    ];
}

export function includesTheme(limits: PackageLimits, theme: string): boolean {
    return limits.themes === null || limits.themes.includes(theme);
}

/** What the builder says of an option: nothing when it is included, or which package it needs. */
export function packageNote(
    current: PackageOffer | null,
    packages: PackageOffer[],
    included: (limits: PackageLimits) => boolean,
): string | null {
    if (current) {
        return included(current.limits) ? null : `ليس في باقتك (${current.name_ar})`;
    }
    // Cheapest first, so the first that includes it is the one to name; the cheapest of all needs no note.
    const first = packages.findIndex((offer) => included(offer.limits));

    return first > 0 ? `متاح في باقة ${packages[first].name_ar} وما فوقها` : null;
}

/** Whether a paid package can be upgraded to a pricier one on sale. */
export function canUpgrade(current: PackageOffer | null, packages: PricedOffer[]): boolean {
    return current !== null && current.price > 0 && packages.some((offer) => offer.price > current.price);
}

function rsvpLimit(most: number | null): string {
    if (most === null) return 'ردود الحضور بلا حد';
    if (most === 0) return 'بلا ردود على الحضور';

    return `حتى ${spoken(answersLimit(most))} على الحضور`;
}

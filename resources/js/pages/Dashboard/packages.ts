import type { MediaKind, PackageLimits, PackageOffer } from '@/types';

const mediaNames: Record<MediaKind, string> = { photo: 'الصور', audio: 'الرسائل الصوتية', video: 'الفيديو' };

/** What a package includes, line by line, in the dashboard's words. */
export function includes(limits: PackageLimits): string[] {
    const media = limits.wish_media.map((kind) => mediaNames[kind]);

    return [
        limits.themes === null ? 'كل التصاميم' : `${limits.themes.length} تصاميم`,
        limits.looks ? 'اختيار ألوان التصميم وخطوطه' : 'ألوان التصميم وخطوطه الأصلية',
        limits.music ? 'الموسيقى' : 'بلا موسيقى',
        media.length > 0 ? `يرفق الضيوف ${media.join(' و')}` : 'رسائل الضيوف بلا مرفقات',
        limits.wishes === null ? 'رسائل الضيوف بلا حد' : `حتى ${limits.wishes} رسالة من الضيوف`,
        limits.days === null ? 'بلا مدة تنتهي بها' : `تبقى الدعوة ${limits.days} يوماً من التفعيل`,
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
        return included(current.limits) ? null : `ليس في باقة ${current.name_ar}`;
    }
    // Cheapest first, so the first that includes it is the one to name; the cheapest of all needs no note.
    const first = packages.findIndex((offer) => included(offer.limits));

    return first > 0 ? `في باقة ${packages[first].name_ar}` : null;
}

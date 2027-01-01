import { answersLimit, answersLimitEnglish, spoken, wishesLimitEnglish } from '@/pages/Dashboard/counts';
import { fileSize, megabytes } from '@/sizes';
import type { Lang, MediaKind, PackageLimits, PackageOffer, PricedOffer } from '@/types';

const mediaNames: Record<Lang, Record<MediaKind, string>> = {
    ar: { photo: 'الصور', audio: 'الرسائل الصوتية', video: 'الفيديو' },
    en: { photo: 'photos', audio: 'voice notes', video: 'videos' },
};
const englishList = new Intl.ListFormat('en-GB', { type: 'conjunction' });

export type Feature = 'themes' | 'looks' | 'music' | 'media' | 'wishes' | 'rsvps' | 'storage' | 'days';

/** What each line of a package says, as the pricing table's rows name them. */
export const featureNames: Record<Lang, Record<Feature, string>> = {
    ar: {
        themes: 'التصاميم',
        looks: 'الألوان والخطوط',
        music: 'الموسيقى',
        media: 'مرفقات الضيوف',
        wishes: 'رسائل الضيوف',
        rsvps: 'ردود الحضور',
        storage: 'مساحة الملفات',
        days: 'مدة الدعوة',
    },
    en: {
        themes: 'Designs',
        looks: 'Colours and fonts',
        music: 'Music',
        media: 'Guests’ attachments',
        wishes: 'Guests’ wishes',
        rsvps: 'RSVPs',
        storage: 'File storage',
        days: 'How long it stays up',
    },
};

/** What a package includes, one line for each feature, in the dashboard's words or their English. */
export function features(limits: PackageLimits, lang: Lang = 'ar'): { feature: Feature; text: string }[] {
    const lines: Record<Feature, string> = lang === 'ar' ? arabic(limits) : english(limits);

    return (Object.keys(lines) as Feature[]).map((feature) => ({ feature, text: lines[feature] }));
}

/** What a package includes, line by line; `withPeriod: false` for the active one, whose real end the panel states instead. */
export function includes(limits: PackageLimits, withPeriod = true, lang: Lang = 'ar'): string[] {
    return features(limits, lang)
        .filter(({ feature }) => withPeriod || feature !== 'days')
        .map(({ text }) => text);
}

function arabic(limits: PackageLimits): Record<Feature, string> {
    const media = limits.wish_media.map((kind) => mediaNames.ar[kind]);

    return {
        themes: limits.themes === null ? 'كل المظاهر' : `${limits.themes.length} من المظاهر`,
        looks: limits.looks ? 'اختيار ألوان المظهر وخطوطه' : 'ألوان المظهر وخطوطه الأصلية',
        music: limits.music ? 'الموسيقى' : 'بلا موسيقى',
        media: media.length > 0 ? `يرفق الضيوف ${media.join(' و')}` : 'رسائل الضيوف بلا مرفقات',
        wishes: limits.wishes === null ? 'رسائل الضيوف بلا حد' : `حتى ${limits.wishes} رسالة من الضيوف`,
        rsvps: rsvpLimit(limits.rsvps),
        storage:
            limits.storage_megabytes === null ? 'مساحة الملفات بلا حد' : `مساحة الملفات ${fileSize(megabytes(limits.storage_megabytes))}`,
        days: limits.days === null ? 'تبقى الدعوة بلا نهاية' : `تبقى الدعوة ${limits.days} يوماً من التفعيل`,
    };
}

function english(limits: PackageLimits): Record<Feature, string> {
    const media = limits.wish_media.map((kind) => mediaNames.en[kind]);

    return {
        themes: limits.themes === null ? 'Every design' : `${limits.themes.length} of the designs`,
        looks: limits.looks ? 'A choice of the design’s colours and fonts' : 'The design’s own colours and fonts',
        music: limits.music ? 'Music' : 'No music',
        media: media.length > 0 ? `Guests attach ${englishList.format(media)}` : 'Guests’ wishes without attachments',
        wishes: limits.wishes === null ? 'Unlimited wishes from guests' : `Up to ${wishesLimitEnglish(limits.wishes)} from guests`,
        rsvps: limits.rsvps === null ? 'Unlimited RSVPs' : limits.rsvps === 0 ? 'No RSVPs' : `Up to ${answersLimitEnglish(limits.rsvps)}`,
        storage:
            limits.storage_megabytes === null
                ? 'Unlimited file storage'
                : `${fileSize(megabytes(limits.storage_megabytes), 'en')} of file storage`,
        days: limits.days === null ? 'Stays up with no end' : `Stays up ${limits.days} days from activation`,
    };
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

import { answersLimit, answersLimitEnglish, spoken, wishesLimitEnglish } from '@/pages/Dashboard/counts';
import { limitSize } from '@/sizes';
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

/** A package as `features` reads it: its limits, and how many of the library's themes they allow, counted on the
 * server so a theme the list names but the library no longer has isn't counted. */
export type Described = { limits: PackageLimits; themes_included?: number };

/** What a package includes, one line for each feature, in the dashboard's words or their English. */
export function features(offer: Described, lang: Lang = 'ar'): { feature: Feature; text: string }[] {
    const themes = offer.themes_included ?? offer.limits.themes?.length ?? 0;
    const lines: Record<Feature, string> = lang === 'ar' ? arabic(offer.limits, themes) : english(offer.limits, themes);

    return (Object.keys(lines) as Feature[]).map((feature) => ({ feature, text: lines[feature] }));
}

/** What a package includes, line by line; `withPeriod: false` for the active one, whose real end the panel states instead. */
export function includes(offer: Described, withPeriod = true, lang: Lang = 'ar'): string[] {
    return features(offer, lang)
        .filter(({ feature }) => withPeriod || feature !== 'days')
        .map(({ text }) => text);
}

function arabic(limits: PackageLimits, themes: number): Record<Feature, string> {
    const media = limits.wish_media.map((kind) => mediaNames.ar[kind]);

    return {
        themes: limits.themes === null ? 'كل التصاميم' : `${themes} من التصاميم`,
        looks: limits.looks ? 'اختيار ألوان التصميم وخطوطه' : 'ألوان التصميم وخطوطه الأصلية',
        music: limits.music ? 'الموسيقى' : 'بلا موسيقى',
        media: media.length > 0 ? `يرفق الضيوف ${media.join(' و')}` : 'رسائل الضيوف بلا مرفقات',
        wishes: limits.wishes === null ? 'رسائل الضيوف بلا حد' : `حتى ${limits.wishes} رسالة من الضيوف`,
        rsvps: rsvpLimit(limits.rsvps),
        storage:
            limits.storage_megabytes === null ? 'مساحة الملفات بلا حد' : `مساحة الملفات ${limitSize(limits.storage_megabytes)}`,
        days: limits.days === null ? 'تبقى الدعوة بلا نهاية' : `تبقى الدعوة ${limits.days} يوماً من التفعيل`,
    };
}

function english(limits: PackageLimits, themes: number): Record<Feature, string> {
    const media = limits.wish_media.map((kind) => mediaNames.en[kind]);

    return {
        themes: limits.themes === null ? 'Every design' : `${themes} of the designs`,
        looks: limits.looks ? 'A choice of the design’s colours and fonts' : 'The design’s own colours and fonts',
        music: limits.music ? 'Music' : 'No music',
        media: media.length > 0 ? `Guests attach ${englishList.format(media)}` : 'Guests’ wishes without attachments',
        wishes: limits.wishes === null ? 'Unlimited wishes from guests' : `Up to ${wishesLimitEnglish(limits.wishes)} from guests`,
        rsvps: limits.rsvps === null ? 'Unlimited RSVPs' : limits.rsvps === 0 ? 'No RSVPs' : `Up to ${answersLimitEnglish(limits.rsvps)}`,
        storage:
            limits.storage_megabytes === null
                ? 'Unlimited file storage'
                : `${limitSize(limits.storage_megabytes, 'en')} of file storage`,
        days: limits.days === null ? 'Stays up with no end' : `Stays up ${limits.days} days from activation`,
    };
}

/** The rules every paid package has, said alike on the Package tab and the pricing page. */
export const packageRules: Record<Lang, { upgrade: (periodCounted: boolean) => string; renew: string; refund: string; retention: string }> = {
    ar: {
        upgrade: (periodCounted) => `يمكن الترقية إلى باقة أعلى بفرق السعر${periodCounted ? '، وتبقى المدة محسوبة من أول تفعيل' : ''}.`,
        renew: 'وبعد انتهاء المدة تبدأ الباقة الجديدة مدة جديدة بسعرها الكامل.',
        refund: 'تُسترد قيمة الباقة كاملة إن طلبت ذلك خلال 14 يوماً من تفعيلها، ما دامت الدعوة لم تُنشر قط ولم يصلها أي رد من الضيوف. عند الاسترداد أو الإلغاء تُحجب الدعوة عن الضيوف، ولا يُحذف شيء.',
        retention:
            'بعد انتهاء مدة الدعوة بتسعين يوماً تُحذف الصور والرسائل الصوتية والفيديو التي أرفقها الضيوف، بعد رسالة إلى بريد صاحب الدعوة قبل ذلك بأربعة عشر يوماً على الأقل لتنزيلها. تبقى أسماء الضيوف ورسائلهم وصورة الدعوة، وإن بدأت مدة جديدة بباقة جديدة فلا يُحذف شيء.',
    },
    en: {
        upgrade: (periodCounted) =>
            `You can upgrade to a higher package for the difference in price${periodCounted ? ', and the period still counts from the first activation' : ''}.`,
        renew: 'Once the period is over, a new package starts a new period at its full price.',
        refund: 'A package is refunded in full if you ask within 14 days of its activation, as long as the invitation has never been published and has no RSVPs. On a refund or cancellation the invitation is hidden from guests, and nothing is deleted.',
        retention:
            'Ninety days after the invitation’s period ends, the photos, voice notes and videos guests attached are deleted, after an email to the invitation’s owner at least fourteen days before so they can download them. Guests’ names and wishes and the invitation’s photo stay, and if a new package starts a new period nothing is deleted.',
    },
};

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

/** Whether a paid package can be upgraded to a pricier one on sale, as the server quoted each: the two may be priced
 * in different currencies, so their prices aren't compared here. */
export function canUpgrade(current: PackageOffer | null, packages: PricedOffer[]): boolean {
    return current !== null && current.price > 0 && packages.some((offer) => offer.request?.upgrade === true);
}

function rsvpLimit(most: number | null): string {
    if (most === null) return 'ردود الحضور بلا حد';
    if (most === 0) return 'بلا ردود على الحضور';

    return `حتى ${spoken(answersLimit(most))} على الحضور`;
}

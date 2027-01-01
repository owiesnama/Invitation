import type { Lang, Occasion, Wedding } from '@/types';

/* What the platform calls each occasion. Guests' sentences that depend on it are in `invitation/translations.ts`, and
   the server's starter text and link preview in `wedding.rs` and `occasion.rs`. */
export const occasions: Record<
    Occasion,
    {
        name: string;
        /** The day itself, in the dashboard. */
        day: string;
        /** An example of the invitation's title. */
        title: string;
        /** What the page is called, before or after the couple's names. */
        page: { ar: string; en: string };
    }
> = {
    wedding: { name: 'زفاف', day: 'يوم الزفاف', title: 'حفل الزفاف', page: { ar: 'دعوة زفاف', en: 'Wedding' } },
    engagement: { name: 'خطوبة', day: 'يوم الخطوبة', title: 'حفل الخطوبة', page: { ar: 'دعوة خطوبة', en: 'Engagement' } },
    marriage_contract: { name: 'عقد قران', day: 'يوم عقد القران', title: 'عقد القران', page: { ar: 'دعوة عقد قران', en: 'Marriage Contract' } },
};

/** The choices in the order they are offered. */
export const occasionChoices = Object.entries(occasions).map(([value, { name }]) => ({ value: value as Occasion, name }));

/** The invitation page's title, in both languages. */
export function pageTitle(occasion: Occasion, { groom, bride }: Pick<Wedding, 'groom' | 'bride'>): string {
    const { page } = occasions[occasion];

    return `${page.ar} ${groom.ar} و${bride.ar} · ${groom.en} & ${bride.en}'s ${page.en}`;
}

/* The verse on marriage (Ar-Rum 30:21), for the occasions that marry. */
const marriageVerse = {
    arabic: '﴿وَمِنْ آيَاتِهِ أَنْ خَلَقَ لَكُم مِّنْ أَنْفُسِكُمْ أَزْوَاجًا لِّتَسْكُنُوا إِلَيْهَا وَجَعَلَ بَيْنَكُم مَّوَدَّةً وَرَحْمَةً﴾',
    ar: {
        translation: '',
        reference: 'سورة الروم، الآية ٢١',
    },
    en: {
        translation:
            '“And among His signs is that He created for you, from among yourselves, spouses so that you may find tranquility in them; and He placed between you affection and mercy.”',
        reference: 'Surat Ar-Rum, 30:21',
    },
};

/** The verse an invitation opens with, or null for an occasion it doesn't suit. */
export function verseFor(occasion: Occasion, lang: Lang) {
    return occasion === 'engagement' ? null : { arabic: marriageVerse.arabic, ...marriageVerse[lang] };
}

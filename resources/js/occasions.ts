import type { Bilingual, Lang, Occasion, Wedding } from '@/types';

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
        /** What the page is called: in Arabic before the names, in English after them where it has a word for it. */
        page: { ar: string; en: string | null };
        /** What its one name is, for an occasion that doesn't join a couple. */
        honoree?: { label: string; hint?: string };
    }
> = {
    wedding: { name: 'زفاف', day: 'يوم الزفاف', title: 'حفل الزفاف', page: { ar: 'دعوة زفاف', en: 'Wedding' } },
    engagement: { name: 'خطوبة', day: 'يوم الخطوبة', title: 'حفل الخطوبة', page: { ar: 'دعوة خطوبة', en: 'Engagement' } },
    marriage_contract: { name: 'عقد قران', day: 'يوم عقد القران', title: 'عقد القران', page: { ar: 'دعوة عقد قران', en: 'Marriage Contract' } },
    graduation: {
        name: 'تخرج',
        day: 'يوم التخرج',
        title: 'حفل التخرج',
        page: { ar: 'دعوة حفل تخرج', en: 'Graduation' },
        honoree: { label: 'اسم الخريج أو الخريجة' },
    },
    birthday: {
        name: 'عيد ميلاد',
        day: 'يوم الحفل',
        title: 'حفل عيد الميلاد',
        page: { ar: 'دعوة عيد ميلاد', en: 'Birthday' },
        honoree: { label: 'اسم المحتفى به أو بها' },
    },
    newborn: {
        name: 'مولود / عقيقة',
        day: 'يوم العقيقة',
        title: 'عقيقة',
        page: { ar: 'دعوة عقيقة', en: 'Aqiqah' },
        honoree: { label: 'اسم المولود أو المولودة' },
    },
    other: {
        name: 'مناسبة أخرى',
        day: 'يوم المناسبة',
        title: 'لقاء سنوي',
        page: { ar: 'دعوة:', en: null },
        honoree: { label: 'اسم المناسبة أو صاحبها', hint: 'مثل: لقاء العائلة' },
    },
};

/** The choices in the order they are offered. */
export const occasionChoices = Object.entries(occasions).map(([value, { name }]) => ({ value: value as Occasion, name }));

/** The names in each language as they are read together, or the one name. */
export function joinedNames({ groom, bride, honoree }: Pick<Wedding, 'groom' | 'bride' | 'honoree'>): Bilingual {
    if (honoree) return honoree;
    if (!groom || !bride) return { ar: '', en: '' };

    return { ar: `${groom.ar} و${bride.ar}`, en: `${groom.en} & ${bride.en}` };
}

/** The invitation page's title, in both languages. */
export function pageTitle(occasion: Occasion, wedding: Wedding): string {
    const { page } = occasions[occasion];
    const { ar, en } = joinedNames(wedding);

    return `${page.ar} ${ar} · ${page.en ? `${en}'s ${page.en}` : en}`;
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
    return occasion === 'wedding' || occasion === 'marriage_contract' ? { arabic: marriageVerse.arabic, ...marriageVerse[lang] } : null;
}

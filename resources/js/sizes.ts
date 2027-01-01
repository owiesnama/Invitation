import type { Lang } from '@/types';

const MEGABYTE = 1024 * 1024;

// Latin digits in Arabic too, as the dashboard writes its numbers and dates.
const numbers: Record<Lang, Intl.NumberFormat> = {
    ar: new Intl.NumberFormat('ar-SA-u-nu-latn', { maximumFractionDigits: 1 }),
    en: new Intl.NumberFormat('en-GB', { maximumFractionDigits: 1 }),
};
const units: Record<Lang, { kb: string; mb: string; gb: string }> = {
    ar: { kb: 'ك.ب', mb: 'م.ب', gb: 'غ.ب' },
    en: { kb: 'KB', mb: 'MB', gb: 'GB' },
};

/** Megabytes, with a decimal below ten; kilobytes below a tenth of one, so a few files never read as nothing; or
 * gigabytes from a thousand megabytes. */
export function fileSize(bytes: number, lang: Lang = 'ar'): string {
    const number = numbers[lang];
    const unit = units[lang];
    const megabytes = bytes / MEGABYTE;
    if (bytes > 0 && megabytes < 0.1) return `${number.format(Math.ceil(bytes / 1024))} ${unit.kb}`;
    if (megabytes >= 1000) return `${number.format(megabytes / 1024)} ${unit.gb}`;

    return `${number.format(megabytes < 10 ? megabytes : Math.round(megabytes))} ${unit.mb}`;
}

/** A limit a package promises, in megabytes: whole gigabytes only when it is exactly that many, otherwise its
 * megabytes, so a limit is never rounded up past what it gives. */
export function limitSize(megabytes: number, lang: Lang = 'ar'): string {
    const unit = units[lang];

    return megabytes % 1024 === 0 ? `${numbers[lang].format(megabytes / 1024)} ${unit.gb}` : `${numbers[lang].format(megabytes)} ${unit.mb}`;
}

/** A limit in bytes, as the storage panel is given it. */
export const limitOfBytes = (bytes: number, lang: Lang = 'ar') => limitSize(Math.round(bytes / MEGABYTE), lang);

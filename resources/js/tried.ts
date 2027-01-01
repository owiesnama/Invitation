import type { DemoDetails } from '@/invitation/preview';

/* What a visitor tried an invitation with on the landing page, kept in their browser so that asking to join and
   creating the invitation start from it, through signing up and the link that verifies their email, which opens in
   another tab. The privacy policy names it and how long it is kept. */
const KEY = 'marhab-tried';
const DAYS_KEPT = 30;

const nothing = (): DemoDetails => ({ groom: '', bride: '', day: '' });

export function recallTried(): DemoDetails {
    try {
        const kept = JSON.parse(localStorage.getItem(KEY) ?? 'null') as (DemoDetails & { until: number }) | null;
        if (kept && kept.until > Date.now()) return { groom: String(kept.groom), bride: String(kept.bride), day: String(kept.day) };
        localStorage.removeItem(KEY);
    } catch {
        // Storage is off or holds something else; they just start afresh.
    }

    return nothing();
}

export function keepTried(details: DemoDetails) {
    try {
        if (!details.groom && !details.bride && !details.day) localStorage.removeItem(KEY);
        else localStorage.setItem(KEY, JSON.stringify({ ...details, until: Date.now() + DAYS_KEPT * 86_400_000 }));
    } catch {
        // It just won't be remembered.
    }
}

export function forgetTried() {
    keepTried(nothing());
}

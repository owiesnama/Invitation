import type { OrderShown } from '@/types';

/** An order's status in a sentence, for every page that shows one. */
export function statusWords(order: Pick<OrderShown, 'status' | 'activated' | 'under_review' | 'package'>): string {
    switch (order.status) {
        case 'pending':
            return 'بانتظار الدفع';
        case 'failed':
            return 'لم تتم عملية الدفع، ويمكنك المحاولة مرة أخرى';
        case 'cancelled':
            return 'أُلغي الدفع، ولم يُخصم أي مبلغ';
        case 'paid':
            return order.activated ? `تم الدفع وفُعّلت باقة «${order.package.name_ar}»` : 'تم الدفع، ونراجع تفعيل الباقة يدوياً. سنتواصل معك.';
        case 'refunded':
            return 'استُرد المبلغ';
    }
}

/** Why an order couldn't be started, in the Package tab's words. */
export const orderProblems: Record<string, string> = {
    unknown: 'هذه الباقة غير متاحة الآن.',
    complimentary: 'لدعوتك باقة مجانية. راسلنا إن أردت تغييرها.',
    not_an_upgrade: 'لدعوتك هذه الباقة أو باقة أعلى منها.',
    kept: 'راسلنا لتجديد باقة هذه الدعوة.',
    design: 'ضع علامة الموافقة على تغيير التصميم أولاً.',
    unavailable: 'تعذّر بدء الدفع الآن، حاول بعد قليل.',
};

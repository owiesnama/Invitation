/* Counts in Arabic, whose noun follows the number: none, one and two are said in words, 3 to 10 take the plural,
   11 to 99 the singular accusative and hundreds the singular. Each form marks where the number goes with `{n}`. */
type Forms = Record<Intl.LDMLPluralRule, string>;

export type Counted = { before: string; count: number | null; after: string };

const rules = new Intl.PluralRules('ar');

export const spoken = ({ before, count, after }: Counted) => `${before}${count ?? ''}${after}`;

function counted(n: number, forms: Forms): Counted {
    const [before, after] = forms[rules.select(n)].split('{n}');

    return after === undefined ? { before, count: null, after: '' } : { before, count: n, after };
}

export const answersCount = (n: number) =>
    counted(n, { zero: 'لا ردود بعد', one: 'ردّ واحد', two: 'ردّان', few: '{n} ردود', many: '{n} ردّاً', other: '{n} ردّ' });

/** A package's limit on answers, after «حتى», which takes the genitive. */
export const answersLimit = (n: number) =>
    counted(n, { zero: '{n} ردّ', one: 'ردّ واحد', two: 'ردّين', few: '{n} ردود', many: '{n} ردّاً', other: '{n} ردّ' });

/** The answers the attending guests came in, under the number of people coming. */
export const attendingAnswersCount = (n: number) =>
    counted(n, { zero: 'لم يؤكد أحد حضوره بعد', one: 'في ردّ واحد', two: 'في ردّين', few: 'في {n} ردود', many: 'في {n} ردّاً', other: 'في {n} ردّ' });

export const peopleComingCount = (n: number) =>
    counted(n, { zero: 'لن يحضر أحد حتى الآن', one: 'شخص واحد سيحضر', two: 'شخصان سيحضران', few: '{n} سيحضرون', many: '{n} سيحضرون', other: '{n} سيحضرون' });

const englishRules = new Intl.PluralRules('en');

/** A package's limit on answers in English, after "Up to". */
export const answersLimitEnglish = (n: number) => `${n} ${englishRules.select(n) === 'one' ? 'RSVP' : 'RSVPs'}`;

/** A package's limit on wishes in English, after "Up to". */
export const wishesLimitEnglish = (n: number) => `${n} ${englishRules.select(n) === 'one' ? 'wish' : 'wishes'}`;

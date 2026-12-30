/* The address a new invitation or a copy asks for, checked in the same shape the server accepts, so a mistake
   shows while typing rather than after sending. */
export const wellFormedSlug = (slug: string) => /^[a-z0-9](?:[a-z0-9-]{1,61})[a-z0-9]$/.test(slug);

const errors: Record<string, string> = {
    unavailable: 'هذا العنوان غير متاح. اختر عنواناً آخر.',
    taken: 'هذا العنوان مستخدم لدعوة أخرى. اختر عنواناً آخر.',
    too_many: 'غيّرت عنوان هذه الدعوة مرات كثيرة. عُد إلى أحد عناوينها السابقة، أو احذف الدعوة لتحرير عناوينها.',
    limit: 'وصلت إلى أكبر عدد من الدعوات المتاح لحسابك.',
};

export const slugErrorMessage = (code: string | undefined) => (code ? (errors[code] ?? errors.unavailable) : null);

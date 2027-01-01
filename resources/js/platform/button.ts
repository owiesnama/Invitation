/* The platform's button classes, for a `<button>` or link through `Button.vue`, and for what can't be one: a file
   picker's `<label>`, or a plain `<a>` that downloads a file or opens a new tab. */
export type ButtonVariant = 'primary' | 'secondary' | 'tertiary' | 'danger' | 'quiet-danger';

// A boxed button keeps its box when disabled; a text button stays text.
const boxed = 'px-5 disabled:border-ui-control disabled:bg-ui-raised';
const text = 'border-transparent px-2 underline underline-offset-4 disabled:bg-transparent disabled:hover:bg-transparent';

const variants: Record<ButtonVariant, string> = {
    primary: `${boxed} border-ui-primary bg-ui-primary text-ui-on-primary hover:bg-ui-primary/90`,
    secondary: `${boxed} border-ui-control bg-ui-raised text-ui-primary hover:bg-ui-primary-wash`,
    tertiary: `${text} text-ui-primary hover:bg-ui-primary-wash`,
    danger: `${boxed} border-ui-danger bg-ui-danger text-ui-on-primary hover:bg-ui-danger/90`,
    // Removing one thing, beside the actions of a list's row or a panel.
    'quiet-danger': `${text} text-ui-danger hover:bg-ui-danger-wash`,
};

export function buttonClass(variant: ButtonVariant = 'primary'): string[] {
    return [
        'inline-flex min-h-11 cursor-pointer items-center justify-center gap-2 rounded-lg border py-2 text-base font-medium',
        'transition-colors duration-150 motion-reduce:transition-none',
        'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary',
        'disabled:cursor-not-allowed disabled:text-ui-control',
        variants[variant],
    ];
}

/* A text field's look, for one written out rather than through `Field.vue`. */
export const fieldClass =
    'min-h-11 w-full rounded-lg border border-ui-control bg-ui-raised px-3 py-2 text-base text-ui-text placeholder:text-ui-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary aria-invalid:border-ui-danger';

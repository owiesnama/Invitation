# Themes

A theme is the whole look of an invitation: its layout, ornaments, typefaces and colours. Every theme shows the same invitation, so guests lose nothing when the couple switch.

Each folder here is one theme. The app finds it by itself: nothing else in the code names a theme, and the couple pick the active one at `/admin/theme`.

```
themes/
  emerald/
    Theme.vue      the layout
    theme.json     its name and description for the admin panel
    theme.css      its colours and any styles of its own (optional)
```

## Adding a theme

1. Copy the folder of the theme closest to what you want and rename it. The folder name is the theme's slug: lowercase letters, digits and hyphens.
2. Edit `theme.json`:

   ```json
   {
       "name": { "en": "Emerald night", "ar": "ليلة الزمرد" },
       "description": { "en": "…", "ar": "…" },
       "author": "Your name",
       "swatches": ["#0d2a22", "#d9b96a", "#f3ecd9"]
   }
   ```

3. Build your layout in `Theme.vue`.
4. Preview it, signed in as an admin, at `/?theme=your-slug`. Guests never see a preview.
5. Run `npm run types:check`, `npm run build` and `cargo test`.

## What a theme receives

`Theme.vue` takes the props in `ThemeProps` (`resources/js/types.ts`) and nothing else:

| Prop | What it is |
| --- | --- |
| `wedding` | Everything the couple wrote in the admin panel: names, families, title, wording, day, agenda and notes, in Arabic and English |
| `approved_wishes` | The wishes the couple approved |
| `own_wish` | The wish this guest sent, if any |

Never write a couple's names, a date, a venue or their invitation wording into a theme. A theme that does cannot be reused for another invitation, and ignores what the couple type in the admin panel.

Any wording may be blank (`null`) in either language, and so may an agenda item's place, address, end time and map link. Show each only when it is set (`v-if`), so a blank field leaves no empty line or stray separator.

## What a theme may use

- **`useInvitation(wedding)`** from `@/invitation/useInvitation` gives you everything that is not about looks: the language and its switch, translated interface texts (`t`), the couple's wording in the current language (`copy`: `title`, `invite`, `blessing`, `closing`, `groomFamily`, `brideFamily`), formatted dates, the `agenda`, the dress and RSVP `notes`, the countdown, the calendar and map links, and the music with its toggle.
- **`<WishForm>`** and **`<ApprovedWishes>`** from `@/components` are the guest's form and the list of wishes. Use them as they are: sending, editing, media, privacy and feedback are already handled, and they take their colours from your theme.
- **Tailwind utilities** for layout and type.

## Colours and shapes

The shared components read these tokens, so set them on your theme's root class in `theme.css` and everything inside follows:

```css
@layer components {
    .theme-emerald {
        --color-paper: #0d2a22;      /* page background */
        --color-card: #12352b;       /* panels */
        --color-ink: #f3ecd9;        /* text */
        --color-muted: #a9b8ae;      /* secondary text */
        --color-gold: #d9b96a;       /* the accent: headings, buttons, links */
        --color-gold-light: #8c7a45; /* soft accent: rules, outlines */
        --color-gold-wash: #1b4437;  /* tinted background behind a notice */
        --color-rose: #e8a996;       /* second accent, and error text */
        --color-line: rgba(217, 185, 106, 0.3);
        --color-field: #2f5a4a;      /* input borders */
        --color-sage: #8fd0a8;       /* success */
        --color-sage-wash: #1d4a3a;
        --radius-field: 10px;
        --radius-button: 999px;
    }
}
```

The names keep the words of the first theme: `gold` means "accent" whatever its colour.

## Rules for every theme

- Arabic (right to left) and English (left to right) must both read well. Use logical utilities such as `ps-4`, `text-start` and `border-s`.
- It must work on a phone without scrolling sideways.
- Keep text readable against its background, including inside the wish form.
- Give the root element the class `theme-<slug>` and keep `id="wishes"` on the wishes section.
- Respect `prefers-reduced-motion` for anything that moves.
- If you load a web font, do it from your own `Theme.vue` with `<Head>`, so other themes do not pay for it.

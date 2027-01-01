# Themes

A theme is the whole look of an invitation: its layout, ornaments, typefaces and colours. Every theme shows the same invitation, so guests lose nothing when the couple switch.

Each folder here is one theme. The app finds it by itself: nothing else in the code names a theme, and each couple pick their invitation's theme in its builder in the dashboard (**تصميم الدعوة**).

```
themes/
  emerald/
    Theme.vue      the layout
    theme.json     its name and description for the dashboard
    theme.css      its colours and any styles of its own (optional)
    og.svg         its share card: the picture messaging apps show beside the link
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
4. Preview it, signed in, at `/dashboard/invitations/{slug}/preview?theme=your-slug` for one of your invitations, or pick it in the invitation's builder. Guests never see a preview.
5. Run `npm run types:check`, `npm run build` and `cargo test`.

## What a theme receives

`Theme.vue` takes the props in `ThemeProps` (`resources/js/types.ts`) and nothing else:

| Prop | What it is |
| --- | --- |
| `wedding` | Everything the couple wrote in the dashboard: names, families, title, wording, day, agenda and notes, in Arabic and English |
| `occasion` | What the invitation is for: `useInvitation` reads it for the words in `t` and `verse` |
| `approved_wishes` | The wishes the couple approved |
| `own_wish` | The wish this guest sent, if any |
| `photo` | Where the couple's photo is served, or `null` |
| `music` | The piece guests may play: `useInvitation` reads it, so a theme never needs to |

Never write a couple's names, a date, a venue or their invitation wording into a theme. A theme that does cannot be reused for another invitation, and ignores what the couple type in the dashboard.

Any wording may be blank (`null`) in either language, and so may an agenda item's place, address, end time and map link. Show each only when it is set (`v-if`), so a blank field leaves no empty line or stray separator.

## What a theme may use

- **`useInvitation(props)`** from `@/invitation/useInvitation` gives you everything that is not about looks: the language and its switch, translated interface texts (`t`), the couple's wording in the current language (`copy`: `title`, `invite`, `blessing`, `closing`), whom it is for (`names` and `families`, below), formatted dates, the `agenda`, the dress and RSVP `notes`, the countdown, the calendar and map links, the music with its toggle, and `rsvpsOpen`, whether guests may answer whether they will come. `verse` is the verse on marriage (`arabic`, `translation`, blank in Arabic, and `reference`), or `null` for an occasion it doesn't suit, so show it inside `<template v-if="verse">` and never write a verse into a theme. Show the countdown's heading only while `dayOver` is false, and in the countdown's place, once `remaining` reaches zero, show `celebration`: it says the wedding is today on the day and that it took place from the day after, where the wedding takes place. The wish form closes by itself once the server says wishes have. Show the music button only when `hasMusic` is true: the couple may choose no music.
- **`<InvitationPhoto :src="photo" :alt="…">`** from `@/components` draws the couple's photo in your frame shape (`--radius-photo`) and nothing when there is none. Every theme places it where it fits, usually under the names.
- **`<WishForm>`** and **`<ApprovedWishes>`** from `@/components` are the guest's form and the list of wishes. Use them as they are: sending, editing, media, privacy and feedback are already handled, and they take their colours from your theme.
- **`<RsvpForm :t="t" />`** from `@/components` is the guest's answer to whether they will come and how many they will be, and their change of answer. Place it in a section of its own, `<section v-if="rsvpsOpen" id="rsvp">`, after the details and before the wishes, headed `t.rsvp` with `t.rsvpLede` beneath, and shaped like your wishes section. It shows once the couple turn RSVPs on, until the wedding day ends; if they close while a guest has the page open, the form says so in its own place. `cargo test themes` checks that every theme has it.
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
        --radius-photo: 999px 999px 12px 12px; /* the photo's frame: arched here; 50% is an oval, 0 square */
    }
}
```

The names keep the words of the first theme: `gold` means "accent" whatever its colour.

Use the tokens for every colour in your layout, ornaments and `og.svg`, rather than writing colours out, so a palette (below) can change them. A tint or a shade of a token is `color-mix(in srgb, var(--color-gold) 30%, transparent)`; SVG drawn in `Theme.vue` takes them through `style="fill: var(--color-gold)"`, since its `fill` attribute can't read a token. Light and fire (a lamp's glow, a flame) may keep their own colours. Colour the page around your layout from the paper too: `body:has(.theme-emerald) { --color-paper: #0d2a22; background-color: var(--color-paper); }`.

## Palettes and fonts

A theme may offer its couples a few palettes and font pairs, which they pick in the builder. List them in `theme.json`:

```json
"settings": {
    "palettes": [
        { "key": "emerald", "name": { "en": "Emerald", "ar": "زمردي" }, "tokens": {} },
        {
            "key": "sapphire",
            "name": { "en": "Sapphire", "ar": "ياقوتي" },
            "swatches": ["#0c1a33", "#d9be78", "#e6a9b4", "#eef0f5"],
            "tokens": { "--color-paper": "#0c1a33", "--color-ink": "#eef0f5", "--color-gold": "#d9be78" }
        }
    ],
    "fonts": [
        { "key": "ruqaa", "name": { "en": "Marcellus and Ruqaa", "ar": "خط الرقعة" }, "tokens": {} },
        { "key": "naskh", "name": { "en": "Cormorant and Amiri", "ar": "خط النسخ" }, "tokens": { "--font-display-en": "'Cormorant Garamond', Georgia, serif", "--font-display-ar": "'Amiri', serif" } }
    ]
}
```

- The first of each is the theme as it is, with no tokens; it is what a couple get until they choose.
- A dark palette on a light theme also sets `"color-scheme": "dark"` among its tokens, so native controls and scrollbars turn dark with it.
- A palette sets only the colour tokens above, and a font pair only `--font-display-en`, `--font-display-ar`, `--font-body-en` and `--font-body-ar`. Values are colours or font names: a theme whose `theme.json` sets anything else, or a value with `;`, braces, quotes other than `'`, `<`, or an unclosed `'` or bracket, is left out of the library with a warning. `swatches` are what the builder shows for a palette; leave them out to show the theme's own.
- Only offer what your layout reads: a font pair does nothing in a theme whose styles name their fonts instead of using the font tokens.
- Load every font a pair names from your `Theme.vue`, and pick only fonts in `resources/fonts/`, so the share card can draw them too.
- Check each palette in both languages, on the page, in the wish form and on the share card: there is no colour picker, so every combination a couple can reach is one you chose.
- Keys are stored with the couple's choice. Renaming or removing one sends couples who chose it back to the default.

The chosen tokens are set on the page, the body and your theme's root, outside any CSS layer, so they win over the ones in your `theme.css`. A theme that offers nothing shows no settings.

## Rules for every theme

- Arabic (right to left) and English (left to right) must both read well. Use logical utilities such as `ps-4`, `text-start` and `border-s`.
- It must work on a phone as narrow as 320 px without scrolling sideways, whatever the couple type. Every theme's root breaks a word that would run off the screen (`overflow-wrap: break-word`). Give fixed-width rows, such as a countdown, room to narrow on small phones. A decoration that sways or reaches past the edge needs `overflow-x: clip` on the theme's root, as Olive's sprigs do.
- An invitation has a couple's two names or, for a graduation, a birthday, a newborn or another occasion, one. `names.first` is always there and `names.second` only for a couple, so put the second, and the «و» or ornament that joins them, inside `<template v-if="names.second">`, and see that one name alone still looks placed rather than left over. Keep a space before a joining `{{ t.and }}` outside that template, since Vue drops one at its start. `names.joined` is both as read («يوسف وسارة»), for the photo's `alt`. `families.first` and `families.second` may each be blank, and a one-name invitation has only the first, so write `t.and` only when both are there.
- Wrap each name in `<span class="couple-name">`, wherever it appears. The page shrinks a name, in your own font, letter spacing and case, while one of its words runs onto a second line, down to half your size; past that a word is broken. Names of ordinary length keep the size you set, so don't shrink them yourself.
- Keep text readable against its background, including inside the wish form.
- Give the root element the class `theme-<slug>` and keep `id="wishes"` on the wishes section and `id="rsvp"` on the RSVP section.
- Respect `prefers-reduced-motion` for anything that moves.
- If you load a web font, do it from your own `Theme.vue` with `<Head>`, so other themes do not pay for it.

## The share card (`og.svg`)

When the invitation's link is sent on WhatsApp or another app, the app shows a 1200×630 picture beside it. Each theme draws its own in `og.svg`, so the card looks like the invitation. The server fills the template with the couple's saved details, draws it with resvg and serves it at `/og-card.jpg` on the invitation's host. It is drawn again whenever the couple choose a theme, a palette or a font pair, or save their details, and the link carries a new version each time, so apps that cache pictures fetch the new one.

`og.svg` is an SVG 1200×630 that is also a [MiniJinja](https://docs.rs/minijinja) (Jinja2) template. It receives:

| Value | What it is |
| --- | --- |
| `names` | Whom it is for: `names.spaced_ar` («يوسف و سارة») and `names.en` ("Yousif & Sara"), or the one name; `names.first.ar` and, for a couple only, `names.second.ar`, to colour the «و» between them or set them on two lines, inside `{% if names.second %}` |
| `wedding` | The same details a theme gets: `wedding.title.ar`, `wedding.agenda[0].place.ar`… |
| `date.ar`, `date.en` | The day in words: `weekday`, `day`, `month`, `year`, `full` ("الخميس ١٧ ديسمبر ٢٠٢٦", "Thursday 17 December 2026") and `time`, when the first agenda item starts ("٨:٠٠ م", "8:00 PM") |
| `venue`, `address` | The first agenda item's place and address that are set, each `{ ar, en }`, or nothing |
| `settings.tokens` | The tokens of the palette and font pair the couple chose, by name: `settings.tokens["--color-paper"]`. Empty for the theme's defaults, so read each with a default: `{% set paper = settings.tokens["--color-paper"] \| default("#0d2a22") %}` |
| `fit(text, family, size, width, weight)` | The largest font size up to `size` at which `text` fits in `width` pixels, measured with the real font. Use it for names and anything else whose length you don't know |

Rules:

- The card's main language is Arabic: show the names in Arabic, and the date and place in Arabic. English names as a second line are welcome.
- Any wording may be blank: wrap it in `{% if … %}`. A blank value prints as nothing, never "none". Values are escaped for you.
- Draw with the fonts in `resources/fonts/` only, named as the renderer knows them: Amiri (400, 700), Aref Ruqaa (400, 700), Tajawal (400, 700), Tajawal Light, Marcellus, Jost (300, 400, 500), Cormorant Garamond (500, 500 italic, 600), Cinzel (500, 600), Lalezar, El Messiri (500, 700), Reem Kufi (500, 700), Cairo (700, 900), Anton, Caveat (600), Playfair Display (500 italic), Italiana, Courier Prime, Libre Caslon Text, IM FELL English (400, italic), Lemonada (500), EB Garamond (500 italic), Josefin Sans (300). Arabic text needs an Arabic font: Amiri, Aref Ruqaa, Tajawal, Lalezar, El Messiri, Reem Kufi, Cairo or Lemonada.
- Keep the important text inside the middle 1000×560: some apps crop the edges. Keep text large: the card is often shown small.
- In Arabic, a middle dot (·) looks like the digit zero (٠). Separate with "،" or words instead.
- Use only shapes, gradients, patterns and text: no external images, no CSS classes, no `<style>` with web fonts, no filters such as blur (resvg draws them, but slowly).
- Give every `id` (gradient, pattern) a name; there is no clash with other themes, since each card is drawn alone.

To look at a card while you work, sign in and open `/dashboard/invitations/{slug}/share-card?theme=your-slug` for one of your invitations. The template is read on every request, so you only need to reload. `cargo test share_card` draws every theme's card with full and with mostly blank details.

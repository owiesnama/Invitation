import type { InjectionKey, Ref } from 'vue';

import type { Lang, MediaKind, OwnRsvp } from '@/types';

/* The two messages between the dashboard and the invitation it previews in a frame. */

/** Sent by the invitation once it can take a draft. */
export const PREVIEW_READY = 'wedding-preview-ready';

/** Sent by the dashboard with the details as they are being typed: `{ type, wedding }`. */
export const PREVIEW_DRAFT = 'wedding-preview-draft';

/** Sent by the landing page to the demo in its phone, as a visitor types: `{ type, details: DemoDetails }`. */
export const DEMO_DETAILS = 'wedding-demo-details';

/** What a visitor may try a demo with; anything blank keeps the made-up details. */
export type DemoDetails = { groom: string; bride: string; /** "YYYY-MM-DD" */ day: string };

/** Whether the page is the couple's preview, where nothing a guest does is sent. */
export const PREVIEWING: InjectionKey<boolean> = Symbol('previewing');

/** Whether the page is a theme's demo on the marketing site, with made-up details; nothing is sent there either. */
export const DEMO: InjectionKey<boolean> = Symbol('demo');

/** The language a demo opens in, its address's. Given one, the page neither reads nor remembers a guest's choice. */
export const START_LANG: InjectionKey<Lang> = Symbol('start-lang');

/** Whether guests may still send, change and take back wishes, as the server decides after the wedding day. */
export const WISHES_OPEN: InjectionKey<boolean> = Symbol('wishes-open');

/** Whether the invitation has as many wishes as its package allows, so new ones are refused. */
export const WISHES_FULL: InjectionKey<boolean> = Symbol('wishes-full');

/** The attachments the guest may send now: the package's, or none once its storage is full. A ref, as a wish refused
 * for storage reloads the page with what is left. */
export const WISH_MEDIA: InjectionKey<Readonly<Ref<MediaKind[]>>> = Symbol('wish-media');

/* The RSVP keys follow the page as it reloads after an answer, so they are refs. */

/** Whether guests may answer or change their answer: once the couple turn RSVPs on, until the wedding day ends. */
export const RSVPS_OPEN: InjectionKey<Readonly<Ref<boolean>>> = Symbol('rsvps-open');

/** Whether the invitation has as many answers as its package allows, so new ones are refused. */
export const RSVPS_FULL: InjectionKey<Readonly<Ref<boolean>>> = Symbol('rsvps-full');

/** The answer this guest gave, if any. */
export const OWN_RSVP: InjectionKey<Readonly<Ref<OwnRsvp | null>>> = Symbol('own-rsvp');

/** The name on the guest's own wish, for the RSVP form to start from. */
export const OWN_WISH_NAME: InjectionKey<Readonly<Ref<string | null>>> = Symbol('own-wish-name');

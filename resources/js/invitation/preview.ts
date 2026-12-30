import type { InjectionKey } from 'vue';

/* The two messages between the dashboard and the invitation it previews in a frame. */

/** Sent by the invitation once it can take a draft. */
export const PREVIEW_READY = 'wedding-preview-ready';

/** Sent by the dashboard with the details as they are being typed: `{ type, wedding }`. */
export const PREVIEW_DRAFT = 'wedding-preview-draft';

/** Whether the page is the couple's preview, where nothing a guest does is sent. */
export const PREVIEWING: InjectionKey<boolean> = Symbol('previewing');

/** Whether guests may still send, change and take back wishes, as the server decides after the wedding day. */
export const WISHES_OPEN: InjectionKey<boolean> = Symbol('wishes-open');

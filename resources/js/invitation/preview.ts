/* The two messages between the admin panel and the invitation it previews in a frame. */

/** Sent by the invitation once it can take a draft. */
export const PREVIEW_READY = 'wedding-preview-ready';

/** Sent by the admin panel with the details as they are being typed: `{ type, wedding }`. */
export const PREVIEW_DRAFT = 'wedding-preview-draft';

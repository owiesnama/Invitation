export type Lang = 'ar' | 'en';

export type Bilingual = Record<Lang, string>;

export type WishStatus = 'pending' | 'approved' | 'rejected';

export interface WeddingEvent {
    kind: 'ceremony' | 'celebration';
    start: string;
    end: string;
    place: Bilingual;
    address: Bilingual;
    map: string;
}

export interface Wedding {
    groom: Bilingual;
    bride: Bilingual;
    groom_family: Bilingual;
    bride_family: Bilingual;
    date: string;
    time_zone: string;
    events: WeddingEvent[];
    dress_code: Bilingual | null;
    rsvp_by: Bilingual | null;
}

export type MediaKind = 'photo' | 'audio' | 'video';

/** A photo, voice note or video attached to a wish, as the server describes it. */
export interface Media {
    kind: MediaKind;
    url: string;
    status: WishStatus;
}

/** Media a guest has picked or recorded but not sent yet. */
export interface ChosenMedia {
    kind: MediaKind;
    file: File;
}

export interface ApprovedWish {
    name: string;
    /** Absent when the guest shared only an attachment publicly. */
    message: string | null;
    created_at: string;
    media: Media | null;
}

export interface OwnWish {
    name: string;
    message: string;
    status: WishStatus;
    message_is_public: boolean;
    media_is_public: boolean;
    media: Media | null;
}

/** A wish as the admin panel receives it. */
export interface Wish {
    id: number;
    name: string;
    message: string;
    status: WishStatus;
    media_kind: MediaKind | null;
    media_status: WishStatus;
    message_is_public: boolean;
    media_is_public: boolean;
    created_at: string;
    updated_at: string;
}

/** What every theme receives. A theme decides how this looks, never what it contains. */
export interface ThemeProps {
    wedding: Wedding;
    approved_wishes: ApprovedWish[];
    own_wish: OwnWish | null;
}

/** A theme's own description, from its theme.json. */
export interface ThemeManifest {
    slug: string;
    name: Bilingual;
    description: Bilingual;
    author: string;
    /** A few colours that give a feel for the theme in the admin panel. */
    swatches: string[];
}

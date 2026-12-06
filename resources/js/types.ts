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
    message: string;
    created_at: string;
    media: Media | null;
}

export interface OwnWish {
    name: string;
    message: string;
    status: WishStatus;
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
    created_at: string;
    updated_at: string;
}

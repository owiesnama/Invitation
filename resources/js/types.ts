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

export interface ApprovedWish {
    name: string;
    message: string;
    created_at: string;
}

export interface OwnWish {
    name: string;
    message: string;
    status: WishStatus;
}

export interface Wish extends OwnWish {
    id: number;
    created_at: string;
    updated_at: string;
}

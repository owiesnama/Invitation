export type Lang = 'ar' | 'en';

export type Bilingual = Record<Lang, string>;

/** Wording the couple may leave blank (null) in either language. */
export type Wording = Record<Lang, string | null>;

/** What an invitation is for, as `Occasion` in `src/models/occasion.rs` names it. */
export type Occasion = 'wedding' | 'engagement' | 'marriage_contract' | 'graduation' | 'birthday' | 'newborn' | 'other';

/** The invitation a dashboard page is about. */
export interface InvitationSummary {
    slug: string;
    /** Where guests open it. */
    url: string;
    occasion: Occasion;
    /** In Arabic: a couple's two, or the one. */
    names: [string] | [string, string];
    state: InvitationState;
}

/** What the Overview suggests doing next, as the server names it. */
export type NextStep = 'details' | 'theme' | 'package' | 'renew' | 'publish' | 'restore' | 'wishes' | 'share' | 'keepsake';

/** An invitation as the list of invitations shows it. */
export interface InvitationCard extends InvitationSummary {
    /** "YYYY-MM-DD", once details are applied. */
    day: string | null;
    updated_at: string;
    /** Its link preview picture. */
    card_url: string;
    next: NextStep;
}

/** Who can see an invitation: only a published one, until it expires, reaches guests. */
export type InvitationState = 'draft' | 'published' | 'unpublished' | 'archived' | 'expired';

export type WishStatus = 'pending' | 'approved' | 'rejected';

/** One moment of the day, such as the ceremony, dinner or zaffa. */
export interface AgendaItem {
    title: Bilingual;
    /** "HH:MM", in the wedding's time zone. */
    start: string;
    end: string | null;
    place: Wording;
    address: Wording;
    map: string | null;
}

/** Everything the invitation says, as the couple wrote it. Any wording may be blank in either language. */
export interface Wedding {
    /** The couple, for an occasion that joins two, and only then. */
    groom?: Bilingual;
    bride?: Bilingual;
    /** Whose day it is, or what it is called, for any other occasion, and only then. */
    honoree?: Bilingual;
    groom_family: Wording;
    bride_family: Wording;
    honoree_family?: Wording;
    title: Wording;
    invite: Wording;
    blessing: Wording;
    closing: Wording;
    /** "YYYY-MM-DD" */
    day: string;
    time_zone: string;
    agenda: AgendaItem[];
    dress_code: Wording;
    rsvp_by: Wording;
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

/** The guest's own answer to whether they will come; guests never see anyone else's. */
export interface OwnRsvp {
    name: string;
    attending: boolean;
    /** The guest included; 0 when not coming. */
    guests: number;
    note: string | null;
}

/** A guest's answer as the couple's dashboard receives it. */
export interface Rsvp {
    id: number;
    name: string;
    attending: boolean;
    /** The guest included; 0 when not coming. */
    guests: number;
    note: string | null;
    created_at: string;
    updated_at: string;
}

/** The bytes an invitation's files take against its package's storage. */
export interface StorageUsage {
    used: number;
    /** The couple's photo counts with the guests' photos. */
    by_kind: { photos: number; audio: number; video: number };
    /** `null` for no limit. */
    limit: number | null;
    /** The attachments guests may send; a kind outside them is shown only if it holds files. */
    allowed_media: MediaKind[];
    /** At 80% of the limit or more, but not full. */
    near_limit: boolean;
    /** Less than a megabyte left. */
    full: boolean;
    /** Whether guests' attachments are removed after the period: retention runs and the invitation isn't kept. */
    retention: boolean;
    /** Once the period is over: from when guests' attachments will be removed, or when they were. */
    removal: { removed_from: string | null; removed_at: string | null } | null;
}

/** What the couple read of their guests' answers, over the whole invitation. */
export interface RsvpStatistics {
    answers: number;
    attending: number;
    people: number;
    declined: number;
    /** How many answers the package takes, or `null` for no limit. */
    limit: number | null;
    /** The package takes no more answers. */
    full: boolean;
    /** At 90% of the limit or more, but not full. */
    near_limit: boolean;
}

/** One page of a list, as the server's paginator sends it. */
export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    prev_page_url: string | null;
    next_page_url: string | null;
    /** Previous, the pages around this one with `null` urls for the gaps, and next. */
    links: { url: string | null; label: string; page?: number; active: boolean }[];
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
    occasion: Occasion;
    wedding: Wedding;
    approved_wishes: ApprovedWish[];
    own_wish: OwnWish | null;
    /** Where the couple's photo is served, if they added one. */
    photo: string | null;
    /** A piece from `invitation/music.ts`, `none`, or empty for the first piece. */
    music: string | null;
}

/** A theme's own description, from its theme.json. */
export interface ThemeManifest {
    slug: string;
    name: Bilingual;
    description: Bilingual;
    author: string;
    /** A few colours that give a feel for the theme in the admin panel. */
    swatches: string[];
    settings: { palettes: LookChoice[]; fonts: LookChoice[] };
}

/** A palette or font pair a theme offers; the first of each is its default. */
export interface LookChoice {
    key: string;
    name: Bilingual;
    tokens: Record<string, string>;
    /** Colours the dashboard shows for a palette; the theme's own swatches when empty. */
    swatches: string[];
}

/** The palette and font pair in effect in a theme, and the CSS custom properties they set. */
export interface Look {
    palette: string | null;
    font: string | null;
    tokens: Record<string, string>;
}

/** What a package lets an invitation use; `null` is no limit. */
export interface PackageLimits {
    themes: string[] | null;
    looks: boolean;
    music: boolean;
    wish_media: MediaKind[];
    wishes: number | null;
    rsvps: number | null;
    storage_megabytes: number | null;
    days: number | null;
}

/** A package as sold, or as it was when bought for an invitation. */
export interface PackageOffer {
    slug: string;
    name_ar: string;
    name_en: string;
    /** In the smallest unit of `currency`; 0 for a complimentary package. */
    price: number;
    /** `USD`, or `SAR` for a package granted before packages were priced in dollars. */
    currency: 'USD' | 'SAR';
    limits: PackageLimits;
    /** How many of the library's themes its limits allow. */
    themes_included?: number;
}

export interface ActivePackage extends PackageOffer {
    ends_at: string | null;
    /** Whether it ends before guests stop being able to write, 30 days after the wedding. */
    ends_before_wishes_close: boolean;
}

/** A currency prices are also shown in, approximately, beside the dollar. */
export interface ShownCurrency {
    code: string;
    ar: string;
}

/** A package on sale as the marketing site shows it, in the page's language. */
export interface PackagePrice {
    slug: string;
    name: string;
    /** In dollars: «5 دولارات» or "$5". */
    price: string;
    /** In the visitor's currency, in brackets: «(تقريباً 19 ر.س)» or "(approx. 19 SAR)"; null for dollars alone. */
    approximately: string | null;
    limits: PackageLimits;
    themes_included: number;
}

/** A package on sale, with its price as the account reads it. */
export interface PricedOffer extends PackageOffer {
    price_shown: string;
    /** How to ask for it, or null when the invitation can't take it now. */
    request: PackageRequest | null;
    /** Whether the invitation's design isn't among its themes. */
    excludes_design: boolean;
}

/** An order the invitation has yet to pay. */
export interface OpenOrder {
    id: number;
    /** Whether its last payment didn't go through. */
    failed: boolean;
    package: string;
    due_shown: string;
}

export type OrderStatus = 'pending' | 'failed' | 'cancelled' | 'paid' | 'refunded';

/** An order as its page shows it. */
export interface OrderShown {
    id: number;
    status: OrderStatus;
    /** Paid, and the package is the invitation's. */
    activated: boolean;
    /** Paid, and waiting for the platform to look at it. */
    under_review: boolean;
    package: PackageOffer;
    themes_included: number;
    due_shown: string;
    /** What the payment provider charges, in dollars. */
    charged_shown: string;
    upgrade: boolean;
    days: number | null;
    /** The name of the invitation's design when the package doesn't include it. */
    excludes_design: string | null;
    /** The payment provider's transaction, which alone is given to its checkout. */
    transaction: string | null;
}

/** What opens the payment provider's checkout in the browser. */
export interface PaddleCheckout {
    environment: 'sandbox' | 'live';
    client_token: string;
}

/** Asking the platform for a package by a message, until checkout exists. */
export interface PackageRequest {
    /** What is due: the full price, or the difference for an upgrade. */
    due_shown: string;
    upgrade: boolean;
    /** A wa.me link with the message written, or null without a WhatsApp number. */
    whatsapp: string | null;
    /** A mailto link with the same message, or null without an address. */
    email: string | null;
}

/** A theme as the marketing site's gallery and landing page show it, in the page's language. */
export interface ThemeCard {
    slug: string;
    name: string;
    description: string;
    swatches: string[];
    /** Its half-size share card, drawn with the sample details. */
    picture: string;
    /** Its demo's address. */
    demo: string;
    /** The packages that include it, cheapest first, by name; left out where the page doesn't say. */
    packages?: string[];
    in_every_package?: boolean;
}

/** One of the FAQ's questions, written on the server (`marketing::faq`) in the page's language. */
/** An invitation's link as a chat shows it. */
export interface SharedLink {
    title: string;
    summary: string;
    picture: string;
}

export interface Question {
    id: string;
    question: string;
    answer: string[];
    items?: string[];
    link?: { text: string; href: string };
}

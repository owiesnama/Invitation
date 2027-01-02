# Product requirements: invitation platform

Status: draft. The phases that deliver each requirement are in [roadmap.md](roadmap.md); progress is tracked in [backlog.md](backlog.md).

## Background

The app today is one wedding invitation, Owies & Israa's. It has a theme library of 20 designs, details the couple edit with a live preview, a share card drawn per theme, and a guest wishes wall with photo, voice and video attachments, separate privacy choices for message and attachment, and moderation. One set of details and one theme are stored for the whole site, and every user account is an administrator.

The platform lets anyone do what the couple did: pick a design, fill in their event, pay once, and send guests a link.

## Who it is for

- **Customer.** Someone hosting an event, at first a wedding and from Phase 9a other occasions, who wants a good-looking online invitation in Arabic, English or both, mostly shared over WhatsApp. They are on a phone, are not technical and pay once per event.
- **Guest.** Someone who received the link. They read the invitation, find the venue, leave a wish with an optional attachment and, later, confirm attendance. They have no account.
- **Platform owner.** Runs the business: manages customers, packages, payments, support and abuse, without touching the database.

## Goals

- A customer goes from sign-up to a published, shareable invitation with no help from us.
- Arabic first: every customer and guest screen works right-to-left in Arabic and also in English.
- Phone first: building and viewing an invitation works fully on a phone.
- One customer can never see or change another customer's data.
- Package limits and payment rules hold on the server, whatever the browser sends.
- Running costs stay low enough for one-off prices to be affordable.

## Requirements

Each requirement has an ID used in the backlog. "Must" is needed for the MVP; "Should" is planned for the MVP but can slip.

### Accounts (Phase 2)

| ID | Requirement | Priority |
| --- | --- | --- |
| ACC-1 | A customer can sign up with email and password, and must verify the email before publishing. | Must |
| ACC-2 | A customer can sign in, sign out and reset a forgotten password. | Must |
| ACC-3 | A customer can change their name, email and password. | Must |
| ACC-4 | A first-run onboarding takes a new customer to creating their first invitation. | Should |
| ACC-5 | A dashboard lists the customer's invitations with their state. | Must |
| ACC-6 | Platform administrators are separate from customers; a customer account has no admin powers. | Must |
| ACC-7 | Sign-up, sign-in and password reset are rate limited. | Must |
| ACC-8 | A customer can delete their account and its data. | Must |

### Invitations and tenancy (Phases 1 and 3)

| ID | Requirement | Priority |
| --- | --- | --- |
| INV-1 | An invitation belongs to exactly one account; an account can own several. | Must |
| INV-2 | Every customer action checks that the customer owns the invitation. | Must |
| INV-3 | A customer can create, edit, duplicate and delete invitations. | Must |
| INV-4 | A customer chooses one of the themes their package allows. | Must |
| INV-5 | A customer edits names, families, title, wording, date, time zone and schedule (title, times, place, address, map link), in Arabic and English; blank wording is hidden. | Must |
| INV-6 | A customer can adjust theme settings such as colours and fonts within what the theme allows. | Should |
| INV-7 | A customer can add images and music to an invitation. | Should |
| INV-8 | Phone and desktop previews show unsaved changes as they are typed. | Must |
| INV-9 | Drafts save, and required information is validated before publishing. | Must |
| INV-10 | Owies & Israa's invitation and all its wishes and attachments move into the platform with nothing lost. | Must |
| INV-11 | A customer chooses what they are hosting (wedding, engagement, marriage contract, graduation, birthday, newborn or another occasion) when creating an invitation, and can change it until it is first published (Phase 9a). | Must |
| INV-12 | An invitation names a couple or one person or title, as its occasion calls for, and only those names are required, in every theme and share card (Phase 9a). | Must |
| INV-13 | The builder's labels, the starter text and everything guests read follow the occasion, in Arabic and English (Phase 9a). | Must |

### Publishing (Phase 4)

| ID | Requirement | Priority |
| --- | --- | --- |
| PUB-1 | Each invitation is served at its own subdomain (`{slug}.<platform domain>`), with a slug the customer can change. | Must |
| PUB-2 | An invitation is draft, published, unpublished, archived or expired. | Must |
| PUB-3 | Only the owner can open a draft or unpublished invitation, through a private preview. | Must |
| PUB-4 | Publishing requires complete details and an active package. | Must |
| PUB-5 | Changes to a published invitation reach guests once the customer saves them for guests: today by saving the details or choosing a theme, photo or music, and from Phase 9b by updating the invitation (UX-4). | Must |
| PUB-6 | Each invitation has its own Open Graph tags and share card. | Must |
| PUB-7 | The customer can share the link to WhatsApp and copy it. | Must |
| PUB-8 | After the event guests see the invitation with its wishes, and after expiry a closed notice (`Closed.vue`), as decided in Phase 4 (P4-7). | Must |

### Packages and payments (Phases 5 and 6)

| ID | Requirement | Priority |
| --- | --- | --- |
| PAY-1 | Packages have a price and currency and are bought once per invitation. | Must |
| PAY-2 | A package sets available themes, customization, storage and media limits, guest and RSVP limits, and validity period. | Must |
| PAY-3 | The package as bought is stored with the purchase and doesn't change if the package is later edited. | Must |
| PAY-4 | One server-side check decides what an invitation may use. | Must |
| PAY-5 | A customer can upgrade to a bigger package and pay the difference. | Should |
| PAY-6 | Checkout creates an order; the package activates only after the provider's verified confirmation. | Must |
| PAY-7 | Repeated or out-of-order payment events don't activate twice or undo a later state. | Must |
| PAY-8 | An interrupted checkout can be resumed or retried. | Must |
| PAY-9 | The customer sees their purchases and receipts. | Must |
| PAY-10 | An administrator can activate a package manually, and the action is logged. | Must |
| PAY-11 | Refunds, cancellations and expiry follow written rules. | Must |
| PAY-12 | The customer can ask for a package from the invitation, told what happens next, and nothing claims automatic payment before checkout exists. Once checkout exists (Phase 6), they see each step of buying and its state (pending, paid, failed, cancelled, refunded) in plain words; a request is a message until then, so it has no state to show. | Must |

### Guests (Phase 7)

| ID | Requirement | Priority |
| --- | --- | --- |
| GST-1 | Guests keep everything they have today: wishes, attachments, separate privacy for each, editing their own wish, and moderation by the customer. | Must |
| GST-2 | Guests can RSVP with attendance and a guest count. | Must |
| GST-3 | The customer sees RSVP and wish statistics. | Must |
| GST-4 | The customer can filter, search and page through wishes and RSVPs. | Should |
| GST-5 | The customer can export guest data as CSV. | Should |
| GST-6 | A guest's session in one invitation gives nothing in another. | Must |

### Media (Phase 8)

| ID | Requirement | Priority |
| --- | --- | --- |
| MED-1 | Files are stored per invitation. | Must |
| MED-2 | Upload size and total storage per invitation follow the package. | Must |
| MED-3 | Uploaded files are validated by content, not only by name. | Must |
| MED-4 | Private attachments are served only to the owner. | Must |
| MED-5 | Replaced, deleted, orphaned and expired files are removed. | Must |
| MED-6 | The customer sees how much storage they use. | Should |

### Marketing (Phase 9)

| ID | Requirement | Priority |
| --- | --- | --- |
| MKT-1 | A landing page, a template gallery and live demo invitations. | Must |
| MKT-2 | A pricing page comparing packages. | Must |
| MKT-3 | FAQ, contact and support details. | Must |
| MKT-4 | Terms of service, privacy policy and refund policy. | Must |
| MKT-5 | Arabic and English versions of every public page. | Must |
| MKT-6 | SEO tags and conversion tracking. | Should |

### Product experience (Phases 9 and 9b)

From the [UX and identity audit](audits/2027-01-ux-audit.md) of 1 January 2027.

| ID | Requirement | Priority |
| --- | --- | --- |
| UX-1 | The platform has an identity of its own, apart from the invitations' themes, and its text and controls meet WCAG 2.2 AA contrast with 44 px targets. | Must |
| UX-2 | Each invitation's dashboard is arranged by task (overview, design, guests, RSVPs, package, settings) and opens on what its state calls for; the list of invitations shows each one's picture, date, state and next step. | Must |
| UX-3 | The builder leads a new invitation step by step, marks what is required, shows each design as it looks, and says whether the draft is saved. | Must |
| UX-4 | Nothing guests see changes until the customer publishes or updates the invitation. | Must |
| UX-5 | Sample details look like samples and can't be published. | Must |
| UX-6 | After the event, guests see a keepsake that leads with the guestbook. | Should |
| UX-7 | Guests choose explicitly, for their message and their attachment apart, whether it is public, with nothing preselected, before sending (decided 2027-01-01). | Must |
| UX-8 | The customer picks the time zone by city; choosing the guests' languages waits with Arabic-only invitations (P9b-12, deferred). | Should |

### Administration (Phase 10)

| ID | Requirement | Priority |
| --- | --- | --- |
| ADM-1 | Administrators view and manage customers, invitations, packages and prices. | Must |
| ADM-2 | Administrators view orders and payments and issue refunds and cancellations. | Must |
| ADM-3 | Administrators grant entitlements manually. | Must |
| ADM-4 | Administrators suspend accounts and invitations and act on abuse reports. | Must |
| ADM-5 | Storage usage and basic business numbers are visible. | Should |
| ADM-6 | Every administrator action is recorded in an audit log. | Must |

## Non-functional requirements

| ID | Requirement |
| --- | --- |
| NFR-1 | Isolation: automated tests prove one account can't read or change another's invitations, wishes, media, orders or previews. |
| NFR-2 | Security: authorization on every route, CSRF protection, verified payment webhooks, rate limits on public forms. |
| NFR-3 | Localization: Arabic (right-to-left) and English on every customer and guest screen. |
| NFR-4 | Phones: every customer and guest screen works at 360px wide with no horizontal scrolling. |
| NFR-5 | Performance: a published invitation's first page load is under 2 seconds on a mid-range phone on 4G. |
| NFR-6 | Reliability: daily backups with a restore tested before launch. |
| NFR-7 | Privacy: guest data is visible only to the invitation's owner and administrators, kept for a stated period, and deleted with the account. |
| NFR-8 | Quality: every feature has automated tests, and CI (format, lint, tests, typecheck, build) passes before merging. |

## MVP is ready when

- A customer registers without an administrator.
- A customer creates, customizes and privately previews an invitation.
- A customer buys a package with a one-time payment, and a successful payment activates the right entitlements.
- A customer publishes and shares a unique invitation URL.
- Guests open the invitation and leave wishes and RSVPs.
- Customers manage their own invitations and guest content.
- No customer can reach another customer's private data.
- Package limits are enforced on the server.
- The platform owner manages customers, purchases and support issues.
- The main customer journeys are covered by automated tests.

## Out of scope for the MVP

Recurring subscriptions, native mobile apps, drag-and-drop page builders, a third-party template marketplace, white-label reseller accounts, custom domains per customer, team collaboration, microservices, a database per tenant, AI-generated designs and marketing automation.

## Decisions

### Each invitation has its own subdomain (decided 2026-12-11)

A published invitation lives at `{slug}.<platform domain>`, for example `owies-israa.<platform domain>`. The bare domain has the marketing site (Phase 9; a plain home page until then), the customer dashboard at `/dashboard` and the platform owner's administration at `/admin`. The home page links to the dashboard when the customer is signed in.

What follows from it:

- DNS needs one wildcard record (`*.<platform domain>`) and the server one wildcard TLS certificate, which Let's Encrypt only issues through a DNS challenge, so the DNS provider must offer an API the certificate tool supports.
- The app finds the invitation from the request's host, not its path. Every route and every generated URL (share card, attachments, Open Graph tags) uses the invitation's own host.
- Session cookies stay host-only by default, so a guest's session on one invitation is never sent to another (GST-6). The dashboard's sign-in cookie belongs to the bare domain only and is never sent to invitation hosts.
- Slugs follow DNS rules: lowercase letters, digits and hyphens, 3 to 63 characters, not starting or ending with a hyphen. Reserved names (`www`, `app`, `admin`, `api`, `mail`, `static`, `assets` and similar) can't be taken.
- Changing a slug changes the link guests already have, so the old subdomain redirects to the new one for a period.
- In development, `{slug}.localhost` reaches the local server in current browsers with no hosts-file change.

### The platform gets a new domain; Owies & Israa's invitation keeps its own (decided 2026-12-11)

The platform will run on a new domain, not yet registered. Nothing in the code names it: it comes from `APP_URL`, and development uses `localhost`, so Phase 1 to 3 don't wait for it.

Owies & Israa's invitation stays at its current address. After the Phase 1 migration it is an ordinary invitation in the platform, and the app also answers its current domain by mapping that host to it. This one mapping is the only exception to "no custom domains" in the MVP; the current domain is added to the trusted hosts.

## Open decisions

| Decision | Needed by | Options |
| --- | --- | --- |
| Platform domain name | Before the first public deploy (Phase 4) | Decided: `marhab.app`, with DNS on Cloudflare, whose API Let's Encrypt's DNS validation supports. |
| Database for production | Phase 1, reviewed in 11 | Stay on SQLite, or move to PostgreSQL or MySQL before customers arrive. |
| Payment provider | Before Phase 6 | Decided on 2027-01-01: Paddle (Paddle Billing), the merchant of record; the currency it charges Saudi buyers, the payment methods and the refund window it accepts are confirmed in the [Phase 6 plan](phases/phase-6.md). |
| Packages and prices | Phase 5 | Decided: Basic, Standard and Premium at 5, 15 and 25 USD, priced and charged in US dollars and shown approximately in 12 Gulf and North African currencies (the owner's decision of 2027-01-02, [Phase 6 plan](phases/phase-6.md#revision-of-2027-01-02-dollar-prices-the-catalog-and-the-visitors-currency)); first sold at 99, 199 and 349 SAR ([Phase 5 plan](phases/phase-5.md)). |
| After the event | Phase 4 | Keep the invitation readable, or show a closed notice, and for how long. |
| Media storage | Phase 8 | Decided: a private Cloudflare R2 bucket, served only through the app (#29); guests' attachments removed 90 days after the period ends, only after a delivered notice at least 14 days before, built and switched off until Phase 11's mailer ([plan](phases/phase-8.md)). |

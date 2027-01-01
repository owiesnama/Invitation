# Roadmap

This turns the single-wedding invitation into a self-service platform where customers create, pay for, publish and manage their own invitations. The product requirements are in [prd.md](prd.md); the work items and their status are in [backlog.md](backlog.md). The [UX and identity audit](audits/2027-01-ux-audit.md) of the live product (1 January 2027) is folded into Phases 6, 9 and 9b; the backlog maps each of its findings to an item.

## How we work

- Keep the current stack: Laravel for Rust, Vue, Inertia and Tailwind. Change what exists only where the platform needs it.
- One application, one database. Every customer-owned row carries its owner, and the server checks ownership on every request.
- Business rules (ownership, package limits, publishing) are enforced on the server, never only in the browser.
- Small pull requests, each with tests, each reviewable on its own.
- No new dependency without a reason written in the pull request.
- Work only on the current phase. Nothing from a later phase is built early.
- Owies & Israa's invitation is live. It and its guest wishes must keep working through every phase.

### Branches

All platform work goes into the `saas` branch, not `main`. Pull requests target `saas` (or stack on one another and land in `saas` in order). `main` stays what is deployed until the platform is ready to replace it.

### Each phase

1. Inspect what the repository already does.
2. List what exists, what is missing and what the phase depends on.
3. Write a technical plan: modules, database changes, routes and interfaces affected.
4. Write acceptance criteria and test scenarios.
5. Split the plan into small pull requests and add them to the backlog.
6. Get approval before writing code.
7. Build the approved scope.
8. Run the checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run build`.
9. Record decisions and known limitations in the phase's notes.
10. Review the finished phase before planning the next.

When a requirement is unclear or a decision is hard to undo, write down the options and their trade-offs and decide before building.

## Phases

| # | Phase | Goal | Status |
| --- | --- | --- | --- |
| 0 | Repository stabilization | A tested baseline with the open work merged into `saas` | Done |
| 1 | Invitation domain and multi-tenancy | Many invitations in one app, each owned by an account and isolated from the others | Done |
| 2 | Customer accounts | Customers sign up, sign in and manage their account without help | Done |
| 3 | Invitation builder | Customers create and customize a whole invitation in the app | Done ([plan](phases/phase-3.md)) |
| 4 | Publishing and lifecycle | Invitations are previewed privately, published at their own URL, shared and expire | Done ([plan](phases/phase-4.md)) |
| 5 | Packages and entitlements | Paid packages decide what each invitation may use, enforced in one place | Done ([plan](phases/phase-5.md)) |
| 6 | Payments and checkout | Customers pay once and their package activates only after verified payment | Not started ([plan](phases/phase-6.md), awaiting approval); the provider is Paddle |
| 7 | Guests and event management | RSVPs, guest counts, statistics and exports on top of today's wishes | Done ([plan](phases/phase-7.md)) |
| 8 | Media and storage | Uploads are isolated per invitation, limited, cleaned up and affordable | All done but enforcing the audio and video checks, which waits for the owner's phone recordings and a release's logs ([plan](phases/phase-8.md)) |
| 9 | Platform identity, dashboard and marketing site | The platform has its own look, each invitation's dashboard is arranged by task, and a public site lets customers discover templates and prices and buy | Done ([plan](phases/phase-9.md)); the public site goes live once the owner approves the policies ([Production, step by step](phases/phase-9.md#production-step-by-step)) |
| 9a | Occasions beyond weddings | Customers choose what they are hosting, and the builder, invitation and dashboard speak of it, with one name or two | In progress ([plan](phases/phase-9a.md)): خطوبة and عقد قران merged into `saas`; تخرج, عيد ميلاد, مولود / عقيقة and مناسبة أخرى in review; the public site next |
| 9b | Guided builder and guest journey | Couples build and publish without guessing, nothing reaches guests unasked, and guests know what they share | Not started ([plan](phases/phase-9b.md), approved 2027-01-01) |
| 10 | Platform administration | The owner runs the business without opening the database | Not started |
| 11 | Production readiness | Security, backups, monitoring and a limited beta launch | Not started |

The phases are built in the order 8, 9, 6, 9a, 9b, 10, 11 (decided on 2027-01-01; 9a added the same day, before 9b so that the guided builder is built once for every occasion, and started the same day at the owner's request, ahead of the rest of 6): Phase 6 follows Phase 9, so checkout closes the audit's M-02 before the guided builder; until then the closed beta continues, with packages asked for from the dashboard and granted with `package:grant`.

### Phase 0: Repository stabilization

Get a stable baseline before any platform work.

- Review the open pull requests and settle their order.
- Merge the guest privacy work (#5) and the theme engine (#6, #7) into `saas`.
- Check the tests and CI, and pin the Rust version the framework needs.
- List the single-event assumptions that Phase 1 has to remove.
- Write down and test how to back up and restore the live database and attachments.

Done when: `saas` holds all open work, CI passes on it, and the Phase 1 checklist and backup procedure exist.

### Phase 1: Invitation domain and multi-tenancy

Remove the single-event design.

- An `invitations` table holding what `settings` holds today: details, theme and share card.
- Each invitation belongs to an account; an account can have several.
- Wishes and their attachments belong to an invitation.
- Routes find the invitation from the request's subdomain, and every query is scoped to it.
- Ownership checks on every customer action.
- A guest's session, attachments, cache keys and background jobs are kept per invitation.
- A migration moves the live wedding and every wish and attachment into the first invitation, with nothing lost.
- Tests proving one invitation's data can't be read or changed through another.

Done when: several invitations run side by side in one app and the cross-invitation tests pass.

### Phase 2: Customer accounts

- Sign up, sign in and sign out.
- Email verification and password reset.
- Account settings and a first-run onboarding.
- A dashboard listing the customer's invitations.
- Customer permissions kept apart from platform administrator permissions.
- Rate limits and other protection on sign-in, sign-up and reset.

Done when: a customer can register and reach only their own workspace without anyone's help.

### Phase 3: Invitation builder

- Create, edit, duplicate and delete invitations.
- Choose a theme.
- Edit names, dates, places, schedule and wording, in Arabic and English.
- Theme settings such as colours and fonts, within what each theme allows.
- Images and music for the invitation.
- Phone and desktop previews.
- Drafts that save and validate required information.
- Every theme works with any invitation's data.

Structured forms are enough; a drag-and-drop editor is out of scope.

Done when: a customer builds a complete invitation in the app.

### Phase 4: Publishing and lifecycle

- Each invitation at its own subdomain, with an editable slug and a redirect from the old one.
- States: draft, published, unpublished, archived and expired.
- Private previews that only the owner can open.
- Publishing only when the invitation is eligible (details complete, package active).
- Editing a published invitation.
- Open Graph tags and a share card per invitation.
- WhatsApp and social sharing.
- What guests see after the event and after expiry.
- Unpublished invitations are unreachable to anyone but the owner.

Done when: an invitation can be previewed, published, shared and retired safely.

### Phase 5: Packages and entitlements

- Packages with a price and currency, bought once.
- Each package sets the themes, customization options, storage and media limits, guest and RSVP limits, and validity period.
- The package as bought is stored with the purchase and never changes afterwards.
- One place in the code decides what an invitation is entitled to.
- Activation and upgrades.
- Rules for refunds, cancellation and expiry.

No recurring subscriptions.

Done when: every limit in a package is enforced on the server.

### Phase 6: Payments and checkout

- Checkout, orders and payment records.
- The chosen payment provider, with webhook signatures verified.
- Duplicate and out-of-order payment events handled safely.
- Payment states: pending, succeeded, failed, cancelled and refunded.
- A package activates only after a verified payment.
- Recovery from an interrupted checkout.
- Purchase history and receipts.
- Manual activation by an administrator.
- Reconciliation and a view of payment problems.
- The journey the customer sees (audit M-02): choose a package, review the exact fee and what it includes, pay, see the package active, then publish; with the pending, failed, cancelled, refunded and retry states each shown in plain words. Checkout replaces Phase 9's request button («اطلب هذه الباقة»), and the pages stop describing a manual step only once checkout is deployed and tested.
- A request for a package becomes an order: until then requests are messages (Phase 9, P9-9), and nothing claims automatic payment.
- Built after Phase 9 and before Phase 9b. The audit's M-02 stays open as a P0 until this phase is released.

Choosing the payment provider is a separate business and technical decision, made before this phase starts. Decided on 2027-01-01: Paddle (Paddle Billing, as merchant of record). The plan is [phases/phase-6.md](phases/phase-6.md).

Done when: a customer can pay and publish without anyone stepping in.

### Phase 7: Guests and event management

- Keep the wishes, attachments, their separate privacy choices and moderation.
- RSVPs with attendance and guest counts.
- Guest statistics for the customer.
- Filtering, pagination and search.
- Guest data export.
- A better guest experience on phones.
- Everything respects ownership and package limits.

Done when: customers manage wishes and attendance from their dashboard.

### Phase 8: Media and storage

- Object storage, if the evaluation shows it is needed.
- Files stored per invitation or account.
- Upload size and total storage limits.
- Media validation.
- Private media unreachable without permission.
- Reliable replacement and deletion, and cleanup of orphaned and expired files.
- A retention policy.
- Storage usage shown to the customer.
- Compression where it pays for itself.

Done when: media is isolated, secure and its cost is predictable.

### Phase 9: Platform identity, dashboard and marketing site

- A platform identity apart from the invitation themes: tokens, type and components that pass contrast, 44 px controls, and a shell; no invitation changes (audit M-12).
- Each invitation's dashboard in tabs (Overview, Design, Guests, RSVP, Package, Settings), opening on what its state calls for; a real list of invitations; the account in sections (M-04, M-05, M-15).
- A way to ask for a package from the dashboard, with the next step said, until checkout (M-02).
- Landing page, built in the new look and honest about the closed beta while sign-up is closed (M-01), template gallery and live demo invitations.
- Pricing and package comparison.
- FAQ, contact and support.
- Terms of service, privacy policy and refund policy.
- Arabic and English.
- SEO and conversion tracking.

Done when: the platform looks like Marhab without changing any invitation, couples find each task in their invitation's tabs, and a visitor can find, understand and buy the product alone.

### Phase 9a: Occasions beyond weddings

Named "9a" so that no later phase or item id changes. Built after Phase 6 and before Phase 9b ([plan](phases/phase-9a.md)).

- «نوع المناسبة» chosen first: زفاف, خطوبة, عقد قران, then تخرج, عيد ميلاد, مولود / عقيقة and مناسبة أخرى.
- Two name layouts, a couple or one name, in the details, every theme and every share card.
- Labels, starter text, guests' messages, titles and link previews by occasion.
- The public site and policies widened once the one-name occasions work.

Done when: someone hosting any of the seven creates and publishes an invitation that never calls it a wedding when it isn't one, and every existing wedding looks as it did.

### Phase 9b: Guided builder and guest journey

Named "9b" so that Phases 10 and 11 and their item ids keep their numbers. Built after Phase 9a, once a staging site exists (P9b-14).

- A builder in steps (essentials, design, content, guest options, review) with real theme pictures, required fields marked and the draft's state always visible (M-06, M-07).
- One editing model: the design, photo, music and details wait in a draft until the couple publish or update (M-08).
- Sample details that look like samples and can't be published (M-09).
- Guests must choose whether their message and attachment are public before sending, nothing preselected, on every invitation, and a review queue the couple see first (M-11).
- Time zones by city (M-13); Arabic-only invitations deferred (P9b-12); a clearer RSVP page (M-14) and guests' lists (M-15).
- A keepsake after the wedding that leads with the guestbook, Owies & Israa's page included once the owner has seen it, their guestbook kept open (M-10), and a first screen with names, date and the way to answer in every theme (M-16).
- An end-to-end gate on staging with a disposable account, paying through Phase 6's sandbox.

Done when: a new couple build, review and publish alone, nothing reaches guests without an explicit publish or update, and the gate passes.

### Phase 10: Platform administration

- An administrator dashboard.
- Customers, invitations, packages and prices.
- Orders, payments, refunds and cancellations.
- Manual entitlements.
- Storage usage.
- Abuse reports, moderation and suspension of accounts or invitations.
- Operational analytics and an audit log of administrator actions.

Done when: the owner runs the platform through the admin interface.

### Phase 11: Production readiness

- Review the database choice and production configuration.
- Security and authorization review, including tenant isolation.
- Check payment and entitlement integrity.
- Rate limits, error monitoring and structured logs.
- Background jobs and scheduled tasks configured.
- Backups with a tested restore.
- Deployment and rollback procedures.
- Phone and browser testing.
- End-to-end tests for the main customer journeys.
- Privacy, data retention and account deletion.
- Capacity and running cost checked.
- A limited beta.

Done when: the MVP can take paying customers.

## Out of scope for the MVP

Recurring subscriptions, native mobile apps, drag-and-drop page builders, a third-party template marketplace, white-label reseller accounts, custom domains per customer, team collaboration, microservices, a database per tenant, AI-generated designs and marketing automation. Each can be reconsidered once there is demand.

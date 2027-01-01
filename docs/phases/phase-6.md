# Phase 6 plan: payments and checkout

Status: written on 2027-01-01, awaiting approval. Covers backlog items P6-1 to P6-9 and requirements PAY-5 to PAY-12; the provider is Paddle (Paddle Billing), chosen by the owner on 2027-01-01 (P6-1).

The goal is that a couple can pay for a package online and publish without anyone stepping in, and that a package activates only after Paddle's verified confirmation.
- **Paddle is the merchant of record.** Paddle sells the package to the couple on Marhab's behalf: it takes the payment, charges and remits the sales tax (VAT), issues the receipt and invoice, handles chargebacks, and pays Marhab out. So Paddle, not Marhab, is the seller on the couple's statement and receipt, and it receives the buyer's payment and address details directly.
- **One-time purchases only.** A package is bought once per invitation (PAY-1), an upgrade pays the difference (PAY-5), and nothing recurs: no Paddle subscription is ever created.
- **The rules stay where Phase 5 put them.** `Entitlement::quote` decides what can be bought and for how much, `Entitlement::grant_as_quoted` activates it, `Allowance` decides what it includes. Checkout adds an order in front of them, and nothing else.

There is no tenancy framework, no microservice, no payment SDK and no new abstraction layer: one table of orders, one of received events, a small Paddle client in `src/support/paddle.rs`, a webhook handler, and the Package tab's new buttons.

## What exists today

| Today | Where |
| --- | --- |
| Three packages, Basic, Standard and Premium, at 99, 199 and 349 SAR, stored as halalas; prices shown approximately in 11 currencies at `exchange_rates`; nothing is ever charged | `src/models/package.rs`, `src/support/money.rs`, `src/models/exchange_rate.rs` |
| `Entitlement::quote` says what granting a package would do (full price, an upgrade for the difference, a new period after a lapse, or refused: not an upgrade, complimentary); `grant_as_quoted` grants exactly what was quoted or refuses with `Changed`; the partial unique index keeps one active entitlement per invitation | `src/models/entitlement.rs` |
| An entitlement's `source` is `manual` or `complimentary`, a text column (Phase 5 named `order` for this phase); `paid` is in halalas; `note` says who granted it and why | `src/models/entitlement.rs`, `database/migrations/2027_01_01_000001_create_entitlements_table.rs` |
| `package:grant`, `package:end` (refunded or cancelled, which unpublishes and deletes nothing) and `package:list` are the operator's only tools; each logs a line | `src/console/packages.rs` |
| The Package tab lists what `quote` allows, each with «اطلب هذه الباقة»: a WhatsApp or email link with the package, the invitation's address and the amount due, from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL`; nothing is stored. The dashboard is being released without a WhatsApp number (the owner's choice of 2027-01-01), so the tab shows the email link if `SUPPORT_EMAIL` is set, or «سنضيف هنا قريباً طريقة التواصل معنا لطلب باقة.» | `src/support/package_requests.rs`, `Dashboard/lifecycle/PackageRequests.vue`, `Dashboard/Package.vue`, `dashboard/packages.rs` |
| The Overview's next step («اطلب باقة», «اطلب باقة جديدة»), the list's card («اطلب باقة لتنشرها»), the RSVP limit's and full storage's «رقِّ باقتك» all lead to the Package tab | `Dashboard/Overview.vue`, `InvitationCard.vue`, `RsvpLimitNotice.vue`, `lifecycle/StoragePanel.vue` |
| Pages that say there is no online payment and packages are activated by hand: pricing («There is no online payment yet…» and the steps), the FAQ's "How do we pay for a package now?", the landing page's "you ask for a package", the terms' "Packages and payment", the refund policy ("Until online payment exists…", how money is paid back), the privacy policy (no payment processor among the services); pricing's `Product` structured data says `InStock` though packages are asked for | `Marketing/Pricing.vue`, `marketing/faq.rs`, `Marketing/Landing.vue`, `resources/legal/*.json`, `marketing/pricing.rs` |
| The refund rule, written in the README, `packageRules.refund`, the refund policy and the FAQ: in full within 7 days of activation if the invitation was never published, otherwise at the operator's discretion | `resources/js/packages.ts`, `resources/legal/refunds.json` |
| All three policies are drafts (`approved: false`, owner markers left); `legal:check` fails on them and stops `deploy/forge-deploy.sh`'s deploy of the public site until the owner approves | `resources/legal/`, `src/console/legal_check.rs` |
| `/admin` is a placeholder page for `admin` accounts | `src/http/handlers/admin.rs` |
| `src/routes/api.rs` is empty; the `api` group is stateless and skips CSRF (`docs/csrf.md`) | `src/routes/api.rs` |
| Production runs `QUEUE_CONNECTION=sync` and `MAIL_MAILER=log`; the scheduler runs every minute (`deploy/schedule.sh`) | `deploy/production.env.example` |
| The framework has an HTTP client with fakes (`laravel::http::client`, `client::fake()`, `docs/http-client.md`) and gives a handler the exact body with `request.content()` for a webhook's signature (`docs/requests.md`). Its HMAC-SHA256 helper (`crypt::hmac`) is crate-private in 0.7.0, so it can't be used | framework 0.7.0 |
| No staging site: P9b-14 is planned for before Phase 9b | `docs/phases/phase-9b.md` |

## Not in this phase

- **Subscriptions**, saved cards, coupons, discounts, bundles for several invitations, and downgrades.
- **The administrator's screens** for orders, payments and refunds (ADM-3) are Phase 10; this phase gives the operator console commands, as Phase 5 did.
- **Our own emails** about payments: Paddle emails the receipt; Marhab's mailer is still `log` until Phase 11.
- **Staging itself** (P9b-14) is the owner's infrastructure step; this plan says where it fits (see [Testing without staging](#testing-without-staging)).
- **A Paddle SDK.** There is no official Rust one; the few calls are made with the framework's HTTP client.

## Paddle facts this plan relies on

Checked on 2027-01-01 through search results quoting Paddle's documentation (developer.paddle.com and paddle.com's help centre; the pages themselves couldn't be opened from this environment, which doesn't allow those hosts). Each is confirmed again in the sandbox in pull request 2 before anything depends on it, and the ones marked "to verify" decide a choice below.

| Fact | Source | State |
| --- | --- | --- |
| Webhooks carry `Paddle-Signature: ts=<unix>;h1=<hex>`; `h1` is HMAC-SHA256, keyed by the destination's secret key (`pdl_ntfset_…`), of `ts`, a colon and the raw body; while a secret rotates there can be two `h1` values; the SDKs reject a `ts` older than 5 seconds by default | developer.paddle.com/webhooks/signature-verification | Verified (search) |
| A transaction goes `paid` when the payment is captured and `completed` once Paddle's processing ends, usually within a second; `transaction.completed` "includes everything you need for provisioning" | developer.paddle.com/webhooks/transactions/transaction-paid, …/transaction-completed, changelog 2023 | Verified (search) |
| Other events: `transaction.created`, `.ready`, `.updated`, `.billed`, `.payment_failed`, `.canceled`, `.past_due`, `.revised` | developer.paddle.com/webhooks/transactions | Verified (search) |
| Paddle.js v2 loads from `https://cdn.paddle.com/paddle/v2/paddle.js`, is initialised with a client-side token, and `Paddle.Checkout.open({ transactionId })` opens the checkout for a transaction the server made, whose items the browser can't change; `displayMode` defaults to overlay | developer.paddle.com/build/transactions/pass-transaction-checkout, …/paddle-js/methods/paddle-checkout-open | Verified (search) |
| The API is `https://api.paddle.com`, the sandbox `https://sandbox-api.paddle.com`, both with a bearer API key | Paddle's OpenAPI spec, developer.paddle.com/api-reference | Verified (search) |
| Refunds are adjustments (`POST /adjustments`, `action: refund`, `type: full` or items for a partial one), only on a completed transaction; live refunds start `pending_approval` and wait for Paddle; the sandbox approves them every ten minutes; `adjustment.created` and `adjustment.updated` report them; one pending adjustment per transaction at a time | developer.paddle.com/build/transactions/create-transaction-adjustments | Verified (search) |
| Each live domain and subdomain used for checkout needs Paddle's approval, in the dashboard (Checkout › Website approval), reviewed against the terms and Acceptable Use Policy, often at once and otherwise in about 5 to 7 business days; the sandbox needs none. The terms, refund policy and privacy policy must be reachable from the site's navigation | paddle.com/help/start/account-verification/what-is-domain-approval, developer.paddle.com/api-reference/checkout-domains | Verified (search) |
| Paddle's seller guidance asks for a refund window of 14 to 90 days; "all sales final" or less than 14 days fails review (a Paddle developer page; an older handbook said 30 days) | developer.paddle.com (seller-policies guidance), paddle.com seller handbook | **To verify** with Paddle for this account: it decides [the refund rule](#decisions-to-confirm) |
| Saudi Arabia is a country Paddle sells to, listed with USD as its currency for automatic price conversion and tax "exclusive" by default | developer.paddle.com/concepts/sell/supported-countries-locales | Verified (search), the table fragment only |
| **Whether SAR is a currency Paddle charges in.** The search results never showed SAR on Paddle's currency list, and Saudi Arabia's entry names USD | developer.paddle.com/concepts/sell/supported-currencies, `GET /currencies` | **To verify**: pull request 2 calls the sandbox's currency list; the plan assumes USD until then |
| mada, Apple Pay, Google Pay and STC Pay. Paddle's help lists mada among card types and Apple Pay (Safari, HTTPS) and Google Pay as available almost everywhere; a third party says Paddle doesn't route mada. Nothing was found on STC Pay | paddle.com/help (payment methods), developer.paddle.com/concepts/payment-methods | **To verify** with Paddle for Saudi buyers; STC Pay assumed unavailable |
| Balances and payouts are in USD, EUR, GBP, AUD or CAD; bank transfers in EUR, GBP and USD; the owner's payout country must be one Paddle pays | developer.paddle.com/concepts/sell/supported-currencies, paddle.com/help (payouts) | **To verify** for the owner's bank and country |
| A transaction can carry non-catalog items (a price, and possibly a product, given in the request rather than saved in the catalog), `custom_data`, and a price's `tax_mode` (tax included or added); `GET /transactions/{id}/invoice` gives a temporary link to the invoice PDF | developer.paddle.com/api-reference/transactions | **To verify** in the sandbox: whether a non-catalog product is allowed, whether `tax_mode: internal` is honoured for Saudi buyers, and when an invoice exists |
| Webhook retries: how often and for how long Paddle retries an answer other than 2xx, and its sending IP addresses | developer.paddle.com/webhooks | **To verify**; the plan doesn't depend on them, as reconciliation catches a lost event |
| Fees (public pricing: about 5% plus 50 US cents a transaction) and whether wedding invitations, a digital service, fit the Acceptable Use Policy | paddle.com/pricing, paddle.com/support/aup | **To verify** by the owner while opening the account |

## Design

### Orders (P6-2, PAY-6)

- **An `orders` table**, one row each time a couple starts paying for a package for an invitation. Each row records:
  - the account (`user_id`) and the invitation (`invitation_id`, set to null if the invitation is deleted) with its address as it was (`invitation_address`), so the purchase history survives deleting the invitation (PAY-9);
  - the package and **the quote**: the package's snapshot as JSON, what is due in SAR halalas (`due`, the full price or the upgrade's difference), the entitlement it replaces and why (`replaces_id`, `replaces_reason`: `upgraded` or `lapsed`), the period's start and end as quoted;
  - **what Paddle charges**: `charged_amount` in the charge currency's smallest unit and `charged_currency` (see [Currency](#currency));
  - Paddle's transaction id (`paddle_transaction_id`, unique) and the checkout's address Paddle gives it;
  - `status`: `pending`, `failed`, `cancelled`, `paid` or `refunded` (the roadmap's "succeeded" is `paid`, PAY-12's word);
  - `status_at`: the time of the Paddle event or reading that set the status, to order events (see [Out of order](#duplicate-and-out-of-order-events-p6-4-pay-7));
  - `entitlement_id` once activated, `refunded` (halalas refunded, for a partial refund), and `problem`, a short code when a paid order couldn't be activated (see [Problems](#reconciliation-and-problems-p6-8-pay-11));
  - timestamps.
- **`Order` in `src/models/order.rs`**, with its factory and policy (a couple sees only their own orders, as `InvitationPolicy` does). The statuses and which change is allowed are one function, `Order::may_become`, tested on its own.
- **One open order per invitation.** A partial unique index, in raw SQL as Phase 5's was: `CREATE UNIQUE INDEX orders_open ON orders (invitation_id) WHERE status IN ('pending', 'failed')`. Starting another cancels the open one first (and its Paddle transaction, see [Recovery](#interrupted-checkout-p6-5-pay-8)).
- **`EntitlementSource::Order`**, and an entitlement activated by an order names it in its note («Order 42, Paddle txn_…»); `orders.entitlement_id` links them. `paid` on the entitlement stays the SAR amount due, as today.
- **Deleting:** deleting an invitation keeps its orders with the invitation unset (the history and the refund path need them); deleting an account deletes its orders, as everything else of the account goes, while Paddle keeps the transaction, receipt and tax record it must keep as the seller. An open order is cancelled with Paddle before its invitation or account goes, best-effort and logged.

### Currency

Packages stay priced in SAR halalas, the price of record: every quote, upgrade difference and refund rule is in SAR, as Phase 5 decided.

- **If Paddle charges in SAR** (to verify in pull request 2), the order charges `due` in SAR as is, and nothing below applies.
- **Otherwise, in US dollars at the riyal's peg.** SAR is pegged at 3.75 to the US dollar by the Saudi Central Bank, so the conversion is fixed, like the Gulf rates in `exchange_rates`, not a market rate: `charged_amount = round(due × 4 / 15)` cents, in integers, in `money::charged`, the only place it is computed. Basic is 26.40 USD, Standard 53.07 and Premium 93.07; Basic to Standard 26.67, Standard to Premium 40.00.
- **The pages say so plainly.** Wherever a fee is stated before paying (the order's review and the Package tab's button), it reads «99 ر.س، تُدفع 26.40 دولاراً أمريكياً عبر Paddle» (English on the pricing page: "99 SAR, paid as 26.40 USD through Paddle"), with the approximate account currency beside it as today. Pricing and the terms say packages are priced in Saudi riyals and charged in US dollars at the fixed rate of 3.75. Nothing says SAR is charged while USD is.
- **Tax.** As merchant of record Paddle adds or takes the buyer's sales tax (15% VAT in Saudi Arabia). The recommendation is prices **including tax** (`tax_mode: internal`), so the amount the pages state is what the couple pays and Paddle takes the tax out of it; the pages say «شامل الضريبة» / "tax included". If Paddle can't honour that for a country, the review page says the total Paddle shows may add tax, and the decision is revisited.
- **Card currency.** A Saudi card paying in USD may see its bank's conversion fee; the review page says the bank may convert the amount.

### Checkout (P6-3, P6-9)

The journey, all on the platform's host (`marhab.app`), the only domain Paddle has to approve (invitation subdomains never open a checkout):

1. **Choose.** The Package tab lists the packages `quote` allows, as today, each with its fee («ادفع 99 ر.س») in place of «اطلب هذه الباقة» once checkout is open (see [Rollout](#rollout-one-setting)). What each includes is already beside it.
2. **Review.** The button posts to `orders::store`, which quotes again, creates the order and its Paddle transaction, and redirects to the order's page, `Dashboard/Order.vue`. It shows: the package and everything it includes, the exact fee in SAR and what Paddle charges, the period and its end date as quoted (or, for an upgrade, that the period still counts from the first start), that Paddle is the seller and emails the receipt, the refund rule with the refund policy's link, and the package's effect on the invitation's design (below). One button, «ادفع الآن».
3. **Pay.** Paddle.js opens the overlay for the order's `transactionId`, with the account's email filled in. Paddle.js is loaded only on this page, from Paddle's address, by a script tag the page adds; it is not an npm dependency.
4. **Confirm.** Paddle.js's `checkout.completed` event in the browser is never trusted as payment. The page then posts to `order_confirmations::store`, which reads the transaction from Paddle's API with the server's key and applies what it says (as a webhook would), and shows «نتحقق من الدفع…» while the order is still `pending`, reloading the order every few seconds for up to a minute, then «لم يصلنا تأكيد الدفع بعد. سنفعّل الباقة حال وصوله، ويمكنك إغلاق هذه الصفحة.». The webhook does the same independently, so either activates and the other finds nothing left to do.
5. **Active.** Once `paid` and activated, the order page says «تم الدفع وفُعّلت الباقة «مميّزة»» with a link to the Overview, whose next step is then publishing, as today.

**The design the package doesn't include (P6-9).** If the invitation's active theme isn't in the chosen package (`Limits::allows_theme`), the Package tab marks that package «لا تشمل تصميم دعوتك الحالي (زمرد)» and names the cheapest package that does. Choosing it anyway leads to the review page, which says plainly that the invitation can't be published in its current design under this package and that the design must be changed to one of the package's themes first, and requires a tick («فهمت، سأختار تصميماً من تصاميم الباقة») before «ادفع الآن» works. `orders::store` refuses an order for such a package without that acknowledgement, whatever the browser sends. So nothing sells a package that excludes the design without saying so, with no operator in the loop.

**Server side.**
- `orders::store` takes the package's slug and the acknowledgement, authorizes the invitation, and asks `Entitlement::quote`; a refusal (complimentary, not an upgrade) is a validation error in the tab's words. It then cancels any open order of the invitation, creates the order, and calls Paddle's `POST /transactions` with one item: a non-catalog price for the charged amount and currency, named after the package and the invitation's address («باقة مميّزة لدعوة owies-israa.marhab.app» and its English), quantity 1, tax mode as decided, on Paddle's one catalog product for Marhab's packages (`PADDLE_PRODUCT_ID`) unless a non-catalog product proves allowed; `custom_data` holds the order's id only. If Paddle refuses or doesn't answer within 10 seconds, the order is cancelled and the tab says «تعذّر بدء الدفع الآن، حاول بعد قليل» and logs why.
- The amount and the item are set only by the server; the page passes Paddle.js the transaction's id and nothing else.

### Verified webhooks (P6-4, PAY-6, PAY-7)

- **`POST /api/webhooks/paddle`** in `src/routes/api.rs`, at the platform's host: stateless, so no session, no CSRF token and no cookie, as `docs/csrf.md` advises for a provider's webhook. Its handler, `webhooks::paddle::store`, reads the exact bytes with `request.content()` (`docs/requests.md`) and the `Paddle-Signature` header.
- **The signature** is checked before the body is parsed: split the header on `;`, take `ts` and every `h1`; compute HMAC-SHA256 of `ts:body` with `PADDLE_WEBHOOK_SECRET`, in constant time against each `h1`; refuse a `ts` more than 5 minutes from the server's clock either way (wider than the SDKs' 5 seconds, since replays are already harmless; see below). Anything else is a `401` with no detail, logged with the event's length and no body. This needs the `hmac` crate (0.13, already in `Cargo.lock` through the framework, beside the app's `sha2` 0.11), since the framework's own helper is crate-private in 0.7.0: the reason is written in the pull request.
- **What is read:** the event's id (`evt_…`), its type, its `occurred_at` and the transaction or adjustment it carries. Events other than those below are answered `200` and ignored.

  | Event | Effect |
  | --- | --- |
  | `transaction.paid`, `transaction.completed` | The order becomes `paid` and the package is activated, once |
  | `transaction.payment_failed` | The order becomes `failed`: the checkout can still be retried on the same transaction |
  | `transaction.canceled` | The order becomes `cancelled` |
  | `adjustment.created`, `adjustment.updated` with `action: refund` or `chargeback` and status `approved` | The refunded amount is recorded; a full refund or a chargeback makes the order `refunded` and ends its entitlement as refunded |

- **Finding the order:** by `paddle_transaction_id`; `custom_data.order_id` must agree. An event for a transaction no order has (another environment's, a deleted account's) is answered `200` and logged.
- **Checking the payment:** before activating, the transaction's currency and total must equal the order's `charged_currency` and `charged_amount`, and its single item the order's price. A mismatch never activates: the order is marked with the problem `amount` and left for the operator.
- **Activation** calls `Entitlement::grant_as_quoted` with the order's quote, the package as the order snapshotted it, `paid = due`, source `order`, and the note naming the order and transaction, in one database transaction with the order's change to `paid`. If it refuses (the invitation got another package in between, or its period ended, so the quote `Changed`; or the invitation was deleted), the order stays `paid` with the problem `not_activated` and the couple's order page says «تم الدفع، ونراجع تفعيل الباقة يدوياً. سنتواصل معك.», so a payment is never lost silently. The operator then grants it by hand for that order or refunds it (see [Manual activation](#manual-activation-p6-7-pay-10)).
- **Answering:** `200` once the event is recorded and applied; `500` if the database fails, so Paddle sends it again. The handler makes no outgoing call, so Paddle's retries never wait on Paddle's own API.

### Duplicate and out-of-order events (P6-4, PAY-7)

- **A `payment_events` table** keeps each event's Paddle id (unique), type, `occurred_at`, the order it applied to and the outcome (`applied`, `ignored`, `stale`, `problem`). An event id seen before is answered `200` and does nothing. Only ids and types are kept, not the payload, which holds the buyer's email and address (data minimisation; the privacy policy says so).
- **Statuses only move forward.** Ranked `pending` and `failed` (0), `cancelled` (1), `paid` (2), `refunded` (3): an event may move an order to a higher rank, or within rank 0 to a later `occurred_at`; anything else is recorded as `stale` and changes nothing. So a late `payment_failed` never undoes `paid`, a `paid` after `cancelled` still activates (the money was taken), a second `paid` or `completed` activates nothing twice (the order is already `paid`, and the partial unique index refuses a second active entitlement even if two requests race), and a refund is final.
- **Two requests at once** (the webhook and the page's confirmation) change the order with a conditional update (`WHERE status IN ('pending', 'failed')`), so only one of them activates.

### Interrupted checkout (P6-5, PAY-8)

- **Leaving and coming back.** An open order (`pending` or `failed`) is shown on the Package tab above the packages: «لديك دفع لم يكتمل لباقة «مميّزة» (99 ر.س).» with «أكمل الدفع» (back to the order's page, the same transaction) and «إلغاء» (`orders::destroy`, which cancels it with Paddle). The Overview's next step says the same. A closed overlay, a lost connection or a closed tab leave the order `pending`, so coming back finds it.
- **A failed payment** says «لم تتم عملية الدفع. لم يُخصم أي مبلغ. يمكنك المحاولة مرة أخرى بالبطاقة نفسها أو بغيرها.» with «حاول مرة أخرى», which reopens the same transaction.
- **A stale order.** Before reopening, the order's quote is compared with `quote` now (`Quote::same_as`). If it changed (the period ended, a package was granted by hand, the package's price changed), the old order is cancelled and the couple are told why and offered the packages again; Paddle's transaction for it is cancelled.
- **Old open orders** are cancelled after 7 days by the reconciliation (below), with their Paddle transactions, so an abandoned checkout can't be paid weeks later at an old quote; one paid in between is still applied, as any payment.

### Reconciliation and problems (P6-8, PAY-11)

- **`payments:reconcile`**, scheduled hourly while Paddle is configured (`#[schedule::tasks]`, `without_overlapping`), reads from Paddle's API every order that is open, or `paid` with no entitlement, or changed in the last 3 days, and applies what Paddle says through the same function as the webhook (`Order::apply`). So a webhook that never arrived, or arrived while the server was down, is caught within an hour. It also cancels open orders older than 7 days, and reports what it changed. It prints, and logs, one line per order it changed and a count of problems.
- **`order:list [--problems] [--invitation=SLUG]`** prints orders with their status, amounts in SAR and as charged, Paddle's transaction id and any problem. The problems are: `amount` (Paddle's total differs), `not_activated` (paid, not activated), `refund_pending` (a refund waiting for Paddle's approval longer than 3 days), `chargeback`, and `unknown_transaction` (an event for no order, from `payment_events`). This is the view of payment problems until Phase 10's administration shows the same list (ADM-3).
- **`site:stats`** adds the orders in its period by status, beside the packages it already counts.

### Manual activation (P6-7, PAY-10)

- **`package:grant` stays**, for a payment made another way, a complimentary package or a correction, with its note and log line as today. A console command has no signed-in user, so the note and the log are the record until Phase 10's audit log, as Phase 5 said.
- **`package:grant … --order=ID`** activates a paid order that couldn't be (`not_activated`), at the order's amount, and links the order to the entitlement, so the paid order and the package agree.
- **`package:end` on an entitlement an order paid for** refuses without `--force`, and says to refund with `order:refund`, so the package and the money don't part ways by accident.

### Refunds and cancellation (PAY-11)

- **`order:refund ID --note=TEXT [--amount=SAR]`** asks Paddle for a refund (`POST /adjustments`, `action: refund`, full, or for the amount in SAR converted as the order was), after confirmation, and logs it. The package ends only when Paddle approves the refund and its `adjustment.updated` arrives (or reconciliation reads it): live refunds wait for Paddle's approval, and until then the couple keep what they paid for. A refund made in Paddle's dashboard arrives the same way.
- **A full refund** ends the entitlement as `refunded`, which unpublishes a published invitation and deletes nothing (`Entitlement::end_for`, as today). **A partial refund** records the amount and ends nothing.
- **An upgrade's payments** are separate orders, refunded by the same rule each on its own, as the refund policy says today. Refunding the first order of an upgraded invitation ends nothing (its entitlement already ended as `upgraded`); the operator decides the rest by the written rule.
- **A chargeback** ends the entitlement as refunded and is listed as a problem.
- **Cancellation** stays `package:end --reason=cancelled` (after abuse, without a refund).
- **The written rule** changes only as [the refund decision](#decisions-to-confirm) says, in the same pull request as the refund policy, `packageRules.refund`, the FAQ and the README.

### Purchase history and receipts (P6-6, PAY-9)

- **The account page** gains a «المشتريات» section: each order of the account that was ever `paid`, newest first, with the date, the invitation's address (kept after it is deleted), the package, the amount in SAR and as charged, its status in words, and «الإيصال».
- **The Package tab** shows the invitation's own orders under its package, the same way, including open, failed and cancelled ones while they are recent (30 days).
- **The receipt** is Paddle's invoice, as the seller's: `order_receipts::show` checks the order is the account's and `paid` or `refunded`, asks Paddle's API for the invoice's temporary link, and redirects there (`no-store`). Paddle also emails the receipt to the address given at checkout. When Paddle has no invoice yet, the page says «الإيصال قيد الإعداد لدى Paddle، حاول بعد قليل».

### Statuses in words (P6-9, PAY-12)

One place, `resources/js/orders.ts`, words each status for the Package tab, the order page, the Overview and the account, in Arabic (the dashboard's language) as sentences, never as codes:

| Status | Words |
| --- | --- |
| `pending` | «بانتظار الدفع» (and, right after the overlay, «نتحقق من الدفع…») |
| `failed` | «لم تتم عملية الدفع، ويمكنك المحاولة مرة أخرى» |
| `cancelled` | «أُلغي الدفع، ولم يُخصم أي مبلغ» |
| `paid` | «تم الدفع» (with «فُعّلت الباقة» or, with a problem, «نراجع التفعيل») |
| `refunded` | «استُرد المبلغ» (with the amount, for a partial refund «استُرد جزء من المبلغ») |

### Rollout: one setting

- **`CHECKOUT`**, in `src/config/services.rs`, with three values:
  - `requests` (the default): as today. The Package tab's request links, and every page's wording about asking and activation by hand. No Paddle call is made, and the webhook still answers (so a late event for an old order is applied).
  - `admins`: checkout on the Package tab only for `admin` accounts, for the owner's live test on an invitation of their own; customers see `requests`.
  - `open`: checkout for everyone; the request links go, the words change (below).
- **`CHECKOUT` other than `requests` needs Paddle configured** (`PADDLE_ENVIRONMENT`, `PADDLE_API_KEY`, `PADDLE_CLIENT_TOKEN`, `PADDLE_WEBHOOK_SECRET`, and `PADDLE_PRODUCT_ID` if used); otherwise it counts as `requests`, and a startup warning names what is missing, in the `booted` callback `package_requests` already uses (`app::is_serving`). The API key and webhook secret are only in the server's `.env` (Forge), never in the code, the tests (which use made-up values and `client::fake()`), the docs or a log line; requests to Paddle are logged by host only.
- **Every page that talks about paying reads one answer**, `checkout::is_open_for(user)`: the Package tab, the Overview's next step and its buttons («ادفع لباقة» instead of «اطلب باقة»), the list's card, the RSVP and storage links, pricing's steps and its sentence under the table, the FAQ's answer (through `faq::Facts`, which gains `checkout`), the landing page's line, and pricing's `Product` data (`InStock` becomes true). So the pages stop describing a manual step exactly when checkout is open, and go back if it is set back to `requests` (for example if Paddle is unavailable).
- **The legal texts** can't follow a setting, as the owner approves them as written. They are rewritten once, in pull request 8, to be true in both states: packages are paid online through Paddle, which sells them as merchant of record; if online payment is unavailable we may tell you another way to pay. They are released with the switch to `open`.
- **The request channels stay** as the help page's contact, and for `requests`; `SUPPORT_EMAIL` and `SUPPORT_WHATSAPP` keep their meaning.

### Legal text (changes with the code)

Each marked for the owner where only they can supply or approve it, in both languages, and left as drafts until they approve:
- **Terms, "Packages and payment":** packages are bought online through Paddle, our reseller and merchant of record, under Paddle's buyer terms for the purchase; priced in Saudi riyals and charged as the checkout states (in US dollars at the fixed rate, if so), tax included; a package activates once Paddle confirms the payment; an interrupted payment can be completed or cancelled from the Package tab; receipts come from Paddle.
- **Refund policy:** the rule as decided; refunds are made by Paddle to the original payment method, once Paddle approves them, in the currency charged; how to ask (help page's contact or replying to Paddle's receipt); what a refund does, as today; a chargeback ends the package.
- **Privacy policy:** Paddle as a recipient of data: it collects the buyer's name, email, country, postcode and payment details directly in its checkout, as a controller for the sale (to verify with Paddle's data processing terms); we send it the account's email (to fill the checkout), the package and the invitation's address in the item's name; we keep each order's Paddle transaction id, amounts and status, and the ids of Paddle's events; Paddle.js is loaded from Paddle on the order page only, and Paddle's own cookies there (to list from Paddle's documentation); how long orders are kept (with the account).
- **Help page:** "How do we pay for a package?" answered for checkout when it is open.

### Testing without staging

P9b-14's staging site doesn't exist yet, and Phase 6 can't wait on it, so it is tested in three layers:
1. **Feature tests**, with `client::fake()` for every Paddle call and webhook bodies signed in the test with a test secret: everything in [Test scenarios](#test-scenarios). No test reaches the network (`prevent_stray_requests`).
2. **A local run against Paddle's sandbox**, by the developer: a disposable sandbox account at sandbox-vendors.paddle.com (no domain approval needed), its sandbox key, token and secret in a local `.env`, Paddle's test cards. The checkout and its confirmation path work with outgoing requests only (the page's confirmation reads the transaction from the API). For webhooks, the sandbox's destination points at a temporary tunnel to the local server (for example a Cloudflare quick tunnel), or Paddle's webhook simulator is replayed against it. This needs the cloud environment's network to allow `sandbox-api.paddle.com`, `cdn.paddle.com` and Paddle's sandbox checkout hosts (the owner approves that for this environment).
3. **The release gate** (recommended, see the decisions): staging, provisioned as P9b-14 describes but before Phase 6's release rather than before Phase 9b, running `CHECKOUT=open` against the sandbox with a disposable account, end to end, with webhooks on a real address. Then production with `CHECKOUT=admins` and live keys, where the owner buys a package for an invitation of their own with a real card and refunds it, before `open`.

If staging can't be ready in time, the gate can be the local sandbox run with the tunnel, and production's `admins` test; staging then still comes first for Phase 9b, as decided.

## Database changes

| Migration | Change |
| --- | --- |
| `create_orders_table` | `orders`, with foreign keys to `users` (cascade on delete), `invitations` (set null on delete), `packages` and `entitlements` (no action); the unique `paddle_transaction_id`; the partial unique index `orders_open`, in raw SQL |
| `create_payment_events_table` | `payment_events`: Paddle's event id (unique), type, `occurred_at`, a nullable `order_id` (set null on delete), outcome, `created_at` |

`entitlements.source` is a text column, so `order` needs no migration. Both tables are new, so the previous release runs on the migrated database. **But a release before pull request 1 can't read an entitlement whose source is `order`** (the enum has no such value) and would fail on that invitation; so pull request 1 goes out alone first, before any order can exist, and from then on a rollback goes no further back than it.

## Routes

- `POST /dashboard/invitations/{invitation}/orders` (`dashboard::orders::store`), `GET /dashboard/invitations/{invitation}/orders/{order}` (`show`), `DELETE /dashboard/invitations/{invitation}/orders/{order}` (`destroy`, cancel).
- `POST /dashboard/invitations/{invitation}/orders/{order}/confirmation` (`dashboard::order_confirmations::store`): reads the transaction from Paddle and applies it.
- `GET /dashboard/orders/{order}/receipt` (`dashboard::order_receipts::show`), for the account's orders, including those of a deleted invitation.
- `POST /api/webhooks/paddle` (`webhooks::paddle::store`), at the platform's host only.
- The Package tab, the Overview, the list and the account get the open order, the history and `checkout` props.
- Console: `payments:reconcile`, `order:list`, `order:refund`; `package:grant --order`; `package:end`'s refusal.

## Affected files

| File | Change |
| --- | --- |
| `src/models/order.rs`, `src/models/payment_event.rs`, `src/models/mod.rs` | New: `Order` (statuses, `may_become`, `apply`, factory, policy) and `PaymentEvent` |
| `src/models/entitlement.rs` | `EntitlementSource::Order`; `grant_as_quoted` takes the source |
| `src/models/invitation.rs`, `src/models/user.rs` | Deleting cancels open orders; invitation's orders kept, account's deleted |
| `src/support/paddle.rs` | New: the Paddle client (create, read and cancel a transaction, its invoice, adjustments, currencies), the signature check |
| `src/support/money.rs` | `charged`: SAR halalas to the charge currency at the peg, and its wording |
| `src/support/checkout.rs` | New: the `CHECKOUT` setting, `is_open_for`, the startup warnings |
| `src/config/services.rs` | `Paddle` and `Checkout` sections |
| `src/http/handlers/dashboard/orders.rs`, `order_confirmations.rs`, `order_receipts.rs`, `packages.rs`, `overviews.rs`, `invitations.rs`, `src/http/handlers/account/mod.rs` | New handlers; the Package tab's offers, open order and history; the account's purchases |
| `src/http/handlers/webhooks/paddle.rs`, `src/http/handlers/mod.rs` | New: the webhook |
| `src/routes/web.rs`, `src/routes/api.rs` | The routes above |
| `src/http/handlers/marketing/faq.rs`, `pricing.rs`, `mod.rs` | `Facts::checkout`; the answers and `Product` data by the setting |
| `src/console/orders.rs`, `src/console/packages.rs`, `src/console/site_stats.rs`, `src/console/mod.rs` | New commands, `--order`, `package:end`'s refusal, the hourly task, the stats |
| `database/migrations/` | The two tables |
| `resources/js/pages/Dashboard/Order.vue`, `resources/js/orders.ts`, `resources/js/paddle.ts` | New: the review and status page, the statuses' words, loading Paddle.js and opening the overlay |
| `resources/js/pages/Dashboard/Package.vue`, `lifecycle/PackagePanel.vue`, `lifecycle/PackageRequests.vue`, `Overview.vue`, `InvitationCard.vue`, `RsvpLimitNotice.vue`, `lifecycle/StoragePanel.vue`, `Account.vue`, `resources/js/types.ts` | Pay buttons, the design note, the open order, the history; the words by the setting |
| `resources/js/pages/Marketing/Pricing.vue`, `Landing.vue`, `resources/js/packages.ts` | The steps, the charge currency, the refund rule |
| `resources/legal/terms.json`, `refunds.json`, `privacy.json` | As [above](#legal-text-changes-with-the-code) |
| `Cargo.toml` | `hmac = "0.13"`, with the reason |
| `deploy/production.env.example` | `CHECKOUT` and the `PADDLE_*` names, empty |
| `tests/` | `orders.rs`, `checkout.rs`, `paddle_webhooks.rs`, `reconciliation.rs`, `receipts.rs`, `refunds.rs`, and `tenancy.rs`'s orders |
| `README.md`, `AGENTS.md`, `docs/backlog.md`, this file | The flow, the commands, the settings, the rules |

## Acceptance criteria

- With `CHECKOUT=open`, a couple chooses a package on the Package tab, sees its exact fee in SAR and as charged, what it includes and its period, pays in Paddle's overlay, and sees the package active and the invitation ready to publish, with no one stepping in.
- A package activates only after Paddle's confirmation reaches the server with a valid signature, or is read from Paddle's API with the server's key; never from the browser's word; and only when the amount and currency match the order.
- A repeated, late or out-of-order event never activates twice, never undoes a later state, and never changes an order it doesn't belong to.
- An interrupted checkout can be continued or cancelled from the Package tab; a failed payment can be retried; a quote that changed meanwhile is never paid at the old amount.
- A paid order that can't be activated is never lost: the couple are told it is being reviewed, and `order:list --problems` shows it.
- The couple see every purchase of their account, with its status in words and Paddle's receipt, also after deleting the invitation.
- `package:grant` still activates a package by hand, logged with its note, and can resolve a paid order; `package:end` won't end an order's package without `--force`.
- A refund approved by Paddle, asked with `order:refund` or in Paddle's dashboard, ends the package as Phase 5's rules say; a partial refund ends nothing.
- A package that doesn't include the invitation's design is never sold without the couple being told and acknowledging it.
- With `CHECKOUT=requests` everything is as before this phase, and no page claims online payment; with `open`, no page says there is no online payment or that packages are activated by hand.
- No Paddle secret is in the repository, the tests or the logs; the webhook refuses a body without a valid signature.
- Owies & Israa's invitation (complimentary) is offered nothing and is untouched; the isolation tests show one account can't see, confirm, cancel or get the receipt of another's order.

## Test scenarios

Feature tests (`#[laravel::test]`, `client::fake()` with `prevent_stray_requests`, webhook bodies signed in the test):

- **Orders:** a first purchase, an upgrade for the difference, a new period after a lapse; a complimentary invitation and a cheaper package refused; a second order cancelling the first (and its Paddle transaction); Paddle refusing or timing out (no order left open, the message shown); the charged amount for each package and upgrade (26.40, 53.07, 93.07, 26.67, 40.00 USD) and, if SAR is supported, the SAR amounts.
- **The design:** an order for a package without the invitation's theme refused without the acknowledgement, accepted with it; the note on the tab naming the cheapest package that includes it.
- **Signature:** valid; wrong secret; body changed by one byte; `ts` changed; `ts` 6 minutes old and 6 minutes ahead; two `h1` values with one valid; a missing or malformed header; an empty body.
- **Events:** `paid` then `completed` (one activation); `completed` alone; the same event id twice; `payment_failed` after `paid` (stays paid); `paid` after `canceled` (activates); `paid` with a different total or currency (`amount` problem, nothing activated); an event for an unknown transaction; an ignored event type; a refund `adjustment.created` pending then `adjustment.updated` approved (ends the package only then); a partial refund; a chargeback.
- **Races:** the webhook and the confirmation applying the same payment (one entitlement); two webhooks at once are sent one after another in tests (TD-3), the conditional update tested directly.
- **Activation refused:** a package granted by hand between the order and the payment; the period ended in between; the invitation deleted before the payment (each `not_activated`, the couple's words, `order:list --problems`).
- **Recovery:** continuing an open order; cancelling it; a stale quote cancelled and the packages offered again; an open order older than 7 days cancelled by `payments:reconcile`; a payment missed by the webhook applied by `payments:reconcile`.
- **Manual:** `package:grant --order` on a `not_activated` order, on an order of another invitation (refused), on an unpaid one (refused); `package:end` on an order's package with and without `--force`.
- **Refunds:** `order:refund` full and partial, confirmed and declined; on an unpaid order (refused).
- **Receipts and history:** the account's purchases, one of a deleted invitation, another account's receipt (403), an order not paid (no receipt), Paddle without an invoice yet.
- **The setting:** each page's words under `requests`, `admins` (an admin sees checkout, a customer doesn't) and `open`; `open` with Paddle unset counting as `requests`, and the warning naming what is missing; FAQ and pricing structured data by the setting.
- **Deleting:** an invitation and an account with an open order (cancelled with Paddle) and with paid orders (kept with the invitation unset; deleted with the account).
- **Isolation** (`tests/tenancy.rs`): another account's order page, confirmation, cancellation and receipt refused.
- **Migration:** on a copy of the production database, nothing changes but the two new tables.

Text guards (tests that read the words):
- With `CHECKOUT=open`, no page, FAQ answer or structured data says «لا يوجد دفع إلكتروني», "no online payment", "activated by hand" or «نفعّلها يدوياً»; with `requests`, none says the payment is online.
- Wherever a fee is shown before paying, the charge currency is stated if it isn't SAR.
- The refund rule reads the same in `packageRules`, the FAQ and the refund policy.
- `legal:check` still fails while a policy has an owner marker.

Browser checks (pull request 9, in Chromium at 360 and 1280 px, against the sandbox):
- The journey from the Overview's next step to an active package and publishing, with Paddle's test card; the overlay opening and closing; a declined test card, then a retry; closing the tab during payment and continuing later; a cancelled order; an upgrade; the design note and its tick; the account's purchases and a receipt opening Paddle's invoice; every status's words; `lang="ar"`, `dir="rtl"`, no overflow, 44 px controls, the focus ring, and no console error.

## Pull requests

1. **Orders and the settings** (P6-2): the two tables, `Order` with its statuses and `may_become`, `PaymentEvent`, `EntitlementSource::Order`, `money::charged`, the `Paddle` and `Checkout` settings with their startup warnings, deleting. No Paddle call and no page yet. Released alone, so no later rollback meets an `order` entitlement it can't read.
2. **The Paddle client** (P6-3): `src/support/paddle.rs` on the framework's HTTP client, with timeouts and no secret in a log; each call tested with `client::fake()`. Before it is merged, the developer runs it against a sandbox account and records, in this plan, what the "to verify" facts turned out to be: SAR or USD, tax mode, non-catalog product, the invoice, mada and Apple Pay in the sandbox checkout.
3. **Checkout, for admins first** (P6-3, P6-9): `orders::store`, `show` and `destroy`, `Order.vue`, Paddle.js, the confirmation route, the design note and acknowledgement, the Package tab's pay buttons under `CHECKOUT=admins`.
4. **Verified webhooks** (P6-4): the route, the signature (and the `hmac` dependency), `payment_events`, the forward-only statuses, activation and its problems.
5. **Interrupted checkout and reconciliation** (P6-5, P6-8): the open order on the tab and the Overview, retrying, stale quotes, `payments:reconcile` and its schedule, `order:list`, the stats.
6. **Purchase history and receipts** (P6-6): the account's purchases, the tab's history, the receipt.
7. **Refunds and manual activation** (P6-7, PAY-11): `order:refund`, adjustments and chargebacks, `package:grant --order`, `package:end`'s refusal.
8. **Open checkout and its words** (P6-9, PAY-12): every page's wording by `CHECKOUT`, the statuses' words, `Facts::checkout`, pricing's data, the landing page, the legal texts (with the owner's markers), the refund rule as decided, README and AGENTS.
9. **Sandbox end to end, browser check and docs.**

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval, in the order of [Production, step by step](#production-step-by-step). Checkout is open to customers only at its last step.

## Decisions to confirm

| Decision | Options | Recommended |
| --- | --- | --- |
| The currency charged | SAR if Paddle supports it; otherwise USD at the 3.75 peg; or another currency at a market rate | SAR if pull request 2 finds it; otherwise USD at the peg, stated on every fee before paying. Never a floating rate |
| Tax | Prices include tax (Paddle takes it out) or tax added at checkout | Included, so the fee the pages state is what is paid; you receive less where tax is higher |
| The refund rule | Keep "7 days, if never published"; or Paddle's floor | Ask Paddle what it accepts for this account, then the shortest it accepts, in full without conditions: if 14 days, "in full within 14 days of activation", else at our discretion. The published-invitation condition is likely to fail Paddle's review; it changes the README, `packageRules`, FAQ and refund policy together |
| Catalog or not | A catalog product and price per package; one catalog product with a non-catalog price per transaction; everything non-catalog | One catalog product for Marhab's packages, a non-catalog price each time (upgrades' differences vary); fully non-catalog if the sandbox allows it, which needs no ID in the settings |
| Overlay or inline checkout | Overlay; inline in the order page | Overlay: less to build and test, and the order page stays ours |
| The event that activates | `transaction.paid`; `transaction.completed`; whichever comes first | Whichever comes first, both mean captured; the amount checked |
| Webhook trust | Apply the signed payload; or read the transaction from the API on every event | Apply the signed payload with forward-only statuses; the API is read by the page's confirmation and hourly reconciliation. Keeps Paddle's retries independent of Paddle's API |
| Signature tolerance | 5 seconds (SDKs), 5 minutes, none | 5 minutes: duplicates are harmless anyway, and a server clock a little off mustn't drop payments |
| Rollout | One release straight to everyone; a setting with an admins-only stage | `CHECKOUT=requests`, `admins`, `open`, so the owner tests live before customers see it, and can go back |
| The design a package excludes | Refuse such an order; allow with a note; allow with a note and an acknowledgement | Note on the tab, and an acknowledgement the server requires |
| Orders when deleting | Kept with the invitation unset, deleted with the account; kept always | Kept after the invitation, deleted with the account; Paddle keeps the seller's records |
| What is kept of Paddle's events | The whole payload; ids, type and outcome only | Ids, type and outcome only |
| The account's email | Fill Paddle's checkout with it; let the couple type it | Fill it (they can change it), said in the privacy policy |
| Payment problems view | Console now, admin page in Phase 10; an admin page now | Console now (`order:list --problems`, reconciliation's output), the page with Phase 10's administration |
| Refunds | From Paddle's dashboard only; `order:refund` | Both, applied the same way from Paddle's events |
| Old open orders | Kept; cancelled after some days | Cancelled after 7 days with their transactions |
| Staging | Before the build; before the release (the gate); not for Phase 6 | Build with fakes and the local sandbox; provision staging (P9b-14) during the build and run the sandbox gate there before going live; the owner's live test with `admins` after it. Fallback: the local sandbox with a tunnel |
| WhatsApp and email requests after checkout | Removed; kept for help and for `requests` | Kept as contact and fallback, not as the way to buy |

## Risks

- **Paddle doesn't approve the account or `marhab.app`.** Approval checks the business, the Acceptable Use Policy, the refund policy and the policies' reachability. The policies are still drafts with owner markers, so the owner's legal approval comes before applying for domain approval; the refund rule may have to change; manual review may take a week. Until approved, `CHECKOUT=requests` keeps today's path working.
- **SAR isn't charged.** Then the couple pay in USD, converted by their bank: stated plainly on every fee, at the fixed peg, so the SAR price stays the price of record and no rate can drift.
- **Saudi payment methods.** If Paddle doesn't route mada, a mada-only debit card can't pay (most are co-branded Visa or Mastercard, which can); STC Pay is not expected. The help page says which methods work once known; this may cost sales and is for the owner to weigh.
- **Payouts.** The owner's country and bank must be ones Paddle pays out to, in USD, EUR or GBP. To check before building past pull request 2.
- **A payment taken but no package.** Lost webhooks are caught by reconciliation within an hour; activation refusals are kept as `not_activated` with words for the couple and a listed problem; nothing is dropped silently.
- **Paying the wrong amount.** The server creates the transaction and Paddle.js only receives its id; the webhook checks the amount and currency before activating.
- **Double activation.** The event id is unique, statuses only move forward, the order changes with a conditional update, and the partial unique index allows one active entitlement.
- **Secrets.** Only in Forge's `.env`; tests use made-up values; the client logs hosts only; the webhook logs no body. A leaked webhook secret lets someone forge events but not money: the amount check and the API reads in reconciliation limit it; rotate it in Paddle (two `h1` values are accepted while it rotates).
- **Rolling back past pull request 1.** An older binary can't read an `order` entitlement; pull request 1 is released first and alone, and rollbacks stop there.
- **Network.** Production must reach `api.paddle.com` (and the sandbox host for staging); this cloud environment needs the owner's approval to reach Paddle's sandbox and checkout hosts for the local run and the browser check.
- **Refunds pending.** Live refunds wait for Paddle's approval; the package stays until approved, and a refund pending more than 3 days is listed.
- **Fees on small amounts.** Paddle's fee (about 5% plus 50 cents, to verify) takes a larger share of a 100 SAR upgrade; a business point for the owner, not a code one.
- **Owies & Israa's invitation.** Complimentary: `quote` offers it nothing, so checkout never reaches it; a test keeps it so.

## Production, step by step

For the owner, in this order. Pull request 1 is released alone first; the rest may go out together, with `CHECKOUT=requests`, before any of it is visible.

1. **Paddle account.** Sign up for Paddle Billing, complete the business verification and payout details, and confirm with Paddle: the currencies for Saudi buyers, mada and Apple Pay, the refund window it accepts, the tax mode, and that wedding invitations fit its policy. Tell the lead the answers: they settle the decisions above.
2. **Sandbox account**, separate, at sandbox-vendors.paddle.com: an API key, a client-side token, the catalog product if used, and a webhook destination (staging's or the tunnel's `/api/webhooks/paddle`) with the events `transaction.paid`, `transaction.completed`, `transaction.payment_failed`, `transaction.canceled`, `adjustment.created` and `adjustment.updated`. The values go into the developer's local `.env` or staging's, never into a message or a document.
3. **Network.** Approve `sandbox-api.paddle.com`, `cdn.paddle.com` and Paddle's sandbox checkout hosts for this cloud environment when asked; check production reaches `api.paddle.com` (`curl -sI https://api.paddle.com` from the server).
4. **Staging** (P9b-14), if provisioned now: the gate in [Testing without staging](#testing-without-staging) runs there and must pass.
5. **Policies.** Approve the rewritten terms, refund and privacy policies (pull request 8), so `legal:check` passes and the public site is live with them.
6. **Live setup.** In the live Paddle account: submit `marhab.app` for domain approval (Checkout › Website approval) and wait for it; create the API key (transactions, adjustments and invoices only), the client-side token, the product if used, and the webhook destination `https://marhab.app/api/webhooks/paddle` with the events of step 2.
7. **Backup**, with `deploy/backup.sh`, as every release.
8. **Deploy** with `CHECKOUT=requests`, then add to the site's `.env` in Forge: `PADDLE_ENVIRONMENT=live`, `PADDLE_API_KEY`, `PADDLE_CLIENT_TOKEN`, `PADDLE_WEBHOOK_SECRET` (and `PADDLE_PRODUCT_ID` if used), values without spaces; restart the daemon; the log must show no warning naming a `PADDLE_` setting.
9. **The owner's live test.** Set `CHECKOUT=admins`, restart, and from the admin account buy Basic for a test invitation of your own with a real card: the order page, the overlay, «تم الدفع وفُعّلت الباقة», the receipt, Paddle's email; `order:list` shows it `paid`. Then `order:refund` it, and after Paddle approves, the package ends and `order:list` shows `refunded`. `payments:reconcile` reports nothing to change.
10. **Open.** Set `CHECKOUT=open` and restart. Open the Package tab of a draft as a customer: the pay buttons, no request link; pricing and help: no "no online payment". Watch `order:list --problems` daily for the first weeks.

**To go back:** `CHECKOUT=requests` and a restart bring every page back to asking, with no deploy; orders already paid are still applied from Paddle's events. To roll back the code, activate the previous release in Forge and restart the daemon, never to a release before pull request 1.

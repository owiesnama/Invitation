# Phase 6 plan: payments and checkout

**Revised on 2027-01-02** by the owner's decisions: packages are priced in US dollars (5, 15 and 25), sold from a Paddle catalog, and shown in the visitor's country's currency; see [the revision](#revision-of-2027-01-02-dollar-prices-the-catalog-and-the-visitors-currency), which wins where it disagrees with the text below.

Status: written on 2027-01-01 and revised the same day after its review (see [Review of #91](#review-of-91)); approved by the owner on 2027-01-01, with the refund rule decided (see [Decisions](#decisions-to-confirm)); the same day the owner moved the Paddle passages out of the policies until checkout (see [Legal text](#legal-text-pull-request-1-then-pull-request-8)). Covers backlog items P6-1 to P6-9 and requirements PAY-5 to PAY-12. The provider is Paddle (Paddle Billing), chosen by the owner on 2027-01-01 (P6-1).

The goal is that a couple can pay for a package online and publish without anyone stepping in, and that a package activates only once Paddle has confirmed the payment and the server has checked it with Paddle.
- **Paddle is the merchant of record.** Paddle sells the package to the couple on Marhab's behalf. It takes the payment, charges and pays the sales tax (VAT), issues the receipt and invoice, handles chargebacks, and pays Marhab out. So Paddle, not Marhab, is the seller on the couple's statement and receipt, and Paddle receives the buyer's payment and address details directly. As the seller, Paddle may also refund a buyer on its own.
- **One-time purchases only.** A package is bought once per invitation (PAY-1) and an upgrade pays the difference (PAY-5). Nothing recurs: no Paddle subscription is ever created.
- **The rules stay where Phase 5 put them.** `Entitlement::quote` decides what can be bought and for how much, `Entitlement::grant_as_quoted` activates it, and `Allowance` decides what it includes. Checkout adds an order in front of them, and nothing else.

There is no tenancy framework, no microservice, no payment SDK and no new abstraction layer. The phase adds one table of orders, one of received events, a small Paddle client in `src/support/paddle.rs`, a webhook handler, the Package tab's new buttons and one page for Paddle's payment link.

**Phase 6 releases come after Phase 9's site release.** Pull request 1 (#92) rewrote the three policies to be true before and after checkout, with Paddle as merchant of record, so the owner would approve them once. **The owner decided otherwise on 2027-01-01:** the Paddle passages were moved out (`policies-without-paddle`), so the policies describe today (packages asked for and activated by the operator, no online payment yet) and can be approved now for the site's release. Pull request 8 puts the Paddle passages back, with their owner markers, and the owner approves the policies again before that release and before `CHECKOUT=open`. See [Legal text](#legal-text-pull-request-1-then-pull-request-8) and [Production, step by step](#production-step-by-step).

## What exists today

| Today | Where |
| --- | --- |
| Three packages, Basic, Standard and Premium, at 99, 199 and 349 SAR, stored as halalas. Prices are shown approximately in 11 currencies at `exchange_rates`. Nothing is ever charged | `src/models/package.rs`, `src/support/money.rs`, `src/models/exchange_rate.rs` |
| `Entitlement::quote` says what granting a live `Package` would do: full price, an upgrade for the difference, a new period after a lapse, or refused (not an upgrade, or complimentary). It checks `lifetime_over()` before it checks for a complimentary package, so a complimentary invitation whose lifetime is over is quoted a new period. `grant_as_quoted` takes a `&Package`, grants exactly what was quoted or refuses with `Changed`. The partial unique index keeps one active entitlement per invitation | `src/models/entitlement.rs` (`quote`, `grant_as_quoted`) |
| `Entitlement::end_for` ends whatever entitlement is active on the invitation, as refunded or cancelled, and unpublishes a published invitation | `src/models/entitlement.rs` |
| An entitlement's `source` is `manual` or `complimentary`, in a text column (Phase 5 named `order` for this phase). `paid` is in halalas. `note` says who granted it and why | `src/models/entitlement.rs`, `database/migrations/2027_01_01_000001_create_entitlements_table.rs` |
| Deleting an invitation deletes its wishes, RSVPs, old subdomains and entitlements, then the invitation, in one transaction | `Invitation::delete_rows` in `src/models/invitation.rs` |
| `package:grant`, `package:end` (refunded or cancelled: unpublishes, deletes nothing) and `package:list` are the operator's only tools, and each logs a line. `package:grant` after a lapse and `package:end` refuse a kept invitation (`Hosts::is_kept`) without `--force` | `src/console/packages.rs` |
| The Package tab lists what `quote` allows, each with «اطلب هذه الباقة»: a WhatsApp or email link with the package, the invitation's address and the amount due, from `SUPPORT_WHATSAPP` and `SUPPORT_EMAIL`. Nothing is stored. The dashboard is being released without a WhatsApp number (the owner's choice of 2027-01-01), so the tab shows the email link if `SUPPORT_EMAIL` is set, and otherwise «سنضيف هنا قريباً طريقة التواصل معنا لطلب باقة.» | `src/support/package_requests.rs`, `Dashboard/lifecycle/PackageRequests.vue`, `Dashboard/Package.vue`, `dashboard/packages.rs` |
| The Overview's next step («اطلب باقة», «اطلب باقة جديدة»), the list's card («اطلب باقة لتنشرها»), and the RSVP limit's and full storage's «رقِّ باقتك» all lead to the Package tab | `Dashboard/Overview.vue`, `InvitationCard.vue`, `RsvpLimitNotice.vue`, `lifecycle/StoragePanel.vue` |
| These pages say there is no online payment and packages are activated by hand: pricing («There is no online payment yet…» and the steps), the FAQ's "How do we pay for a package now?", the landing page's "you ask for a package", the terms' "Packages and payment", and the refund policy ("Until online payment exists…", and how money is paid back). The privacy policy names no payment processor among its services. Pricing's `Product` structured data says `InStock` though packages are asked for | `Marketing/Pricing.vue`, `marketing/faq.rs`, `Marketing/Landing.vue`, `resources/legal/*.json`, `marketing/pricing.rs` |
| The refund rule, in the README, `packageRules.refund`, the refund policy and the FAQ: in full within 7 days of activation if the invitation was never published, otherwise at the operator's discretion | `resources/js/packages.ts`, `resources/legal/refunds.json` |
| All three policies are drafts (`approved: false`, with owner markers). `legal:check` fails on them. It stops CI for any pull request into `main` or push to it (`.github/workflows/ci.yml`, "Legal texts approved"), and it stops `deploy/forge-deploy.sh`. So nothing reaches production until the owner approves the policies | `resources/legal/`, `src/console/legal_check.rs`, `.github/workflows/ci.yml`, `deploy/forge-deploy.sh` (Since 2027-01-01 CI and the deploy script only report it: the owner released the site with the policies as drafts, until pull request 8 makes it block again.) |
| `/admin` is a placeholder page for `admin` accounts | `src/http/handlers/admin.rs` |
| `src/routes/api.rs` is empty. The `api` group is stateless and skips CSRF (`docs/csrf.md`). Unlike `web`, it isn't grouped by host: `src/app.rs` registers `.api(routes::api::routes)` without the `Hosts` it passes to `web` | `src/routes/api.rs`, `src/app.rs` |
| `RESERVED` already keeps `pay` and `checkout`, so no invitation can take those subdomains | `src/support/hosts.rs` |
| Production runs `QUEUE_CONNECTION=sync` and `MAIL_MAILER=log`. The scheduler runs every minute (`deploy/schedule.sh`). DNS is Cloudflare's. `marhab.app` and `*.marhab.app` are not proxied (README, "Production"), so check whether any host is proxied before relying on Cloudflare firewall rules | `deploy/production.env.example`, Phase 4 |
| The framework has an HTTP client with fakes (`laravel::http::client`, `client::fake()`, `docs/http-client.md`). `request.content()` gives a handler the exact body, for checking a webhook's signature (`docs/requests.md`). Its HMAC-SHA256 helper (`crypt::hmac`) is crate-private in 0.7.0, so the app can't use it | framework 0.7.0 |
| No staging site: P9b-14 is planned for before Phase 9b | `docs/phases/phase-9b.md` |

## Not in this phase

- **Subscriptions**, saved cards, coupons, discounts, bundles for several invitations, and downgrades.
- **The administrator's screens** for orders, payments and refunds (ADM-3) are Phase 10. This phase gives the operator console commands, as Phase 5 did.
- **Our own emails** about payments. Paddle emails the receipt, and Marhab's mailer stays `log` until Phase 11.
- **Staging itself** (P9b-14) is the owner's infrastructure step. This plan makes it, or the developer's own machine, the required sandbox gate before live (see [Testing](#testing-and-the-sandbox-gate)).
- **A Paddle SDK.** There is no official Rust one. The few calls are made with the framework's HTTP client.

## Paddle facts this plan relies on

Checked on 2027-01-01 through search results quoting Paddle's documentation (developer.paddle.com and paddle.com's help centre). The pages themselves couldn't be opened from this environment, which doesn't allow those hosts. Every fact is confirmed again in the sandbox or with Paddle before [the gate](#the-gate-before-pull-request-3), and the ones marked "to verify" decide a choice below.

| Fact | Source | State |
| --- | --- | --- |
| Webhooks carry `Paddle-Signature: ts=<unix>;h1=<hex>`. `h1` is HMAC-SHA256, keyed by the destination's secret key (`pdl_ntfset_…`), of `ts`, a colon and the raw body. While a secret rotates there can be two `h1` values. The SDKs reject a `ts` older than 5 seconds by default | developer.paddle.com/webhooks/signature-verification | Verified (search). **To verify:** whether a retry is signed again with a fresh `ts` |
| A transaction goes `paid` when the payment is captured and `completed` once Paddle's processing ends, usually within a second. `transaction.completed` "includes everything you need for provisioning" | developer.paddle.com/webhooks/transactions/transaction-paid, …/transaction-completed, changelog 2023 | Verified (search) |
| Other events: `transaction.created`, `.ready`, `.updated`, `.billed`, `.payment_failed`, `.canceled`, `.past_due`, `.revised` | developer.paddle.com/webhooks/transactions | Verified (search) |
| Paddle.js v2 loads from `https://cdn.paddle.com/paddle/v2/paddle.js` and is initialised with a client-side token. `Paddle.Checkout.open({ transactionId })` opens the checkout for a transaction the server made, and the browser can't change its items. `displayMode` defaults to overlay | developer.paddle.com/build/transactions/pass-transaction-checkout, …/paddle-js/methods/paddle-checkout-open | Verified (search) |
| The API is `https://api.paddle.com` and the sandbox `https://sandbox-api.paddle.com`, both with a bearer API key | Paddle's OpenAPI spec, developer.paddle.com/api-reference | Verified (search) |
| Refunds are adjustments (`POST /adjustments`, `action: refund`, `type: full`, or items for a partial one), only on a completed transaction. Live refunds start `pending_approval` and wait for Paddle; the sandbox approves them every ten minutes. `adjustment.created` and `adjustment.updated` report them. A transaction can have only one pending adjustment at a time | developer.paddle.com/build/transactions/create-transaction-adjustments | Verified (search). **To verify:** listing adjustments by transaction and by date through the API |
| Each live domain and subdomain used for checkout needs Paddle's approval in the dashboard (Checkout › Website approval). Paddle reviews it against its terms and Acceptable Use Policy, often at once and otherwise in about 5 to 7 business days. The sandbox needs no approval. The terms, refund policy and privacy policy must be reachable from the site's navigation | paddle.com/help/start/account-verification/what-is-domain-approval, developer.paddle.com/api-reference/checkout-domains | Verified (search) |
| A transaction made through the API needs a default payment link, a page on an approved domain that loads Paddle.js; Paddle adds `?_ptxn=<id>` to it, and Paddle.js opens that transaction | developer.paddle.com (default payment link) | **To verify** |
| Paddle's seller guidance asks for a refund window of 14 to 90 days. "All sales final" or less than 14 days fails review. (A Paddle developer page; an older handbook said 30 days) | developer.paddle.com (seller-policies guidance), paddle.com seller handbook | **To verify** with Paddle for this account. The rule is [the owner's call](#refunds-and-cancellation-pay-11) |
| Saudi Arabia is a country Paddle sells to. It is listed with USD as its currency for automatic price conversion, and with tax "exclusive" by default | developer.paddle.com/concepts/sell/supported-countries-locales | Verified (search), from a fragment of the table only |
| **Whether SAR is a currency Paddle charges in.** SAR never appeared on Paddle's currency list in the search results, and Saudi Arabia's entry names USD | developer.paddle.com/concepts/sell/supported-currencies, `GET /currencies` | **To verify.** The plan assumes USD until then |
| Automatic currency conversion: Paddle may present a price in the buyer's local currency at its own rate | developer.paddle.com/changelog/2024/presented-currency-changes | **To verify:** whether it can be turned off for these transactions |
| mada, Apple Pay, Google Pay and STC Pay. Paddle's help lists mada among its card types, Apple Pay (Safari, HTTPS only), and Google Pay as available almost everywhere. A third party says Paddle doesn't route mada. Nothing was found on STC Pay | paddle.com/help (payment methods), developer.paddle.com/concepts/payment-methods | **To verify** with Paddle for Saudi buyers. STC Pay is assumed unavailable |
| Paddle sells to over 200 countries and blocks sanctioned ones | developer.paddle.com/concepts/sell/supported-countries-locales | **To verify** against the countries of the eleven shown currencies, Sudan (SDG) and Libya (LYD) above all |
| Balances and payouts are in USD, EUR, GBP, AUD or CAD, and bank transfers in EUR, GBP and USD. The owner's payout country must be one Paddle pays to | developer.paddle.com/concepts/sell/supported-currencies, paddle.com/help (payouts) | **To verify** for the owner's bank and country |
| A transaction can carry non-catalog items (a price, and possibly a product, given in the request instead of saved in the catalog), `custom_data`, and a price's `tax_mode` (tax included or added). `GET /transactions/{id}/invoice` gives a temporary link to the invoice PDF | developer.paddle.com/api-reference/transactions | **To verify** in the sandbox: a non-catalog price on a catalog product, `tax_mode: internal` for Saudi buyers and which totals are reported, when an invoice exists |
| A `draft` or `ready` transaction can be cancelled through the API | developer.paddle.com/api-reference/transactions | **To verify.** If it can't, a cancelled order stays payable at Paddle (see [Recovery](#interrupted-checkout-p6-5-pay-8)) |
| Webhook retries: how often and for how long Paddle retries after an answer other than 2xx, and the addresses it sends from | developer.paddle.com/webhooks | **To verify.** Reconciliation catches a lost event whatever the answer |
| Fees (public pricing: about 5% plus 50 US cents a transaction), whether wedding invitations, a digital service, fit the Acceptable Use Policy, and whether a live purchase by the seller for their own test is allowed | paddle.com/pricing, paddle.com/support/aup | **To verify** by the owner while opening the account |
| **The client's request and response fields** (pull request 2, `src/support/paddle.rs`), written from Paddle's API reference as the search results quoted it. Every request sends `Authorization: Bearer`, `Accept: application/json` and `Paddle-Version: 1`. `POST /transactions`: `items[0]` with `quantity: 1` and a non-catalog `price` (`name` and `description` both the item's name, `unit_price.amount` as text in the smallest unit, `unit_price.currency_code`, `tax_mode: internal`, `quantity: {minimum: 1, maximum: 1}`, and `product_id`, or a non-catalog `product` with `name` and `tax_category: standard`), the transaction's `currency_code`, and `custom_data.order_id` as text. Read from a transaction: `id`, `status`, `currency_code`, `custom_data`, `items[].quantity`, `items[].price.id` and `.unit_price`, `details.totals.total`, `.tax` and `.currency_code` (amounts as text), `details.line_items[].id`, `checkout.url` and `updated_at`. Cancelling: `PATCH /transactions/{id}` with `status: canceled`. The invoice: `GET /transactions/{id}/invoice` gives `data.url`. Adjustments: `GET /adjustments` filtered by `transaction_id` (comma-separated), `id`, `action`, the cursor `after` and `per_page`, in the order `order_by=id[ASC]` (the form of `order_by` is itself to confirm), with `meta.pagination.has_more` required, read as `id`, `action`, `transaction_id`, `status`, `totals.total`, `totals.currency_code`, `created_at` and `updated_at`; one adjustment is read through the list by `id`, since no single-adjustment read was found. A refund: `POST /adjustments` with `action: refund`, `transaction_id`, `reason` and `type: full`, or `type: partial` with `items: [{item_id, type: partial, amount}]`. A refusal: `error.code`, `error.detail` and `error.errors[].field` and `.message`. The item's name holds the invitation's host twice, in Arabic and English: Paddle's length limit on a price's and a product's name is to check | developer.paddle.com/api-reference (transactions, adjustments), as quoted in search results | **To confirm in the sandbox run** ([below](#sandbox-run)), each field. A required field the answer lacks or names differently makes the call fail as unreadable, naming the field. But `details`, `line_items`, `checkout`, `custom_data` and a price's `id` are read as optional, and an unknown status or action as `Other`, so a renamed one of those reads as missing without failing: the sandbox tests print a `CHECK:` line for each |

## Design

### Orders (P6-2, PAY-6)

- **An `orders` table**, with one row each time a couple starts paying for a package for an invitation. Each row records:
  - the account (`user_id`, set to null if the account is deleted) and the invitation (`invitation_id`, set to null if the invitation is deleted), with the invitation's address as it was (`invitation_address`). So the purchase history survives deleting the invitation (PAY-9), and a later refund or chargeback still finds its order;
  - **the quote, from the order's own snapshot**: the package's id and snapshot as JSON, what is due in SAR halalas (`due`: the full price, or the upgrade's difference), the entitlement it replaces and why (`replaces_id`, `replaces_reason`: `upgraded` or `lapsed`), and the period as quoted (its start for an upgrade, and its days);
  - **what the server asks Paddle to charge**: `charged_amount` in the charge currency's smallest unit and `charged_currency` (see [Currency](#currency));
  - **what Paddle reports the buyer paid**, once paid: `paddle_total`, `paddle_tax` and `paddle_currency`, for showing only. Tax or a currency Paddle converted to are not problems;
  - Paddle's transaction id (`paddle_transaction_id`, unique);
  - `status`: `pending`, `failed`, `cancelled`, `paid` or `refunded`. The roadmap's "succeeded" is `paid`, PAY-12's word;
  - `status_at`: the time of the Paddle event or reading that set the status, used to order events (see [Out of order](#duplicate-and-out-of-order-events-p6-4-pay-7));
  - `entitlement_id` and `activated_at` once activated. `activated_at` stays on the order even when the entitlement's row is gone;
  - `refunded_charged` (refunded so far, in the charged currency's units, as Paddle reports it) and `refund_requested_at` (when `order:refund` asked, so a refund pending too long is listed);
  - `problem`: a short code when the order needs the operator (see [Problems](#reconciliation-and-problems-p6-8-pay-11));
  - timestamps.
- **Foreign keys never block a deletion.** `invitation_id`, `user_id`, `entitlement_id` and `replaces_id` are all `ON DELETE SET NULL`. `Invitation::delete_rows` deletes an invitation's entitlements before the invitation, so a key with no action would make deleting any paid invitation fail.
- **`Order` in `src/models/order.rs`**, with its factory and policy: a couple sees only their own orders, as `InvitationPolicy` does. The statuses and which change is allowed are one function, `Order::may_become`, tested on its own. Applying what Paddle says is one function, `Order::apply`, used by the webhook, the page's confirmation and reconciliation.
- **One open order per invitation.** A partial unique index, in raw SQL as Phase 5's was: `CREATE UNIQUE INDEX orders_open ON orders (invitation_id) WHERE status IN ('pending', 'failed')`. Starting another order cancels the open one first, and asks Paddle to cancel its transaction (see [Recovery](#interrupted-checkout-p6-5-pay-8)).
- **`EntitlementSource::Order`.** An entitlement an order activated names it in its note («Order 42, Paddle txn_…»), and `orders.entitlement_id` links them. The entitlement's `paid` stays the SAR amount due, as today.
- **Activation from the order, not the live package.** `Entitlement::quote` and `grant_as_quoted` take a `Snapshot` (with the package's id) in place of a `&Package`. `package:grant` passes the live package's snapshot, as today, and an order passes its own. So a price or limit edited between ordering and paying never changes what was bought or refuses it. The review page states the period as "N days from activation" for a new period, since activation happens at payment, and gives the end date only for an upgrade, whose period is fixed by the first start.
- **Deleting an invitation** keeps its orders, with the invitation unset. **Deleting an account** keeps its orders, with the account and invitation unset: no personal details stay on them but the invitation's address, and Paddle keeps the seller's records. An open order is cancelled with Paddle before its invitation or account goes, best-effort and logged.

### Currency

Packages stay priced in SAR halalas, the price of record: every quote, upgrade difference and refund rule is in SAR, as Phase 5 decided.

- **If Paddle charges in SAR** (to verify at [the gate](#the-gate-before-pull-request-3)), the order charges `due` in SAR as it is, and the rest of this section doesn't apply.
- **Otherwise, in US dollars at the riyal's peg.** The Saudi Central Bank pegs SAR at 3.75 to the US dollar, so the conversion is fixed, like the Gulf rates in `exchange_rates`, not a market rate. `charged_amount = round(due × 4 / 15)` cents, in integers, in `money::charged`, the only place it is computed. Basic is 26.40 USD, Standard 53.07 and Premium 93.07. Basic to Standard is 26.67, Basic to Premium 66.67 and Standard to Premium 40.00.
- **The pages say so plainly.** Wherever a fee is stated before paying (the order's review and the Package tab's button), it reads «99 ر.س، تُدفع 26.40 دولاراً أمريكياً عبر Paddle». The English on the pricing page reads "99 SAR, paid as 26.40 USD through Paddle". The approximate account currency stays beside it, as today. Pricing and the terms say packages are priced in Saudi riyals and charged in US dollars at the fixed rate of 3.75. Nothing says SAR is charged when USD is.
- **Paddle's automatic currency conversion** is turned off for these transactions if Paddle allows it, so the buyer sees the amount the page stated. If it can't be turned off, the review page says «قد يعرض Paddle المبلغ بعملة بلدك بسعر صرفه» ("Paddle may show the amount in your local currency at its own rate"). The order records what Paddle actually charged (`paddle_total`, `paddle_currency`), and the history shows that.
- **Tax.** As merchant of record, Paddle charges the buyer's sales tax (15% VAT in Saudi Arabia). The recommendation is prices **including tax** (`tax_mode: internal`), so the amount the pages state is what the couple pays and Paddle takes the tax out of it; the pages then say «شامل الضريبة» / "tax included". If Paddle adds tax for some country anyway, the review page says the total may add tax, and the order shows Paddle's total and tax. Neither is a problem for the server.
- **Card currency.** A Saudi card paying in USD may be charged a conversion fee by its bank. The review page says the bank may convert the amount.

### Signed webhooks and activation (P6-4, PAY-6, PAY-7)

- **`POST /api/webhooks/payment`** in `src/routes/api.rs`, at the platform's host only. The api routes aren't grouped by host today, so `src/app.rs` passes `Hosts` into `routes::api::routes` as it does for `web`, and the route is put under `.domain(&hosts.platform)`. It is stateless, so no session, no CSRF token and no cookie, as `docs/csrf.md` advises for a provider's webhook. Its handler, `webhooks::payment::store`, reads the exact bytes with `request.content()` (`docs/requests.md`) and the `Paddle-Signature` header.
- **No secret, no webhook.** While `PADDLE_WEBHOOK_SECRET` is empty the handler answers `503` to everything, before reading anything, so an unconfigured server can't be sent an event that counts.
- **The signature** is checked before the body is parsed. Split the header on `;` and take `ts` and every `h1`. Compute HMAC-SHA256 of `ts:body` with the secret, and compare it in constant time with each `h1`. Anything else is a `401` with no detail, logged with the body's length and not the body. This needs the `hmac` crate (0.13, already in `Cargo.lock` through the framework, alongside the app's `sha2` 0.11), because the framework's own helper is crate-private in 0.7.0. The pull request gives the reason.
- **The timestamp.** If Paddle signs each retry again with a fresh `ts` (to verify), a `ts` more than 5 minutes from the server's clock is refused. If retries keep the first `ts`, a tolerance would drop every retry after an outage, so none is applied. Replaying an event is harmless either way: event ids are recorded once, and nothing activates without reading the transaction from Paddle.
- **Reading Paddle before acting.** An event is a signed notice, not proof. For a transaction event the handler reads the transaction from Paddle's API (`GET /transactions/{id}`, one call per payment event). For an adjustment event it reads the adjustment. It applies what the API says through `Order::apply`, never the payload's own fields. So even a leaked webhook secret can't activate a package without a real payment. If the API doesn't answer within 10 seconds, the handler answers `503`, and Paddle's retry or the hourly reconciliation applies it later.
- **Which events count:**

  | Event | Effect, once Paddle's API confirms it |
  | --- | --- |
  | `transaction.paid`, `transaction.completed` | The order becomes `paid` and the package is activated, once |
  | `transaction.payment_failed` | The order becomes `failed`. The checkout can still be retried on the same transaction |
  | `transaction.canceled` | The order becomes `cancelled` |
  | `adjustment.created`, `adjustment.updated` with `action: refund` or `chargeback` and status `approved` | The refunded amount is recorded. A full refund or a chargeback makes the order `refunded` and ends the entitlement it activated, if that one is still active (see [Refunds](#refunds-and-cancellation-pay-11)) |
  | `adjustment.*` with `action: chargeback_reverse` | Recorded and listed as the problem `chargeback_reverse`, for the operator to decide |

  Other event types are answered `200` and ignored.
- **Finding the order:** by `paddle_transaction_id`, and `custom_data.order_id` must agree. An event for a transaction no order has (another environment's, or one made by hand in Paddle) is answered `200`, recorded and logged.
- **Checking what was bought:** before activating, the transaction must hold exactly what the server created: one item, quantity 1, the order's unit price and currency, and `custom_data.order_id`. The transaction's total may differ from the unit price through tax or Paddle's currency conversion. That isn't checked and isn't a problem; the total, tax and currency are stored on the order. A different item, quantity or unit price never activates, and the order is marked with the problem `items`.
- **Activation** calls `grant_as_quoted` with the order's snapshot, its quote, `paid = due`, source `order`, and a note naming the order and the transaction. If it refuses, the order stays `paid` and the couple are told. The causes are: the invitation got another package in between, or its period ended, so the quote `Changed`; the invitation was deleted; or it has a complimentary package. The order's page then says «تم الدفع، ونراجع تفعيل الباقة يدوياً. سنتواصل معك.», and the order is listed with the problem `not_activated`, so a payment is never lost silently. Nothing retries it automatically. The operator grants it by hand for that order, or refunds it (see [Manual activation](#manual-activation-p6-7-pay-10)).
- **One database transaction.** Recording the event's id, changing the order and granting the entitlement are one `db::transaction`. If any of it fails, none of it is kept, the answer is `500`, and Paddle's retry finds the event id unrecorded and applies it. A `200` is sent only after the transaction commits.

### Duplicate and out-of-order events (P6-4, PAY-7)

- **A `payment_events` table** keeps each event's Paddle id (unique), its type, `occurred_at`, the order it applied to, and the outcome (`applied`, `ignored`, `stale` or `problem`). An event id seen before is answered `200` and does nothing. Only ids and types are kept, not the payload, which holds the buyer's email and address (data minimisation, which the privacy policy states). Rows older than a year are deleted by the daily reconciliation, and `site:stats` counts them.
- **Statuses only move forward.** The ranks are `pending` and `failed` (0), `cancelled` (1), `paid` (2) and `refunded` (3). An event may move an order to a higher rank, or within rank 0 to a later `occurred_at`. Anything else is recorded as `stale` and changes nothing. So:
  - a late `payment_failed` never undoes `paid`;
  - `paid` after `cancelled` is applied, since the money was taken (see [Recovery](#interrupted-checkout-p6-5-pay-8) for what it activates);
  - a second `paid` or `completed` activates nothing twice;
  - a refund is final.
- **Two requests at once** (the webhook and the page's confirmation, or two retries) change the order to `paid` with a conditional update, `WHERE status IN ('pending', 'failed', 'cancelled')`: every rank below `paid`. So only the first activates. The partial unique index on entitlements also refuses a second active one if two requests race.

### The default payment link

- Paddle needs a default payment link on an approved domain before the API can create transactions, and that page must load Paddle.js. It is **`https://marhab.app/pay`** (`pay` is already reserved). The handler `payments::show` serves a bare page that loads Paddle.js, which opens the transaction named by `?_ptxn=` (to verify). A signed-in couple whose order it is are sent to their order's page instead. Paddle uses this link in its own emails and its transaction's checkout address, so following it never depends on our page's state.

### Checkout (P6-3, P6-9)

The journey happens entirely on the platform's host, `marhab.app`, the only domain Paddle has to approve. Invitation subdomains never open a checkout.

1. **Choose.** The Package tab lists the packages `quote` allows, as today. Once checkout is open for the account (see [Rollout](#rollout-one-setting)), each shows its fee («ادفع 99 ر.س») in place of «اطلب هذه الباقة». What each includes is already beside it.
2. **Review.** The button posts to `orders::store`, which quotes again, creates the order and its Paddle transaction, and redirects to the order's page, `Dashboard/Order.vue`. The page shows:
   - the package and everything it includes;
   - the exact fee in SAR and what Paddle charges;
   - the period, "N days from activation", or for an upgrade that the period still counts from the first start, until its date;
   - that Paddle is the seller and emails the receipt;
   - the refund rule, with a link to the refund policy;
   - what the package means for the invitation's design (below).

   It has one button, «ادفع الآن».
3. **Pay.** Paddle.js opens the overlay for the order's `transactionId`, with the account's email filled in. Only this page and `/pay` load Paddle.js, from Paddle's address, through a script tag the page adds. It isn't an npm dependency.
4. **Confirm.** The browser's `checkout.completed` event from Paddle.js is never trusted as payment. On that event, the page posts to `order_confirmations::store`, which reads the transaction from Paddle's API with the server's key and applies it through `Order::apply`, as the webhook does. While the order is still `pending`, the page shows «نتحقق من الدفع…» and reloads the order every few seconds for up to a minute. After that it says «لم يصلنا تأكيد الدفع بعد. سنفعّل الباقة حال وصوله، ويمكنك إغلاق هذه الصفحة.». The webhook does the same independently, so whichever comes first activates and the other finds nothing left to do.
5. **Active.** Once the order is `paid` and activated, its page says «تم الدفع وفُعّلت الباقة «مميّزة»», with a link to the Overview, whose next step is then publishing, as today.

**A package that doesn't include the design (P6-9).** If the invitation's active theme isn't in a package (`Limits::allows_theme`), the Package tab marks that package «لا تشمل تصميم دعوتك الحالي (زمرد)» and names the cheapest package that does include it. The couple can still choose it. The review page then says plainly that the invitation can't be published in its current design under this package, and that the design must first be changed to one of the package's themes. «ادفع الآن» works only after a tick («فهمت، سأختار تصميماً من تصاميم الباقة»). `orders::store` refuses an order for such a package without that acknowledgement, whatever the browser sends. So nothing sells a package that excludes the design without saying so, even with no operator in the loop.

**What `orders::store` refuses**, beyond what `quote` refuses:
- checkout not open for this account (`checkout::is_open_for`). The handlers enforce it too, not only the pages;
- an invitation whose active entitlement is complimentary, whatever its lifetime. `quote` checks `lifetime_over()` first and would offer a kept complimentary invitation a new period once its end passed;
- an invitation `Hosts::is_kept` protects, when the purchase would unpublish it (a new period after a lapse on a published invitation), as `package:grant` refuses that without `--force`;
- more than 10 attempts an hour per account. Both `orders::store` and the confirmation are throttled.

**The server side.** `orders::store` takes the package's slug and the acknowledgement, authorizes the invitation and asks `quote`. A refusal (complimentary, not an upgrade) is a validation error in the tab's words. It then cancels any open order of the invitation and creates the order. Finally it calls Paddle's `POST /transactions` with:
- one item: a non-catalog price for the charged amount and currency, on Paddle's one catalog product for Marhab's packages (`PADDLE_PRODUCT_ID`), or on a non-catalog product if that proves allowed;
- the item named after the package and the invitation's address («باقة مميّزة لدعوة owies-israa.marhab.app» and its English);
- quantity 1, and the tax mode as decided;
- `custom_data` holding the order's id only.

If Paddle refuses or doesn't answer within 10 seconds, the order is cancelled, the tab says «تعذّر بدء الدفع الآن، حاول بعد قليل», and the reason is logged. Only the server sets the amount and the item: the page passes Paddle.js the transaction's id and nothing else.

### Interrupted checkout (P6-5, PAY-8)

- **Leaving and coming back.** An open order (`pending` or `failed`) is shown on the Package tab above the packages: «لديك دفع لم يكتمل لباقة «مميّزة» (99 ر.س).». It offers «أكمل الدفع», back to the order's page and the same transaction, and «إلغاء», through `orders::destroy`, which cancels it with Paddle. The Overview's next step says the same. A closed overlay, a lost connection or a closed tab leaves the order `pending`, so the couple find it when they come back.
- **A failed payment** says «لم تتم عملية الدفع. لم يُخصم أي مبلغ. يمكنك المحاولة مرة أخرى بالبطاقة نفسها أو بغيرها.», with «حاول مرة أخرى», which reopens the same transaction.
- **A stale order.** Before reopening an order, its quote is compared with `quote` now, against the order's snapshot (`Quote::same_as`). If it changed (the period ended, or a package was granted by hand), the old order is cancelled and its Paddle transaction cancelled. The couple are told why and offered the packages again.
- **Old open orders** are cancelled after 7 days by the reconciliation, with their Paddle transactions.
- **If Paddle can't cancel a transaction** (to verify for `draft` and `ready`), a cancelled order stays payable through Paddle's own link. A payment on it is still applied, as any payment is:
  - if the order's quote still holds, it activates;
  - if it no longer holds, the order becomes `not_activated`;
  - either way it is listed with the problem `paid_after_cancel`, for the operator to keep or refund.

  So no changed quote is ever *activated* at the old amount, but a payment made at the old amount on an old transaction can happen, and is listed rather than lost.

### Reconciliation and problems (P6-8, PAY-11)

- **`payments:reconcile`** runs hourly while Paddle is configured (`#[schedule::tasks]`, `without_overlapping`). It reads from Paddle's API every order that is open, or changed in the last 3 days, and applies what Paddle says through `Order::apply`. A webhook that never arrived, or arrived while the server was down, is therefore caught within an hour. It also cancels open orders older than 7 days.
- **Once a day** it reads Paddle's adjustments since its last daily run (by date, if the API lists them so; otherwise every paid order of the last 120 days), so a late refund, chargeback or chargeback reversal is caught. It also deletes `payment_events` rows older than a year.
- **It never re-attempts activation** of a `not_activated` order: that one waits for the operator. It prints and logs one line per order it changed, and a count of problems.
- **`order:list [--problems] [--invitation=SLUG]`** prints each order with:
  - its status and amounts: in SAR, as charged, and as Paddle reported them;
  - Paddle's transaction id;
  - any problem, and for `refund_pending` how long it has waited.

  Until Phase 10's administration shows the same list (ADM-3), this is the view of payment problems. The problems are:

  | Problem | Meaning |
  | --- | --- |
  | `items` | Paddle's transaction isn't the item, quantity or unit price the server set |
  | `not_activated` | Paid, and couldn't be activated |
  | `paid_after_cancel` | Paid on a transaction the order had cancelled |
  | `refund_pending` | A refund waiting for Paddle's approval for more than 3 days |
  | `refund_currency` | Refunded in a currency other than the one charged, so the amount isn't compared with what was charged |
  | `refund_of_replaced` | Refunded after its entitlement had already ended or been replaced, so nothing was ended |
  | `chargeback`, `chargeback_reverse` | A chargeback, or its reversal |
  | `unknown_transaction` | An event for no order (from `payment_events`) |
- **`site:stats`** adds the orders in its period by status, beside the packages it already counts.

### Manual activation (P6-7, PAY-10)

- **`package:grant` stays**, for a payment made another way, a complimentary package or a correction, with its note and log line as today. A console command has no signed-in user, so the note and the log are the record until Phase 10's audit log, as Phase 5 said.
- **`package:grant … --order=ID`** activates a paid order that couldn't be activated (`not_activated`), from the order's snapshot and amount, and links the order to the entitlement, so the paid order and the package agree.
- **`package:end` on an entitlement an order paid for** refuses without `--force`, and says to refund with `order:refund`, so the package and the money don't part ways by accident.

### Refunds and cancellation (PAY-11)

- **The rule is the owner's business call.** Paddle's review likely asks for at least 14 days (to verify). An unconditional 14 days fits a wedding badly: a couple could invite their guests, collect the RSVPs and ask for a refund on day 13. The options are in [Decisions](#decisions-to-confirm). Whatever is chosen, the refund policy also says that, as merchant of record, Paddle may refund a buyer on its own under its buyer terms. Such a refund reaches the server as an adjustment and is applied like ours.
- **`order:refund ID --note=TEXT [--amount=SAR]`** asks Paddle for a refund (`POST /adjustments`, `action: refund`), full or for the amount in SAR converted as the order was. It asks for confirmation, logs the request, and sets `refund_requested_at`. The package ends only when Paddle approves the refund and its adjustment is read (from the webhook or reconciliation). Live refunds wait for Paddle's approval, and until then the couple keep what they paid for. A refund made in Paddle's dashboard, or by Paddle itself, arrives the same way.
- **What a refund ends.** A full refund or a chargeback ends **the entitlement the order activated** (`orders.entitlement_id`), as `refunded`, only if that entitlement is still active. That unpublishes a published invitation and deletes nothing. It goes through a new `Entitlement::end_by_id`, not `end_for`, which ends whatever is active. If the order's entitlement already ended (upgraded, lapsed, or replaced by a complimentary or manual one), the refund is recorded, nothing is ended, and the order is listed with the problem `refund_of_replaced`. For example: Basic bought, then upgraded to Premium, then the Basic order refunded. The Premium package stays, and the operator applies the written rule. **A partial refund** records the amount and ends nothing.
- **An upgrade's payments** are separate orders, each refunded by the same rule on its own, as the refund policy says today.
- **A chargeback** ends the order's entitlement, under the same condition, and is listed. A chargeback reversal is listed, and the operator decides whether to grant again.
- **Cancellation** stays `package:end --reason=cancelled`, for ending a package after abuse without a refund.

### Purchase history and receipts (P6-6, PAY-9)

- **The account page** gains a «المشتريات» section. It lists each order of the account that was ever `paid`, newest first, with:
  - the date and the invitation's address (kept after the invitation is deleted);
  - the package;
  - the amount in SAR and what Paddle charged, with its tax;
  - its status in words, and «الإيصال».
- **The Package tab** shows the invitation's own orders under its package in the same way, with open, failed and cancelled ones from the last 30 days.
- **The receipt** is Paddle's invoice, since Paddle is the seller. `order_receipts::show` checks the order is the account's and is `paid` or `refunded`, asks Paddle's API for the invoice's temporary link, and redirects there (`no-store`). Paddle also emails the receipt to the address given at checkout. If Paddle has no invoice yet, the page says «الإيصال قيد الإعداد لدى Paddle، حاول بعد قليل».

### Statuses in words (P6-9, PAY-12)

One place, `resources/js/orders.ts`, words each status for the Package tab, the order page, the Overview and the account. The words are Arabic, the dashboard's language, and are sentences, never codes:

| Status | Words |
| --- | --- |
| `pending` | «بانتظار الدفع» (and, right after the overlay, «نتحقق من الدفع…») |
| `failed` | «لم تتم عملية الدفع، ويمكنك المحاولة مرة أخرى» |
| `cancelled` | «أُلغي الدفع، ولم يُخصم أي مبلغ» |
| `paid` | «تم الدفع», with «فُعّلت الباقة» or, with a problem, «نراجع التفعيل» |
| `refunded` | «استُرد المبلغ» with the amount, or for a partial refund «استُرد جزء من المبلغ» |

### Rollout: one setting

- **`CHECKOUT`**, in `src/config/services.rs`, takes one of three values:
  - `requests` (the default): as today. The Package tab keeps its request links, and every page keeps its words about asking and activation by hand. No Paddle call is made. The webhook still answers if its secret is set, so a late event for an old order is still applied;
  - `admins`: checkout on the Package tab only for `admin` accounts, for the owner's live test on an invitation of their own. Customers see `requests`;
  - `open`: checkout for everyone. The words change as described below.
- **Under `open`, asking stays possible.** Below the packages, the tab keeps «لا تستطيع الدفع عبر الإنترنت؟ راسلنا» with the request links, for a country Paddle doesn't sell to or a card it refuses. So `SUPPORT_EMAIL` and `SUPPORT_WHATSAPP` keep their meaning, and `package:grant` stays the way to activate such a payment.
- **`CHECKOUT` needs Paddle to be configured.** Any value other than `requests` needs `PADDLE_ENVIRONMENT`, `PADDLE_API_KEY`, `PADDLE_CLIENT_TOKEN` and `PADDLE_WEBHOOK_SECRET`, and `PADDLE_PRODUCT_ID` if it is used. Without them it counts as `requests`, and a startup warning names what is missing, in the `booted` callback `package_requests` already uses (`app::is_serving`).
- **Secrets.** The API key and webhook secret live only in the server's `.env` (Forge). They are never in the code, the tests (which use made-up values and `client::fake()`), the docs or a log line. Requests to Paddle are logged by host only.
- **Every page and handler that deals with paying reads one answer, `checkout::is_open_for(user)`.** That covers:
  - the Package tab and its handlers;
  - the Overview's next step and its buttons («ادفع لباقة» in place of «اطلب باقة»);
  - the list's card, and the RSVP and storage links;
  - pricing's steps and its sentence under the table;
  - the FAQ's answer, through `faq::Facts`, which gains `checkout`;
  - the landing page's line;
  - pricing's `Product` data, where `InStock` becomes true.

  So the pages stop describing a manual step exactly when checkout is open. They go back if the setting goes back to `requests`, for example if Paddle is unavailable.

### Legal text (pull request 1, then pull request 8)

**Superseded in part by the owner's decision of 2027-01-01.** Pull request 1 (#92) wrote the text below into the policies, so they would be approved once. The owner then chose to approve the policies now, for the site's release, without waiting for Paddle, so its Paddle passages were taken out again (`policies-without-paddle`). Today the policies say:
- **Terms, "Packages and payment":** online payment is not offered yet; you ask for a package from the Package tab or the help page's contact, we reply with how to pay, and activate it by hand. "Refunds" states the rule alone. "Deleting…" says deleting doesn't refund a package, and nothing about purchase records kept after deletion, since no order exists while `CHECKOUT` is `requests`.
- **Refund policy:** the owner's rule (in full within 14 days of activation, only while the invitation has never been published and has no RSVPs) as the rule for today's packages, with no Paddle marker; every payment and refund is made outside the platform, paid back as our reply says (the owner's marker for how and how soon stays); upgrades, what a refund does (the package that payment bought ends; the finer rule of #92, that refunding a payment whose package was since upgraded or replaced, or part of a payment, ends nothing, is left out until pull request 7's `order:refund` and `end_by_id` enforce it, and pull request 8 restores it, since today's `package:end` ends whatever package is active), deleting before a refund, cancellation, complimentary packages, and asking through the help page's contact. No Paddle refunds and no chargebacks section.
- **Privacy policy:** as before #92: no payment processor among the services, no order or Paddle-event records, nothing on Paddle.js. Fable's review of #94 widened the hosting marker to the hosting provider, Laravel Forge and the server's country, with a check that no site is behind Cloudflare's proxy, and added that left-over files are set aside for 30 days before removal (`storage:prune`).
- **Terms:** a new owner marker in "Packages and payment" for whether prices include VAT, and what receipt or invoice is given for a payment.

Five owner markers went with the Paddle passages (Paddle's approval of the account and its buyer terms' link; the currency Paddle charges in and tax; Paddle's data processing terms and Paddle.js's cookies; how long Paddle takes to approve and pay a refund; how Paddle's receipt lets a buyer ask for a refund), and with them the refund rule's marker to confirm 14 days and the condition with Paddle, and the privacy policy's marker for how long purchase records are kept. **The refund rule is checked with Paddle before checkout** (the gate's item 9): if Paddle refuses the window or the condition, the owner decides the rule again, and pull request 8 changes it in the policy, `packageRules`, the FAQ and the README together. `tests/legal.rs` (`the_policies_offer_no_online_payment_before_checkout_opens`) fails while a policy names Paddle, and pull request 8 replaces it with the guards under [Test scenarios](#test-scenarios).

**Pull request 8 adds the Paddle passages back into the approved files.** It never restores #92's files wholesale, which would erase the owner's filled answers and approval: it applies only the Paddle passages, taken from the diff of this change reversed (`git diff 84e5200 policies-without-paddle -- resources/legal`, read from the merged commit of #94, applied the other way, passage by passage), and keeps every answer the owner has filled. Only the seven Paddle markers come back (the five listed above, the refund rule's check with Paddle, and how long purchase records are kept), updated with the gate's answers, in both languages; with them `approved` goes back to `false`. 84e5200 is the tip of #92, whose policy text came from 434a167; its guard was `the_policies_say_the_refund_rule_and_paddles_part_as_the_pages_do` in `tests/legal.rs` at the same commit. The owner approves the policies again and the owner approves the policies again before pull request 8 is released (`legal:check` stops its deploy otherwise), so before `CHECKOUT=open`. The text is still true in every `CHECKOUT` state, as written for pull request 1:
- **Terms, "Packages and payment":** a package is bought online at checkout through Paddle, our reseller and merchant of record, under Paddle's buyer terms for the purchase. Where checkout isn't available to you, you ask from the Package tab and we reply with how to pay. Packages are priced in Saudi riyals and charged as the checkout states (in US dollars at the fixed rate, if so), tax included where stated. A package activates once its payment is confirmed. An interrupted payment can be completed or cancelled from the Package tab. Receipts come from Paddle for online payments.
- **Terms, "Deleting an invitation or your account":** deleting doesn't refund a package. The record of a purchase (date, package, amounts, the invitation's address) is kept for our accounts and for refunds and chargebacks after deletion, and Paddle keeps its own records as the seller.
- **Refund policy:**
  - the rule, as the owner decides;
  - refunds of online payments are made by Paddle to the original payment method, once Paddle approves them, in the currency charged;
  - Paddle may also refund on its own as the seller;
  - payments made another way are paid back as our reply says;
  - how to ask: the help page's contact, or replying to Paddle's receipt;
  - what a refund does, as today, and that only the package that payment bought ends;
  - a chargeback ends that package.
- **Privacy policy:**
  - Paddle as a recipient of data, once you pay online. It collects the buyer's name, email, country, postcode and payment details directly in its checkout, as controller for the sale (to verify against Paddle's data terms);
  - what we send Paddle: the account's email (to fill in the checkout), the package, and the invitation's address in the item's name;
  - what we keep: each order's Paddle transaction id, amounts, tax and status, and the ids of Paddle's events for a year;
  - that Paddle.js is loaded from Paddle on the order and payment pages only, with Paddle's own cookies there (to list from Paddle's documentation);
  - that purchase records are kept after an account is deleted, without the account.
- **The refund rule** in `packageRules.refund`, the FAQ and the README changes in the same pull request, so the pages and the policy say the same. (Pull request 1 did this: 14 days, never published, no RSVPs.)

The help page's "How do we pay for a package?" is a dynamic answer (`faq::Facts`), so it changes with `CHECKOUT` in pull request 8, not here.

### Testing and the sandbox gate

P9b-14's staging site doesn't exist yet. Phase 6 can't wait on it to be built, but it can't go live without a real sandbox run either. So it is tested in three layers:

1. **Feature tests** cover everything in [Test scenarios](#test-scenarios). Every Paddle call goes through `client::fake()` with `prevent_stray_requests`, and webhook bodies are signed in the test with a test secret. No test reaches the network.
2. **A required sandbox run, end to end, with real signed webhooks**, before anything goes live. It runs on staging (P9b-14, provisioned during this phase rather than before Phase 9b), or, if staging isn't ready, on the developer's own machine with a tunnel to it. It uses a disposable sandbox account (sandbox-vendors.paddle.com, which needs no domain approval) with its own key, token and secret, and Paddle's test cards. This cloud environment probably can't do this run: nothing outside can reach it to deliver a webhook, and a quick tunnel's hosts aren't allowed. Here, the checkout and its confirmation can be checked with outgoing requests only, and the webhook handler can be fed bodies signed with the sandbox secret, but that doesn't replace the gate. The cloud environment's network would need these hosts, which the owner approves (the overlay's hosts to confirm from the browser's network log):
   - `sandbox-api.paddle.com` (the API);
   - `cdn.paddle.com` (Paddle.js);
   - `sandbox-buy.paddle.com` (the overlay's frame);
   - `sandbox-checkout-service.paddle.com` (the checkout's own API).
3. **The owner's live test**, on production with `CHECKOUT=admins` and live keys, if Paddle allows a seller's own purchase (to verify). If it doesn't, someone else buys with their own card under the admin's invitation, or the live step is a Paddle-approved test. Production must reach `api.paddle.com`, and browsers must reach `cdn.paddle.com`, `buy.paddle.com` and `checkout-service.paddle.com`.

## The gate before pull request 3

Pull requests 1 and 2 can be built first. **Pull request 3 doesn't start until every item below is settled and written into this plan.** The first item is a hard stop: without an approved account that can pay the owner, nothing after pull request 2 is worth building.

1. **The account:** Paddle has opened and verified the owner's account for their country, their bank and this business (wedding invitations), and payouts to that bank are confirmed.
2. **The charge currency** for Saudi buyers (SAR or USD), and whether automatic currency conversion can be turned off for these transactions.
3. **`tax_mode: internal`** for Saudi buyers, and which totals Paddle reports for it (the total, the tax, and in which currency).
4. **Cancelling `draft` and `ready` transactions** through the API.
5. **The default payment link** (`/pay`) and **domain approval** for `marhab.app`: what Paddle needs on the page and for the approval.
6. **A non-catalog price on a catalog product** (or a non-catalog product) in one transaction.
7. **Webhook retries:** whether each is signed again with a fresh `ts`, and the retry schedule. Also how long Paddle waits for the webhook's answer (reportedly about 5 seconds, to confirm): the handler's read of the transaction may take up to the client's 10 seconds, so if Paddle's budget is shorter, pull request 3 lowers the webhook's read timeout below it, or answers `200` once the event is recorded and applies it after, relying on reconciliation.
8. **Reading adjustments through the API**, by transaction and by date.
9. **The refund window** Paddle accepts for this account, and whether it accepts the owner's condition (only while the invitation has not been published and has no RSVPs).
10. **mada and Apple Pay** for Saudi buyers (and Google Pay, STC Pay).
11. **Buyer countries:** which of the eleven shown currencies' countries Paddle sells to (Sudan and Libya above all). The pages stop suggesting those it blocks can pay online, and point them to asking.
12. **A live purchase by the seller** for testing: whether Paddle allows it.

Items 2 to 8, and the fields pull request 2's client sends and reads (marked "to confirm in the sandbox run" in [the facts](#paddle-facts-this-plan-relies-on)), are answered by the [sandbox run](#sandbox-run) (item 7 only once pull request 3's webhook can receive). Items 1 and 9 to 12 are answered by Paddle, through the owner.

## Sandbox run

Pull request 2's client, run by the developer against a disposable sandbox account to answer the gate's items 2 to 8 and the client's fields marked "to confirm in the sandbox run" in [the facts](#paddle-facts-this-plan-relies-on). It needs a machine that reaches `sandbox-api.paddle.com` (the developer's or staging; this cloud environment's network doesn't allow it). Items 1 and 9 to 12 are settled with Paddle by the owner, not here.

The runs are `tests/paddle_sandbox.rs`, tests ignored by `cargo test`. They build the client for the sandbox only, whatever `.env` says, refuse a key starting `pdl_live`, and print ids, statuses and amounts, never the key. A `CHECK:` line marks a field that came back missing, empty or unknown (`details`, `line_items`, `checkout.url`, `custom_data.order_id`, a status or action read as `Other`): look it up in the API reference, since it may have been renamed. A call that fails as unreadable names the missing or mistyped field and its position in serde's words; a refusal gives Paddle's code, detail and the fields it refused.

The key is given to each command in a subshell, so it is in no file, history or message, and gone when the command ends:

```sh
( read -rs KEY && PADDLE_SANDBOX_API_KEY=$KEY cargo test --test paddle_sandbox sandbox_transactions -- --ignored --nocapture )
```

The variables below (`PADDLE_SANDBOX_KEEP=1`, `PADDLE_SANDBOX_TRANSACTION=txn_…` and so on) go beside `PADDLE_SANDBOX_API_KEY=$KEY` in that subshell.

1. **The account.** At sandbox-vendors.paddle.com:
   - an API key (Developer Tools › Authentication) with read and write on transactions and adjustments. The invoice link is probably read under transactions' read permission (to confirm: note whether a separate permission was needed);
   - a client-side token;
   - a default payment link (Checkout › Checkout settings) on a page of the developer's machine or staging that loads Paddle.js with that token. Item 5: note whether Paddle refuses to create a transaction before the link is set, and what it asks of the page;
   - optionally a catalog product with tax category Standard, for its `pro_` id (`PADDLE_SANDBOX_PRODUCT_ID`).
2. **Transactions:** `sandbox_transactions`, once without `PADDLE_SANDBOX_PRODUCT_ID` and once with it. It creates a Basic order's transaction in USD (26.40) and in SAR (99.00), reads each back, lists its adjustments and cancels it. Write down:
   - item 6: whether the non-catalog price was accepted with a non-catalog product, and with the catalog one, and whether the item's name (the host twice) was within Paddle's length limit;
   - item 2: whether the SAR transaction was created, or Paddle's refusal code;
   - item 3: the printed totals with `tax_mode: internal` (total, tax, currency), knowing the tax may only be worked out once the buyer's country is known at checkout (step 4);
   - item 4, for a transaction never opened: whether each cancel answered `Canceled`;
   - item 8: whether listing adjustments by `transaction_id`, with `order_by=id[ASC]`, was accepted;
   - every `CHECK:` line, unreadable call or refusal, with the field it names.
3. **Cancelling an opened checkout (item 4).** `sandbox_transactions` with `PADDLE_SANDBOX_KEEP=1` keeps the USD transaction open. Open its printed `checkout.url`, enter an email and a country, and close the checkout without paying. Then `sandbox_cancel_opened_transaction` with `PADDLE_SANDBOX_CANCEL=txn_…` prints its status before (`ready`?), the cancel's answer and its status after. Open the checkout link again: if it can still be paid, a cancelled order stays payable, as [Recovery](#interrupted-checkout-p6-5-pay-8) plans for.
4. **Two payments.** Keep two more USD transactions with `PADDLE_SANDBOX_KEEP=1` (one run each). Open each printed `checkout.url` (the default payment link with `?_ptxn=`; item 5: does the page open the checkout?), give a Saudi address, and pay with Paddle's test card. Note which payment methods the overlay offers (item 10, for the sandbox only) and whether it shows the amount in another currency (item 2's automatic conversion).
5. **The first paid transaction, partly then fully refunded:** `sandbox_paid_transaction` with `PADDLE_SANDBOX_TRANSACTION=txn_…` (the first):
   - without `PADDLE_SANDBOX_REFUND`: the status (`Completed`), the totals and tax for the Saudi address (item 3), whether an invoice link was given, and the adjustments (none);
   - with `PADDLE_SANDBOX_REFUND=partial` (1.00 USD of the line item). Wait for the sandbox to approve it (about ten minutes), and run it again without the variable to see it `Approved` and read by its id;
   - with `PADDLE_SANDBOX_REFUND=full`: note Paddle's answer to a full refund after a partial one. If it refuses, write down its code: pull request 7's "full" refund of a partly refunded order is then a partial one for the remainder.
6. **The second paid transaction, fully refunded:** the same test with the second transaction and `PADDLE_SANDBOX_REFUND=full`, then again without it once approved. After each run with adjustments, the test pages through them with `per_page=1`, following `after`: the number of pages must equal the number of adjustments, and each must be found by its id. Item 8: also look in the API reference for a date filter on listing adjustments; without one, the daily read uses the 120-day fallback.
7. **Retries (item 7).** Needs a webhook receiver, so it waits for pull request 3 on staging or the developer's machine with a tunnel: a notification destination whose endpoint answers `500` (and one that answers after 6 to 10 seconds), logging the `Paddle-Signature` header and the time of each attempt, shows whether a retry is signed again with a fresh `ts`, how far apart the attempts are, and how long Paddle waits for an answer.
8. **After.** Revoke the key if it was ever written anywhere. The transactions kept, paid and refunded stay in the disposable sandbox account, which is for this run only. Write the answers into the facts table and [the gate](#the-gate-before-pull-request-3), drop their "to confirm" marks, and change the client in pull request 3 where a field turned out different.

## Revision of 2027-01-02: dollar prices, the catalog and the visitor's currency

Status: written on 2027-01-02 from the owner's decisions of that day, and approved by the owner the same day. Pull request A is merged and pull request B is built (see [Progress of the revision](#progress-of-the-revision)). It changes three things the plan above decided, and where the two disagree this section wins: the prices and their currency ([Currency](#currency)), the catalog ("Catalog or not" in [Decisions](#decisions-to-confirm)) and how the second currency a price is shown in is chosen. Everything else stands, the gate included: these three pull requests need no checkout, so they are built before it.

### Decided by the owner on 2027-01-02

| Decision | Decided |
| --- | --- |
| The prices | Basic 5 USD, Standard 15 USD, Premium 25 USD, in place of 99, 199 and 349 SAR |
| The price of record | The US dollar. Packages are stored, quoted, charged and refunded in US cents; nothing is converted at the peg any more |
| The currency a visitor sees | Their country's, approximately, beside the dollar price |
| How the country is known | Cloudflare's proxy in front of `marhab.app`, which adds the `CF-IPCountry` header |
| The sandbox | The owner has opened a Paddle sandbox account (the [sandbox run](#sandbox-run)'s step 1). The live account's approval stays the gate's first item |

### Dollar prices (P6-10)

- **`packages.price` is in US cents**: 500, 1500 and 2500, set by a migration. So the upgrades are 10 USD (Basic to Standard), 20 USD (Basic to Premium) and 10 USD (Standard to Premium).
- **What was already granted stays as it was.** A `Snapshot` gains `currency` (`SAR` when missing, so every stored snapshot reads as before) and `entitlements` a `paid_currency` column defaulting to `SAR`; no stored row is rewritten. `Entitlement::quote` for an upgrade from a package granted in SAR takes that package's price at the peg (`halalas × 4 / 15`, today's `money::charged_in`, kept for this alone), so the difference is in cents. A package that cost more in SAR than the new one does in dollars (Basic at 99 SAR was 26.40 USD, more than Premium's 25) isn't an upgrade: the operator ends it and grants the new one, if the owner wants that.
- **Orders** are in cents: `due` is what is charged, and `charged_amount` and `charged_currency` repeat it (`USD`). No order exists in production, since checkout never opened, so nothing is migrated.
- **`src/support/money.rs`** writes dollars as the price («5 دولارات», "$5") and, beside it, the approximate amount in a shown currency, as it does today beside SAR. `CHARGED_IN`, `fee` and the wording «تُدفع … دولاراً أمريكياً عبر Paddle» go: the price is the charge.
- **`exchange_rates` are per US dollar.** The migration multiplies each stored rate by 3.75, and SAR joins the shown currencies as the twelfth, at the peg. `currency:rate` then takes a rate per dollar.
- **The words change together:** pricing and its `Product` data (`USD`), the Package tab, the Overview, the FAQ (`faq::Facts`), `packageRules`, the README, `docs/prd.md`, and the terms' sentence that packages are priced in Saudi riyals, which is the owner's text to approve.
- **For the owner to weigh:** Paddle's public fee is about 5% plus 50 US cents a transaction (to verify, as the facts table says), so about 75 cents of a 5 USD sale and 1 USD of a 10 USD upgrade. With tax included, a Saudi buyer's 15% VAT also comes out of the 5 USD.

### The Paddle catalog (P6-11)

The plan gave each transaction a one-off price, since "upgrade differences vary". They don't: an upgrade is the new package's price less the current one's, so three packages have three upgrades, and everything sold fits a catalog of three products and six prices.

| Product | Price | USD |
| --- | --- | --- |
| Basic | Full | 5 |
| Standard | Full | 15 |
| Standard | Upgrade from Basic | 10 |
| Premium | Full | 25 |
| Premium | Upgrade from Basic | 20 |
| Premium | Upgrade from Standard | 10 |

- **The `packages` table is the source; Paddle's catalog is made from it.** `paddle:catalog` reads Paddle's products and prices and prints what differs from the packages on sale; with `--apply` it creates what is missing. Nothing is made by hand in Paddle's dashboard. Each product is named after its package in both languages, with tax category `standard`; each price has `tax_mode: internal` and a quantity of exactly 1, and carries the package's slug (and the one upgraded from) in its `custom_data`, so the command recognises its own.
- **A `paddle_prices` table** keeps Paddle's ids: the environment (`sandbox` or `live`, so the two never mix), the package, the package upgraded from (or none), Paddle's product and price ids, and the amount and currency the price was created at. `PADDLE_PRODUCT_ID` and its setting go.
- **A changed price is a new Paddle price.** `--apply` creates the new one and archives the old, so a past transaction keeps the price it was sold at (that an archived price stays on its transactions, and can't be sold again, is to confirm in the sandbox). A package no longer on sale has its prices archived.
- **`Api::create_transaction` sends the catalog price's id** when `paddle_prices` holds one for the order's package and upgrade at exactly the order's amount and currency. Otherwise it sends today's one-off price on the package's catalog product, which covers an order whose snapshot is older than a price change and an upgrade from a package granted in SAR. Without any product for the package, the order is refused as Paddle refusing is today, and the log says to run `paddle:catalog --apply`.
- **Before activating**, the transaction's item must also name the catalog price the order was created with, beside the quantity, unit price and currency the plan already checks.
- **The client** (`src/support/paddle.rs`) gains listing, creating and updating products and prices, each tested with `client::fake()`. The [sandbox run](#sandbox-run) gains a step: `paddle:catalog --apply` against the sandbox, then a transaction by catalog price id, read back. The gate's item 6 becomes whether a transaction takes a catalog price id, and a one-off price on a catalog product.
- **Startup:** while `CHECKOUT` isn't `requests`, the server warns if a package on sale has no current price in `paddle_prices` for the environment.

### The visitor's currency (P6-12)

Today the second currency is the one asked for with `?currency=`, or the account's. With no choice made, it becomes the visitor's country's.

- **Cloudflare's proxy for `marhab.app` only.** `*.marhab.app` and invitations' own domains stay unproxied: guests' pages show no price, and the free plan refuses uploads over 100 MB, which guests' videos must never meet. Checked on 2027-01-02: the zone is on the free plan, `marhab.app` and `*.marhab.app` are A records and not proxied, and its SSL mode is Full.
- **The header.** The pricing page, the Package tab and the Overview read `CF-IPCountry` and take that country's currency if it is one of the twelve shown and has a recent rate; otherwise the dollar price stands alone. The order is: the currency asked for, then the account's, then the country's. The server can still be reached without the proxy, so the header can be forged: it only ever chooses which approximate amount is shown, never a price, a tax or what is allowed.
- **The dollar price is always shown**, with the local amount marked approximate, since Paddle charges the dollars (or its own conversion of them, the gate's item 2).
- **What the proxy changes besides**, each checked in this pull request or at the switch:
  - the visitor's address: behind the proxy every request comes from Cloudflare, so the throttles and the logs must read `CF-Connecting-IP` from Cloudflare's ranges only (the framework's trusted proxies, and nginx's real-IP settings in Forge);
  - the certificate's renewal, which already uses the `_acme-challenge` DNS record and so doesn't depend on the proxy;
  - caching: Cloudflare doesn't cache pages by default, and the pages that show a price are sent `private`, so no visitor is served another country's page;
  - Paddle's webhook: a rule that skips bot and firewall checks for `POST /api/webhooks/payment` ([Production](#production-step-by-step), step 6, which now applies);
  - the privacy policy: its hosting passage says no site is behind Cloudflare's proxy. It changes to say that the platform's own pages pass through Cloudflare, which sees the visitor's address and tells us their country, used only to choose the currency shown and not stored. The owner approves it.
- **The switch itself** is a production change the owner approves when this pull request is released: the proxy is turned on for the `marhab.app` record, then the site, sign-in, an upload in the dashboard and the pricing page's currency are checked, and it is turned off again if any fails.

### Pull requests

In this order, each into `saas`, before pull request 3:

- **A. Dollar prices** (P6-10).
- **B. The Paddle catalog** (P6-11), with its sandbox step.
- **C. The visitor's currency** (P6-12), released with the Cloudflare switch and the privacy policy's new passage.

### To confirm

| Question | Options | Recommended |
| --- | --- | --- |
| Who makes the sandbox catalog | The owner runs `paddle:catalog --apply` on their machine; or this cloud environment does, with `sandbox-api.paddle.com` allowed and a sandbox key entered in the secure form | This environment, for the sandbox only; the live catalog is made on the server |
| A price Paddle converts | Paddle's automatic currency conversion may charge some buyers in their own currency at its rate | As the plan says: off if Paddle allows it, otherwise stated on the review page |
| Countries outside the twelve currencies | The dollar price alone; or more currencies | The dollar price alone |

### Progress of the revision

- **Pull request A** (P6-10, dollar prices) is merged into `saas` and runs on staging.
- **Pull request B** (P6-11, the catalog) is merged into `saas` and runs on staging, whose database holds the sandbox's six price ids. It was built as: `paddle_prices`, `paddle:catalog`, the client's catalog calls, and `create_transaction` taking what `PaddlePrice::sold_for` finds. `PADDLE_PRODUCT_ID` is gone. `orders.paddle_price_id` exists for the check before activating, which the pull request that builds activation writes and reads.
- **The sandbox's catalog** was made on 2027-01-02 through Paddle's API, in the shape the command makes it, at the owner's word, before the command existed. Run against the sandbox the same day, `sandbox_transactions` found the three products and six prices in place, changed nothing and kept their ids.
- **Seen in that run, for the gate:** Paddle refuses every transaction (`transaction_default_checkout_url_not_set`) until the account has a default payment link, set in Paddle's dashboard, so whether a transaction takes a catalog price id, or a one-off price on a catalog product, is still to see. `SAR` isn't a currency Paddle takes for a transaction, which settles that nothing is charged in it.
- **Seen once the owner had set the default payment link** (`https://staging.marhab.app`, 2027-01-02): a transaction is created by a catalog price id, and by a one-off price on a catalog product; it starts `draft`, not `ready`, with no tax until a buyer's country is known; its `checkout.url` is the payment link with `?_ptxn=`; both were cancelled through the API. The gate's question about the catalog is settled.
- **Pull request 3** (P6-4, applying Paddle's state) is built, with four things the plan above left open or said otherwise:
  - the webhook's address is `/api/webhooks/payment`, as the owner set the sandbox's destination;
  - no tolerance on the signature's timestamp, since whether Paddle signs a retry afresh is still unverified, and a replayed event does nothing;
  - a refused payment leaves Paddle's transaction as it was, so `failed` is the event's word, taken only while the API says the transaction is still `draft` or `ready`;
  - what was refunded is the sum of the approved refunds and chargebacks Paddle lists for the transaction, read afresh on every adjustment event, so the same adjustment told of twice is counted once; one in another currency is the new problem `refund_currency`.
- **Pull request 3 is merged** and runs on staging, whose webhook refuses what isn't signed. No event of Paddle's own had arrived when pull request 4 was written.
- **Pull request 4** (checkout) is built, for everyone on staging: the owner set staging to `CHECKOUT=open` on 2027-01-02, and live stays `requests`. Where it differs from the plan above:
  - the acknowledgement for a package without the invitation's design is ticked on the Package tab, beside that package's pay button, since `orders::store` creates the order before the order's page exists; the order's page says it again;
  - the order's page gives Paddle.js the transaction's id, the account's email and the Arabic locale, nothing else;
  - the pages outside the Package tab (the Overview, pricing, the FAQ) still speak of asking, until pull request 8;
  - the sandbox's default payment link is still the site's root; it should become `https://staging.marhab.app/pay`, the page that opens a transaction named by `?_ptxn=`.
- **The order of work**, as the owner put it on 2027-01-02: the integration is built and tried on staging with the sandbox; the live site stays on `CHECKOUT=requests` until the whole of it is ready, and Paddle's review of the live account is asked for then.

## Database changes

| Migration | Change |
| --- | --- |
| `create_orders_table` | `orders`, with foreign keys to `users`, `invitations`, `entitlements` (`entitlement_id` and `replaces_id`), all `ON DELETE SET NULL`, and to `packages`; `activated_at`; the unique `paddle_transaction_id`; the partial unique index `orders_open`, in raw SQL |
| `create_payment_events_table` | `payment_events`: Paddle's event id (unique), its type, `occurred_at`, a nullable `order_id` (set null on delete), the outcome and `created_at` |

`entitlements.source` is a text column, so `order` needs no migration. Both tables are new, so the previous release still runs on the migrated database. **But a release without pull request 1 can't read an entitlement whose source is `order`**, because its enum has no such value, and would fail on that invitation. The rule is therefore:
- before `CHECKOUT` is first set to `admins`, the release Forge would roll back to must also contain pull request 1;
- once any order has activated a package, a rollback never goes to a release without it.

Since pull request 1 goes out with Phase 9's site release, this holds as long as the releases run in the order below.

## Routes

- `POST /dashboard/invitations/{invitation}/orders` (`dashboard::orders::store`), `GET /dashboard/invitations/{invitation}/orders/{order}` (`show`) and `DELETE /dashboard/invitations/{invitation}/orders/{order}` (`destroy`, which cancels).
- `POST /dashboard/invitations/{invitation}/orders/{order}/confirmation` (`dashboard::order_confirmations::store`): reads the transaction from Paddle and applies it. Throttled, as `orders::store` is.
- `GET /dashboard/orders/{order}/receipt` (`dashboard::order_receipts::show`), for the account's orders, including those of a deleted invitation.
- `GET /pay` (`payments::show`): Paddle's default payment link, at the platform's host.
- `POST /api/webhooks/payment` (`webhooks::payment::store`), at the platform's host only, with `Hosts` passed into `routes::api::routes`.
- The Package tab, the Overview, the list and the account get props for the open order, the history and `checkout`.
- Console: `payments:reconcile`, `order:list`, `order:refund`; `package:grant --order`; `package:end`'s refusal.

## Affected files

| File | Change |
| --- | --- |
| `src/models/order.rs`, `src/models/payment_event.rs`, `src/models/mod.rs` | New: `Order` (statuses, `may_become`, `apply`, factory, policy) and `PaymentEvent` |
| `src/models/entitlement.rs` | `EntitlementSource::Order`. `quote` and `grant_as_quoted` take a `Snapshot` and the package's id, and the grant takes its source. New `end_by_id` |
| `src/console/packages.rs` | Passes the live package's snapshot. Adds `--order` and `package:end`'s refusal |
| `src/models/invitation.rs`, `src/models/user.rs` | Deleting cancels open orders. Orders are kept with the invitation or account unset |
| `src/support/paddle.rs` | New: the Paddle client (create, read and cancel a transaction, its invoice, read adjustments and ask for a refund), in pull request 2, and the signature check, in pull request 3. It has no call for `GET /currencies`: no later pull request needs one, and whether SAR is charged is answered by the sandbox run's SAR transaction |
| `src/support/money.rs` | `charged`: SAR halalas to the charge currency at the peg, and its wording |
| `src/support/checkout.rs` | New: the `CHECKOUT` setting, `is_open_for`, and the startup warnings |
| `src/config/services.rs` | The `Paddle` and `Checkout` sections |
| `src/app.rs`, `src/routes/web.rs`, `src/routes/api.rs` | `Hosts` passed to the api routes, and the routes above |
| `src/http/handlers/dashboard/orders.rs`, `order_confirmations.rs`, `order_receipts.rs`, `packages.rs`, `overviews.rs`, `invitations.rs`, `src/http/handlers/account/mod.rs`, `src/http/handlers/payments.rs` | New handlers. The Package tab's offers, open order and history; the account's purchases; `/pay` |
| `src/http/handlers/webhooks/payment.rs`, `src/http/handlers/mod.rs` | New: the webhook |
| `src/http/handlers/marketing/faq.rs`, `pricing.rs`, `mod.rs` | `Facts::checkout`. The answers and the `Product` data follow the setting |
| `src/console/orders.rs`, `src/console/site_stats.rs`, `src/console/mod.rs` | New commands, the hourly and daily tasks, and the stats |
| `database/migrations/` | The two tables |
| `resources/js/pages/Dashboard/Order.vue`, `resources/js/pages/Pay.vue`, `resources/js/orders.ts`, `resources/js/paddle.ts` | New: the review and status page, the payment link's page, the statuses' words, and loading Paddle.js and opening the overlay |
| `resources/js/pages/Dashboard/Package.vue`, `lifecycle/PackagePanel.vue`, `lifecycle/PackageRequests.vue`, `Overview.vue`, `InvitationCard.vue`, `RsvpLimitNotice.vue`, `lifecycle/StoragePanel.vue`, `Account.vue`, `resources/js/types.ts` | Pay buttons, the design note, the open order, the history, and «لا تستطيع الدفع عبر الإنترنت؟». The words follow the setting |
| `resources/js/pages/Marketing/Pricing.vue`, `Landing.vue`, `resources/js/packages.ts` | The steps, the charge currency and the refund rule |
| `resources/legal/terms.json`, `refunds.json`, `privacy.json` | Pull request 1, then without Paddle by the owner's decision of 2027-01-01, and Paddle's part back in pull request 8, as described [above](#legal-text-pull-request-1-then-pull-request-8) |
| `Cargo.toml` | `hmac = "0.13"`, with the reason |
| `deploy/production.env.example` | `CHECKOUT` and the `PADDLE_*` names, empty |
| `tests/` | `paddle.rs` (each call through `client::fake()`), `paddle_sandbox.rs` (the sandbox run, ignored), `orders.rs`, `checkout.rs`, `paddle_webhooks.rs`, `reconciliation.rs`, `receipts.rs`, `refunds.rs`, and orders in `tenancy.rs` |
| `README.md`, `AGENTS.md`, `docs/prd.md`, `docs/backlog.md`, this file | The flow, the commands, the settings, the rules and the charge currency |

## Acceptance criteria

- With `CHECKOUT=open`, a couple chooses a package on the Package tab and sees its exact fee in SAR and as charged, what it includes and its period. They pay in Paddle's overlay, then see the package active and the invitation ready to publish, with no one stepping in.
- A package activates only once the server has read from Paddle's API, with its own key, a paid transaction holding exactly the item it created. The browser's word never counts, and neither does a webhook's payload alone.
- The webhook refuses every request while its secret is unset, and any body without a valid signature.
- A repeated, late or out-of-order event never activates twice, never undoes a later state, and never changes an order it doesn't belong to. An event that failed half-way is applied in full when Paddle retries.
- An interrupted checkout can be continued or cancelled from the Package tab, and a failed payment can be retried. A quote that changed meanwhile is never activated at the old amount. A payment on an old transaction is listed for the operator.
- A paid order that can't be activated is never lost. The couple are told it is being reviewed, and `order:list --problems` shows it.
- The couple see every purchase of their account, with its status in words and Paddle's receipt, also after deleting the invitation.
- Deleting a paid invitation or an account works, and keeps its orders.
- `package:grant` still activates a package by hand, logged with its note, and can resolve a paid order. `package:end` won't end an order's package without `--force`.
- A refund approved by Paddle, whether asked with `order:refund`, made in Paddle's dashboard or made by Paddle itself, ends only the package that order bought, if it is still active, as Phase 5's rules say. A partial refund ends nothing.
- A package that doesn't include the invitation's design is never sold without the couple being told and acknowledging it.
- With `CHECKOUT=requests` everything is as before this phase, and no dynamic page claims online payment. With `open`, no page says there is no online payment or that packages are activated by hand, and a couple who can't pay online can still ask.
- No Paddle secret is in the repository, the tests or the logs.
- Owies & Israa's invitation (complimentary and kept) can't be given an order, whatever its lifetime, and is untouched. The isolation tests show one account can't see, confirm, cancel or get the receipt of another's order.

## Test scenarios

**Feature tests** (`#[laravel::test]`, `client::fake()` with `prevent_stray_requests`, webhook bodies signed in the test):

- **Orders:**
  - a first purchase, an upgrade for the difference, and a new period after a lapse;
  - a complimentary invitation refused, and again after its lifetime is over;
  - a kept invitation whose purchase would unpublish it, refused;
  - a cheaper package refused;
  - a second order cancelling the first, with its Paddle transaction;
  - Paddle refusing or timing out: no order left open, and the message shown;
  - checkout closed for the account: the handler refuses, not only the page;
  - the throttle;
  - the charged amount for each package and upgrade (26.40, 53.07, 93.07, 26.67, 66.67 and 40.00 USD), or, if SAR is supported, the SAR amounts.
- **The order's own snapshot:** the package's price and days edited between ordering and paying. The activation uses the order's snapshot, and the entitlement's snapshot is the order's.
- **The design:** an order for a package without the invitation's theme, refused without the acknowledgement and accepted with it; the tab's note naming the cheapest package that includes the theme.
- **Signature:**
  - the secret unset (every request refused);
  - valid, with the wrong secret, with the body changed by one byte, and with `ts` changed;
  - `ts` outside the tolerance, as decided at the gate;
  - two `h1` values with one valid;
  - a missing or malformed header, and an empty body.
- **Events (each confirmed through the faked API):**
  - `paid` then `completed`: one activation;
  - `completed` alone;
  - the same event id twice;
  - `payment_failed` after `paid`: stays paid;
  - `paid` after `canceled`, through the conditional update: activates if the quote holds, with `paid_after_cancel` listed;
  - a payload saying paid while the API says `ready`: nothing activates;
  - an item, quantity or unit price different from the order's: `items`;
  - a total with tax added, or in another currency: activates, and the total is stored;
  - an unknown transaction, and an ignored event type;
  - a refund `adjustment.created` still pending, then `adjustment.updated` approved, which ends the package only then;
  - a partial refund, a chargeback and a chargeback reversal;
  - the API not answering: `503`, and nothing recorded;
  - a failure after the event is recorded (the grant failing), then the same event again: applied.
- **Races:** the webhook and the confirmation applying the same payment give one entitlement. Tests send requests one after another (TD-3), and the conditional update is tested directly.
- **Activation refused:** a package granted by hand between the order and the payment; the period ending in between; the invitation deleted before the payment. Each gives `not_activated`, the couple's words and `order:list --problems`, and reconciliation doesn't retry it.
- **Recovery:**
  - continuing an open order, and cancelling it;
  - a stale quote cancelled, and the packages offered again;
  - an open order older than 7 days cancelled by `payments:reconcile`;
  - a payment the webhook missed, applied by `payments:reconcile`;
  - a late refund found by the daily adjustments read.
- **Refunds:**
  - `order:refund` full and partial, confirmed and declined, and on an unpaid order (refused);
  - Basic bought, upgraded to Premium, then the Basic order refunded: Premium stays, and the order is listed `refund_of_replaced`;
  - a paid Basic ended by the operator and replaced by a complimentary package, then refunded: the complimentary package stays;
  - `refund_pending` after 3 days.
- **Manual:** `package:grant --order` on a `not_activated` order; on another invitation's order (refused); on an unpaid one (refused). `package:end` on an order's package, with and without `--force`.
- **Receipts and history:** the account's purchases; one from a deleted invitation; another account's receipt (403); an unpaid order (no receipt); Paddle without an invoice yet.
- **The setting:**
  - each page's words under `requests`, `admins` (an admin sees checkout, a customer doesn't) and `open`;
  - the "can't pay online?" link under `open`;
  - `open` with Paddle unset counting as `requests`, with the warning naming what is missing;
  - the FAQ and pricing's structured data following the setting.
- **Deleting:**
  - an invitation with a paid order and an active entitlement: deleted, with the order kept, its `entitlement_id` unset and `activated_at` kept;
  - an invitation and an account with an open order: cancelled with Paddle;
  - an account with paid orders: kept, with the account unset.
- **`/pay`:** the page loads for anyone; a signed-in owner is sent to their order.
- **Isolation** (`tests/tenancy.rs`): another account's order page, confirmation, cancellation and receipt are refused.
- **Migration:** on a copy of the production database, nothing changes but the two new tables.

**Text guards** (tests that read the words):
- With `CHECKOUT=open`, no page, FAQ answer or structured data says «لا يوجد دفع إلكتروني», "no online payment", "activated by hand" or «نفعّلها يدوياً». With `requests`, none says the payment is online.
- Wherever a fee is shown before paying, the charge currency is stated if it isn't SAR.
- The refund rule reads the same in `packageRules`, the FAQ and the refund policy.
- Until pull request 8, no policy names Paddle and the terms and refund policy say online payment is not offered yet. From pull request 8: the refund policy mentions Paddle's own refunds, the privacy policy names Paddle, and the terms keep purchase records after deletion (#92's guard, restored).
- `legal:check` still fails while a policy has an owner marker.

**Browser checks** (pull request 9, in Chromium at 360 and 1280 px, against the sandbox, on staging or the developer's machine):
- the journey from the Overview's next step to an active package and publishing, with Paddle's test card;
- the overlay opening and closing;
- a declined test card, then a retry;
- closing the tab during payment and continuing later;
- a cancelled order, and an upgrade;
- the design note and its tick;
- the account's purchases, and a receipt opening Paddle's invoice;
- `/pay?_ptxn=` opening the checkout;
- every status's words;
- `lang="ar"`, `dir="rtl"`, no overflow, 44 px controls, the focus ring, and no console error.

## Pull requests

1. **Orders, the settings and the policies** (P6-2, PAY-11):
   - the two tables, with the keys set to null on delete;
   - `Order` with its statuses and `may_become`, and `PaymentEvent`;
   - `EntitlementSource::Order`, `quote` and `grant_as_quoted` on snapshots, and `end_by_id`;
   - `money::charged`;
   - the `Paddle` and `Checkout` settings with their startup warnings;
   - deleting invitations and accounts;
   - the three policies rewritten, true in every state, with owner markers, and the refund rule in `packageRules`, the FAQ and the README.

   There is no Paddle call and no checkout page yet. It is merged into `saas` before Phase 9's site release. Its Paddle passages were then moved out of the policies by the owner's decision of 2027-01-01 (see [Legal text](#legal-text-pull-request-1-then-pull-request-8)), so the policies are approved for the site's release without them; the refund rule and the rest of pull request 1 stay.
2. **The Paddle client** (P6-3): `src/support/paddle.rs` on the framework's HTTP client, with timeouts and no secret in a log, each call tested with `client::fake()`. The developer runs it against a sandbox account, as [Sandbox run](#sandbox-run) says, and writes the answers of [the gate](#the-gate-before-pull-request-3) into this plan.

   **Gate:** pull request 3 starts only once every item of the gate is settled, the Paddle account first.
3. **Applying Paddle's state** (P6-4):
   - `Order::apply`, with activation from the order's snapshot in one database transaction;
   - the webhook route, the signature (and the `hmac` dependency) and the refusal without a secret;
   - the API read before acting;
   - `payment_events` and the forward-only statuses;
   - refunds ending the order's own entitlement, and the problems;
   - an adjustment's `totals.currency_code` checked against the order's charged currency before its amount is recorded: under Paddle's automatic currency conversion it may be in the currency the buyer saw, and an amount in another currency is listed for the operator, never compared with `charged_amount`.
4. **Checkout, for admins first** (P6-3, P6-9):
   - `orders::store`, `show` and `destroy`, with its refusals and throttle;
   - `Order.vue`, Paddle.js and `/pay`;
   - the confirmation route;
   - the design note and acknowledgement;
   - the Package tab's pay buttons under `CHECKOUT=admins`.
5. **Interrupted checkout and reconciliation** (P6-5, P6-8): the open order on the tab and the Overview, retrying, stale quotes, `payments:reconcile` with its hourly and daily runs, `order:list`, and the stats.
6. **Purchase history and receipts** (P6-6): the account's purchases, the tab's history and the receipt.
7. **Refunds and manual activation** (P6-7, PAY-11): `order:refund`, chargebacks and their reversals, `package:grant --order`, and `package:end`'s refusal. Two points from pull request 2:
   - a refund's `POST /adjustments` that timed out may still have reached Paddle, so `order:refund` lists the transaction's adjustments before asking again, and asks only if none is pending or approved for that request;
   - a "full" refund of an order already partly refunded may have to be asked as a partial one for the remainder (the sandbox run's step 5 says).
8. **Open checkout and its words** (P6-9, PAY-12):
   - every dynamic page's wording following `CHECKOUT`;
   - the "can't pay online?" link;
   - the blocked buyer countries pointed to asking;
   - the statuses' words and `Facts::checkout`;
   - pricing's data and the landing page;
   - the Paddle passages added back into the approved policies, keeping every answer the owner filled, from the reversed diff of #94 (`git diff 84e5200 policies-without-paddle -- resources/legal`, never the files of 84e5200 wholesale), updated with the gate's answers and with only the seven Paddle markers, the finer rule on refunding a replaced or partial payment back in "What a refund does", and #92's guard back in `tests/legal.rs` in place of `the_policies_offer_no_online_payment_before_checkout_opens`. The owner approves the policies again before this pull request is released. This pull request also makes `legal:check` block again: `continue-on-error` back to failing on pull requests into `main` and pushes to it in `.github/workflows/ci.yml`, and the deploy script's `|| echo` removed (the owner released the site with draft policies on 2027-01-01, so the check only reports until then);
   - README and AGENTS.
9. **The sandbox gate, browser check and docs**, on staging or the developer's machine, with real signed webhooks.

Each follows the usual process: a review, the fixes, green CI, then merged into `saas`. It is released to `main` with your approval, in the order of [Production, step by step](#production-step-by-step). Checkout opens to customers only at its last step.

## Decisions to confirm

| Decision | Options | Recommended |
| --- | --- | --- |
| The currency charged (**decided by the owner on 2027-01-02**) | SAR, if Paddle supports it; otherwise USD at the 3.75 peg; or priced in USD | **Decided: priced and charged in US dollars**, 5, 15 and 25 (see [the revision](#revision-of-2027-01-02-dollar-prices-the-catalog-and-the-visitors-currency)) |
| Automatic currency conversion | Off; on, with the wording | Off if Paddle allows it. Otherwise on, with «قد يعرض Paddle المبلغ بعملة بلدك بسعر صرفه», and the charged total shown from Paddle's report |
| Tax | Prices include tax (Paddle takes it out); or tax is added at checkout | Included, so the fee the pages state is what is paid. You receive less where tax is higher. A tax Paddle adds anyway is shown, and isn't a problem |
| The refund rule (**decided by the owner on 2027-01-01**) | Keep "7 days, if never published", which Paddle will likely refuse; an unconditional 14 days; 14 days unless the invitation has been shared or has RSVPs, if Paddle accepts a condition | **Decided: the shortest window Paddle accepts, in full, only while the invitation has not been shared and has no RSVPs, if Paddle accepts that condition.** "Shared" is read as "published": the app can see a publish, not a link being sent. The gate asks Paddle; if it insists on no condition, the owner decides again before pull request 8's policy text is approved. Until then it is the rule for today's packages, granted by hand, with no Paddle marker in the policy |
| Catalog or not (**decided by the owner on 2027-01-02**) | A catalog product and price per package; one catalog product with a non-catalog price per transaction; everything non-catalog | **Decided: a catalog**, three products and six prices made from the `packages` table by `paddle:catalog` (see the revision) |
| Overlay or inline checkout | Overlay; inline in the order page | Overlay: less to build and test, and the order page stays ours |
| The event that activates | `transaction.paid`; `transaction.completed`; whichever comes first | Whichever comes first, confirmed by the API, since both mean the payment was captured |
| Webhook trust | Apply the signed payload; or read the transaction from the API before acting | Read the API before acting, one call per payment event, so a leaked secret can't activate anything. A `503` when Paddle's API is down, with reconciliation behind it |
| Signature tolerance | 5 seconds (as the SDKs do); 5 minutes; none | 5 minutes if retries are signed again; none if they keep the first `ts`. Replays are harmless with event ids and the API read |
| Rollout | One release straight to everyone; a setting with an admins-only stage | `CHECKOUT=requests`, `admins` and `open`, so the owner tests live before customers see it, and can go back |
| The design a package excludes | Refuse such an order; allow it with a note; allow it with a note and an acknowledgement | A note on the tab, and an acknowledgement the server requires |
| Orders when deleting | Deleted with the account; kept with the account unset | Kept with the invitation and account unset, so later refund or chargeback events still find their order. The privacy policy says so |
| What is kept of Paddle's events | The whole payload; ids, type and outcome only | Ids, type and outcome only, for a year |
| The account's email | Fill in Paddle's checkout with it; let the couple type it | Fill it in (they can change it). The privacy policy says so |
| Payment problems view | Console now, an admin page in Phase 10; an admin page now | Console now (`order:list --problems` and reconciliation's output), and the page with Phase 10's administration |
| Refunds | From Paddle's dashboard only; `order:refund` too | Both, applied the same way from Paddle's adjustments |
| Old open orders | Kept; cancelled after some days | Cancelled after 7 days with their transactions. If Paddle can't cancel one, a payment on it is listed |
| The sandbox gate | Staging; the developer's machine; this cloud environment | Staging (P9b-14, provisioned during this phase), or the developer's own machine if staging isn't ready. It is required before live. This cloud environment can't receive webhooks |
| Asking after checkout | Removed; kept as a fallback | Kept under `open` as «لا تستطيع الدفع عبر الإنترنت؟ راسلنا», for blocked countries and cards |
| The policies before checkout (**decided by the owner on 2027-01-01**) | Approve #92's policies, true in every state, once Paddle answers their markers; move the Paddle passages out, approve now, and approve again with checkout | **Decided: move them out.** The policies say online payment isn't offered yet and are approved for the site's release. Pull request 8 adds the Paddle passages back from #92's text (commit 84e5200), and they are approved again before `CHECKOUT=open` |

## Risks

- **Paddle doesn't approve the account or `marhab.app`.** The review checks the business, the Acceptable Use Policy, the refund policy and that the policies are reachable. The policies approved with Phase 9's site release say online payment isn't offered yet and don't name Paddle. If Paddle's domain review asks for policies that name it, pull request 8's policy text (true in every `CHECKOUT` state) is released, approved, ahead of pull request 8's other changes. The refund rule may have to change, and a manual review may take a week. The gate makes the account a hard stop before pull request 3. Until approval, `CHECKOUT=requests` keeps today's way of asking.
- **SAR isn't charged.** Then the couple pay in USD, converted by their bank or by Paddle. This is stated plainly on every fee, at the fixed peg, so the SAR price stays the price of record, and the order keeps what Paddle actually charged.
- **Saudi payment methods.** If Paddle doesn't route mada, a mada-only debit card can't pay. Most are co-branded with Visa or Mastercard, which can. STC Pay isn't expected. The help page says which methods work once they are known. This may cost sales, and is for the owner to weigh.
- **Buyers Paddle blocks.** Some of the eleven shown currencies' countries, Sudan above all, may be sanctioned or blocked. Those buyers keep the way to ask, and the pages don't promise them online payment.
- **Payouts.** The owner's country and bank must be ones Paddle pays out to, in USD, EUR or GBP. This is the gate's first item.
- **A payment taken but no package.** Reconciliation catches lost webhooks within an hour. A refused activation is kept as `not_activated`, with words for the couple and a listed problem. Nothing is dropped silently, and nothing retries it automatically.
- **Paying the wrong thing.** The server creates the transaction, and Paddle.js only receives its id. Activation reads the transaction from Paddle and checks its item, quantity and unit price.
- **A leaked webhook secret.** With the payload alone, a forged `transaction.paid` would activate a package for free. That is why activation reads the transaction from Paddle's API, with the server's API key, before acting. A leaked secret then lets someone only trigger those reads. The secret is rotated in Paddle, and two `h1` values are accepted while it rotates. A leaked API key is worse, since it reaches Paddle's account: it lives only in Forge's `.env`, with only the permissions these calls need.
- **Double activation.** Event ids are unique, statuses only move forward, the order changes with a conditional update below `paid`, everything is one database transaction, and the partial unique index allows one active entitlement.
- **Refunds ending the wrong package.** A refund ends only the entitlement its order activated, and only while that one is active. Anything else is listed.
- **Rolling back past pull request 1.** An older binary can't read an `order` entitlement. Pull request 1 goes out with Phase 9's site release, long before the first order, and rollbacks never go earlier once one exists.
- **Cloudflare blocking Paddle.** Bot protection or firewall rules in front of `marhab.app` could challenge Paddle's POSTs, and webhooks would then never arrive. A rule lets `/api/webhooks/payment` through; reconciliation covers it if something slips.
- **Network.** Production must reach `api.paddle.com`. The sandbox gate needs a machine Paddle can reach. This cloud environment needs the owner's approval for Paddle's sandbox hosts, and even then can't receive webhooks.
- **Refunds pending.** Live refunds wait for Paddle's approval. The package stays until then, and a refund pending more than 3 days is listed with its age.
- **Fees on small amounts.** Paddle's fee (about 5% plus 50 cents, to verify) takes a larger share of a 100 SAR upgrade. That is a business point for the owner, not a code one.
- **Owies & Israa's invitation.** It is complimentary and kept. `orders::store` refuses it whatever its lifetime, so checkout never reaches it, and tests keep it so.

## Production, step by step

For the owner, in this order.

1. **Phase 9's site release, with pull request 1.** Pull request 1 is merged into `saas` first, with the Paddle passages moved out of the policies (your decision of 2027-01-01). You approve the three policies as they are now (their owner markers filled in, `approved` set), so `legal:check` passes (it only reports drafts in CI and the deploy until pull request 8). None of their markers waits for Paddle. Then the public site goes out as [Phase 9's steps](phase-9.md#production-step-by-step) say. Pull request 1 is inert there: `CHECKOUT` is `requests` and nothing calls Paddle. Every Phase 6 release comes after this one.
2. **Paddle account: the hard stop.** Sign up for Paddle Billing, complete the business verification for your country and bank, and confirm that Paddle will pay out to that bank. With Paddle, settle the gate's items 1, 2, 3, 9, 10, 11 and 12: the currency, tax, refund window, payment methods, buyer countries and whether you may buy from yourself to test. Tell the lead the answers. Nothing after pull request 2 is built until then.
3. **Sandbox account**, separate, at sandbox-vendors.paddle.com: an API key, a client-side token, the catalog product if used, the default payment link, and a webhook destination. The destination is staging's, or the developer's machine's, `/api/webhooks/payment`, with the events `transaction.paid`, `transaction.completed`, `transaction.payment_failed`, `transaction.canceled`, `adjustment.created` and `adjustment.updated`. The values go into that machine's `.env`, never into a message or a document.
4. **Staging** (P9b-14), provisioned now if it can be. Otherwise the developer's own machine. The [sandbox gate](#testing-and-the-sandbox-gate) runs there with real signed webhooks, and must pass. This cloud environment can't replace it. Approve the Paddle sandbox hosts for this cloud environment only if the lead asks, for the outgoing checks.
5. **Live setup**, in the live Paddle account:
   - submit `marhab.app` for domain approval (Checkout › Website approval), and wait for it;
   - set the default payment link to `https://marhab.app/pay`;
   - create the API key, with only transactions, adjustments and invoices;
   - create the client-side token, and the product if used;
   - create the webhook destination `https://marhab.app/api/webhooks/payment` with step 3's events.
6. **Cloudflare.** First check in Cloudflare's DNS whether `marhab.app` is proxied (orange cloud): it isn't today, and then no Cloudflare rule is in Paddle's way. If it is, make sure no bot or firewall rule challenges `POST /api/webhooks/payment`: add a rule that skips them for that path. Check production reaches Paddle with `curl -sI https://api.paddle.com` from the server.
7. **Approve the policies again.** Pull request 8 adds the Paddle passages into your approved policies, keeping every answer you filled, and sets them back to drafts with only the seven Paddle markers: Paddle's approval of the account and its buyer terms' link, the currency charged and tax, Paddle's data terms and Paddle.js's cookies, how long purchase records are kept, how long Paddle takes to approve and pay a refund, and how its receipt lets a buyer ask for one. Fill them in with step 2's answers, read the text, and set `approved` again, in a pull request into `saas`, before releasing. `legal:check` stops the deploy while any is a draft.
8. **Backup**, with `deploy/backup.sh`, as for every release.
9. **Deploy** pull requests 2 to 8 with `CHECKOUT=requests`. Forge's previous release contains pull request 1 (step 1), so a rollback stays safe. Then add these to the site's `.env` in Forge, with values that contain no spaces:
   - `PADDLE_ENVIRONMENT=live`;
   - `PADDLE_API_KEY`;
   - `PADDLE_CLIENT_TOKEN`;
   - `PADDLE_WEBHOOK_SECRET`;
   - `PADDLE_PRODUCT_ID`, if used.

   Restart the daemon. The log must show no warning naming a `PADDLE_` setting.
10. **The live test**, if Paddle allows it (step 2). Set `CHECKOUT=admins` and restart. From the admin account, buy Basic for a test invitation of your own with a real card, or have someone else do it if Paddle forbids a seller's own purchase. Check:
   - the order page, the overlay and «تم الدفع وفُعّلت الباقة»;
   - the receipt, and Paddle's email;
   - `order:list` shows the order `paid`, with Paddle's total.

   Then `order:refund` it. After Paddle approves, the package ends and `order:list` shows `refunded`. `payments:reconcile` reports nothing to change.
11. **Open.** Set `CHECKOUT=open` and restart. Open the Package tab of a draft as a customer: the pay buttons and «لا تستطيع الدفع عبر الإنترنت؟» show. Pricing and help no longer say there is no online payment. Watch `order:list --problems` daily for the first weeks.

**To go back:** `CHECKOUT=requests` and a restart bring every page back to asking, with no deploy, and orders already paid are still applied from Paddle's events. To roll back the code, activate the previous release in Forge and restart the daemon. Never go to a release without pull request 1.

## Review of #91

Fable reviewed the plan before any code. The shape stayed; these changed.

| Found | Now |
| --- | --- |
| Deleting a paid invitation would fail on `orders.entitlement_id` and `replaces_id`, since `delete_rows` deletes entitlements | All of the order's keys are `ON DELETE SET NULL`. `activated_at` is kept on the order. The Deleting test covers it, and the terms' "Deleting…" section is among the legal changes |
| The race guard (`pending`, `failed`) contradicted forward-only: `paid` after `cancelled` must activate. A `500` after recording the event id would have made Paddle's retry a no-op | The guard is every rank below `paid`. The event row, the status and the grant are one database transaction. Paid-after-cancelled is tested through the conditional update |
| A refund ended whatever entitlement was active (`end_for`) | `end_by_id` ends the order's own entitlement, only while it is active. Otherwise the refund is recorded as `refund_of_replaced`. Tested with Basic→Premium then refunding Basic, and with a complimentary package in between |
| The amount check would have held honest payments (tax added, Paddle's currency conversion) | The server's item, quantity 1, unit price, currency and `custom_data` are compared. Paddle's total, tax and currency are stored for display. A decision on automatic conversion, with its wording |
| The release order collided with the legal gate in CI and the deploy | (Superseded, see [Legal text](#legal-text-pull-request-1-then-pull-request-8).) The policies are rewritten in pull request 1, true in every state, approved once before Phase 9's site release and Paddle's domain review. Phase 6 releases come after that release |
| A leaked webhook secret would allow a free activation | Activation reads the transaction from the API first. The webhook refuses everything while its secret is unset, with a test. The Risks sentence is corrected |
| Cancelling a `draft` or `ready` transaction was assumed | It is on the gate. If it isn't possible, a cancelled order stays payable, `paid_after_cancel` is listed, and the acceptance line says no changed quote is *activated* at the old amount |
| The account's approval wasn't a stop | It is the gate's first item, a hard stop before pull request 3 |
| Under `open` a couple who can't pay online had no way to ask; buyer countries weren't checked | «لا تستطيع الدفع عبر الإنترنت؟ راسلنا» stays. Buyer countries are on the gate |
| Paddle setup: the default payment link, Cloudflare's rules, a live self-purchase, retries and `ts` | `/pay` as the default payment link, a Cloudflare step, the self-purchase asked of Paddle, and the tolerance set by whether retries are signed again |
| Owies & Israa were protected only while their lifetime lasted | `orders::store` refuses a complimentary entitlement whatever its lifetime, and a kept invitation when the purchase would unpublish it. Both are tested |
| Checkout pages before the webhook | Applying and the webhook are pull request 3, the checkout pages pull request 4 |
| "Pull request 1 released alone" | The rule is about the release Forge would roll back to, and never going earlier once an order exists |
| Activation re-quoted the live package | `quote` and `grant_as_quoted` take the order's snapshot. The review page says "N days from activation" |
| Reconciliation gaps | A daily read of adjustments, the pending refund's age, no automatic retry of `not_activated`, refunded amounts in charged units, and `chargeback_reverse` listed |
| Hosts and the gate's machine | The hosts are named. This cloud environment can't receive webhooks, so staging or the developer's machine is the required gate |
| The refund rule | Stated as the owner's call, with the day-13 case and Paddle's own refunds in the policy |
| Smaller points | `Hosts` passed into the api routes; `orders::store` and the confirmation throttled; handlers enforce the setting; 66.67 USD tested; the PRD's "charged in SAR only" corrected; orders kept with the account unset; `payment_events` pruned after a year and counted |

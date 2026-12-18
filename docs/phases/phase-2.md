# Phase 2 plan: customer accounts

Status: approved on 2026-12-11, with the decisions as proposed. Implemented in #13 to #17. Covers backlog items P2-1 to P2-8 and requirements ACC-1 to ACC-8, NFR-1, NFR-2 and NFR-7.

The goal is that a person can make an account on the platform's domain, verify their email, sign in and out, recover a forgotten password, change their details, and delete their account with everything it owns. Platform administrators are kept apart from customers. Customers still can't create an invitation themselves: that is Phase 3. Until then, `invitation:create` gives an account one.

This plan uses the framework's own authentication throughout (`Auth`, `EmailVerification`, `Passwords`, `RequireVerifiedEmail`, `Throttle`, `PreventRequestForgery`, policies). Nothing here is a custom authentication mechanism; the only new middleware is the cross-site write guard (P2-8), which the framework doesn't offer.

## What exists today

| Today | Where |
| --- | --- |
| A `User` with `name`, `email`, `email_verified_at`, `password`, `remember_token`; no role | `src/models/user.rs`, `database/migrations/0001_01_01_000000_create_users_table.rs` |
| Accounts made only by `admin:create` on the server, with `email_verified_at` left empty | `src/console/create_admin.rs` |
| Sign-in at `/login` with a per-email-and-address limit of 5 failures a minute, "remember me", sign-out at `DELETE /session` | `src/http/handlers/sessions.rs` |
| `/dashboard`, scoped to the invitations an account owns by `InvitationPolicy`, no administrator bypass | `src/http/handlers/dashboard/`, `src/models/invitation.rs` |
| `/admin` on the platform redirects to `/dashboard` | `src/routes/web.rs` |
| Session cookies host-only, `HttpOnly`, `Secure` over HTTPS, `SameSite=Lax`, one name for every host (`SESSION_COOKIE`), 90-day lifetime | `deploy/production.env.example`; checked in a browser in the Phase 1 review |
| `PreventRequestForgery` as the framework sets it: a token unless `Sec-Fetch-Site` is same-origin | framework default |
| Mail on the `log` mailer, queue on `sync` | `.env.example`, `deploy/production.env.example` |
| Rate limits and password reset tokens in the cache store (`database` in production) | `deploy/production.env.example` |

## Design

### Accounts and roles (P2-6)

`users` gets a `role` column: `customer` or `admin`, default `customer`, with a `Role` enum on the model and `User::is_admin()`.

- **Customers** sign up, own invitations and reach `/dashboard`.
- **Administrators** are made only by `admin:create` on the server, which now sets `role = admin` and marks the email verified. They own no invitations through sign-up and reach `/admin` (Phase 10 fills it; in this phase it is a placeholder page that proves the separation).
- `InvitationPolicy` keeps no `before` bypass: an administrator has no power over a customer's invitation in this phase. Administrator access to customer data comes in Phase 10, deliberately and audited (ADM-6), not as a side effect of a role.
- A new `AdminPolicy::access` guards `/admin`: customers get 403. A customer can't become an administrator through any route; `role` is never accepted from a form.
- Accounts created by `admin:create` before this phase are the couple's. The migration keeps them as customers, so the live invitation's owner keeps their dashboard, and marks them verified (they were made by the server's operator, with no email to confirm).

`admin:create` is renamed in meaning only: it makes administrators. A new `account:create` makes a verified customer from the console, for support and for tests of the deploy, replacing what `admin:create` did for the couple.

`/admin` and `/admin/login` on the live invitation's own domain keep redirecting to the platform's dashboard and sign-in: those are the couple's old bookmarks. On the platform's domain, `/admin` becomes the administrators' area and `/admin/login` keeps redirecting to `/login`.

### Signing up (P2-1)

`GET/POST /register` on the platform's host only, behind `RedirectIfAuthenticated`. The form takes a name, email (lowercased, `unique(User::email)`) and a password with confirmation, validated by the framework's `password` rule, typed as `laravel::hash::Password` so the plain text never reaches a log. On success: create the customer, `auth.login`, send the verification link, go to the verification notice.

Sign-up is closed unless `REGISTRATION_OPEN=true`. Development and tests set it; the production example leaves it off until the platform launches (Phase 4 and 9), so nobody can make accounts on the live server before there is anything for them to do. A closed sign-up returns 404 for both routes and the sign-in page hides its link.

`unique(User::email)` tells someone who tries to sign up with a taken address that it is taken. That is the framework's behaviour and the common trade-off; the rate limits below stop it being used to list accounts. Password reset, which is the more sensitive form, never says whether an account exists.

### Email verification (P2-2)

`User` derives `MustVerifyEmail` and gets `From<&User> for mail::Address`. Routes on the platform's host behind `Authenticate`:

- `GET /verify-email`: the notice, marked `#[laravel::auth::page(verification_notice)]`.
- `POST /verify-email`: resend, `Throttle::per_minute(6).bucket("verification-resend")`.
- `GET /verify-email/{id}/{hash}`: the link, marked `verify_email`, `Throttle::per_minute(6).bucket("verification-verify")`. An expired or someone else's link goes back to the notice with a message instead of a 403 page.

`/dashboard` and everything under it moves behind `Authenticate` + `RequireVerifiedEmail`, so an unverified customer reaches only the notice, account settings and sign-out. ACC-1 asks for verification before publishing; requiring it before the dashboard is stricter, simpler, and costs nothing while there is nothing to do there unverified.

The verification and reset emails are bilingual (Arabic first), from copies of the framework's templates in `resources/views/vendor/laravel/auth/`. Their links are built from the request's host, and these routes exist only on the platform's host, so a link can only ever point at the platform; `TrustHosts` already refuses a forged `Host`.

### Password reset (P2-2)

`GET/POST /forgot-password`, `GET /reset-password/{token}` (marked `reset_password`), `POST /reset-password`, behind `RedirectIfAuthenticated`, with `Passwords<User>`:

- The same message whether or not the address has an account.
- The reset page checks the token first with `passwords.validate` and shows an "expired link" page rather than a form that will fail.
- Tokens are single-use, valid 60 minutes, kept in the cache store, which is `database` in production, so they survive a restart.
- A reset signs the account out everywhere (the framework's password fingerprint), and doesn't sign the user in: they sign in with the new password.
- A token is used up atomically: of two resets racing with one link, only the one whose delete of the token removes it goes on (`Passwords::reset`). In production the token is a row of the `database` cache store, removed by one `DELETE ... WHERE key = ? AND expiration > now`, and SQLite runs one write at a time, so only one delete counts a row.
- The reset page is sent with `Cache-Control: no-store` and `Referrer-Policy: no-referrer`, so no cache keeps the token and the font requests don't carry the page's address.
- A link that can't be sent is logged and the answer stays the same, so a failing mailer doesn't reveal which addresses have accounts.
- The token is in the link's path. The app's request log records paths, so it holds tokens, and Nginx's access log does too. A token works once, for 60 minutes, and only with its email, which isn't in the path; whoever reads the server's logs can already change the database. Logs shipped to an outside service must drop or mask `/reset-password/` paths (P11-4).

### Signing in and out (P2-1, P2-7)

Sign-in keeps its per-email-and-address limit and gains a per-address limit across all emails (`Throttle::per_minute(20).bucket("login")`), so one address can't try many accounts. The session id and CSRF token are regenerated at sign-in and sign-out (the framework does both). Sign-out also clears Inertia's history, and the dashboard turns on Inertia history encryption, so the back button can't show a signed-out user's pages.

### Rate limits (P2-7)

| Form | Limit |
| --- | --- |
| Sign-in | 5 failures a minute per email and address (exists); 20 attempts a minute per address; 20 failures an hour per account from any address, which a browser that signed in to that account before skips |
| Sign-up | 5 an hour per address; 100 a day across the platform (`.global()`), a brake on scripted sign-ups |
| Forgot password | 5 an hour per address; the framework sends at most one link a minute per account |
| Reset password | 10 an hour per address |
| Resend verification, open verification link | 6 a minute each (the framework's buckets) |
| Account settings changes that ask for the current password | 5 attempts a minute per account, shared by the email, password, other-devices and delete forms (`Throttle` counts per signed-in account) |

The per-account limit answers guesses spread over many addresses. It is a token bucket, so after a burst it lets one guess through every three minutes, and a successful sign-in empties it. Whoever sends wrong passwords for someone else's email can hold that account at its limit, which would lock its owner out; a `known_device` cookie exempts browsers that have signed in to the account before, so the most an attacker can do is delay sign-ins from new devices. Password reset (PR 3) is the way in from a new device while that lasts.

The cookie is encrypted and signed by the framework's `EncryptCookies` like every cookie of the `web` group, so it can't be read, edited or forged; it is `HttpOnly`, `Secure` wherever the session cookie is, `SameSite=Lax`, and host-only, so invitation subdomains never receive it. It lasts 90 days and is renewed at each sign-in.

**Invalidation.** Each of the following must stop existing cookies from exempting anyone:

- Password reset (PR 3) and password change (PR 4): whoever knew the old password may hold a cookie.
- "Sign out other devices" (PR 4): it ends the other devices' sessions, so it must end their exemption too.
- Email change (PR 4): another person could later sign up with the old address.
- Account deletion (PR 4): the address can be signed up again by someone else.

Since PR 3 the cookie holds the account's id and a fingerprint of its current password hash, not its email, and the browser that signs in gets a fresh one. Any new password, reset or changed, gives a new hash, so every older cookie stops matching; a reset doesn't sign the person in, and their next sign-in marks that browser again. "Sign out other devices" goes through the framework's `update_password`, which writes a new hash even for the same password, so it ends them too. After a deletion, an account later made with the old address has another id, so no cookie matches it; SQLite's `AUTOINCREMENT` never reuses an id. Tests cover a new password set directly (`tests/security.rs`) and a real reset through the emailed link (`tests/password_reset.rs`); PR 4 adds one for "sign out other devices".

An email change keeps the id and the password hash, so that binding alone would leave every older cookie working for the account under its new address. Since PR 4 the fingerprint takes in the email as well: a change ends every older cookie, and the browser that made it gets a fresh one (`a_new_address_ends_the_other_known_devices` in `tests/account.rs`, which fails without the email in the fingerprint).

Limits count in the cache store. Behind Nginx the address is the guest's own, because the app trusts the proxy on 127.0.0.1 only.

### Account settings and deletion (P2-3)

`/account` on the platform's host, behind `Authenticate` (not `RequireVerifiedEmail`, so an unverified customer can fix a mistyped address):

- **Name**: `PATCH /account/profile`.
- **Email**: `PATCH /account/email`, asks for the current password, clears `email_verified_at` in the same update and sends a link to the new address. Links sent to the old address stop working.
- **Password**: `PATCH /account/password`, asks for the current password; signs out every other session and "remember me" cookie (the framework's `update_password`).
- **Other devices**: `DELETE /account/sessions`, asks for the current password, signs out everywhere else.
- **Delete the account**: `DELETE /account`, asks for the current password and for the customer to type their email.

Deleting an account deletes everything it owns, because guests' messages and attachments are personal data that belong to the couple's invitation (NFR-7):

1. In one transaction: the account's wishes, its invitations and the account itself (wishes before invitations, invitations before the user, which the foreign keys require), and its rows in `sessions`.
2. After the transaction commits: each invitation's attachment and share card folders, through the same `delete_unused` path as Phase 1, so a failure leaves unused files, logged, never a row that points at a missing file.
3. Sign out and go to the home page.

`invitations.user_id` keeps `ON DELETE RESTRICT`: an account can only go through this path, never by a stray `DELETE FROM users`. An administrator account can't be deleted from `/account` (it has no invitations, and removing the platform's last administrator is a console job).

There is no grace period or undo. If the review wants one, it fits as a `deleted_at` column and a scheduled purge, at the cost of a queue worker in production; see the decisions below.

### The forced sign-out (P2-8)

**What happens.** Found in the Phase 1 review: a form on any other site that posts to the platform signs a signed-in user out. Chromium leaves the `SameSite=Lax` session cookie off a cross-site `POST`. The app sees a request with no session, so `StartSession` starts a new one; `PreventRequestForgery` refuses it with 419; and the 419 response carries a `Set-Cookie` for the new, empty session, which the browser stores over the user's real one. Nothing is read or changed, but anyone can sign any user out, repeatedly. It is the same on `main` and is not specific to invitation subdomains: on a real domain a subdomain's post is same-site, so the browser should send the cookie and the request get 419 without losing the session (`*.localhost` behaves as separate sites, so this needs a check on real domains before launch).

**Fix.** A global middleware, `RejectCrossSiteWrites` in `src/http/middleware/`, runs before the `web` group starts the session. It refuses a request with a method other than `GET`, `HEAD` or `OPTIONS` whose `Sec-Fetch-Site` header is `cross-site`, with a plain 403 and no cookies. Browsers that don't send the header still send `Origin` on a form post, so when `Sec-Fetch-Site` is missing the guard compares `Origin` instead: an origin of another site gets the same 403. The origin is parsed as a URL and counts as the same site only with the request's own scheme (`http://` and `https://` are different sites, as browsers count them since schemeful same-site) and a host on the request's site: the platform with its invitation subdomains is one site, and each domain of an invitation's own is its own. `Origin: null` and anything that doesn't parse are another site. A write with neither header, which a browser never sends, goes on to the framework's token check as today, so the framework's CSRF protection is unchanged behind the guard.

Supported browsers: `Sec-Fetch-Site` is sent over HTTPS by Chrome and Edge since 2019 (76/79), Firefox since 90 (2021) and Safari since 16.4 (2023); `Origin` on cross-origin form posts by all of them for years before that. The exposure left is a browser that sends neither, which in practice means none in support, and plain HTTP without `Origin`, which production doesn't serve. Same-site and same-origin requests are unaffected, so guests' wish forms on invitation hosts and the couple's own dashboard keep working. A future payment webhook arrives without `Sec-Fetch-Site` at all, so it isn't affected either; Phase 6 will still list its paths as exceptions explicitly.

Raising this with the framework is worth doing too: not issuing a new session cookie on a 419 would fix it for every app. The middleware stays until it does.

### CSRF and cookies across hosts

- `PreventRequestForgery` stays as the framework sets it. In particular, `allow_same_site` stays off: invitation subdomains are tenants' pages and must never post to the platform without a token.
- Session cookies stay host-only (`SESSION_DOMAIN` unset), so the platform's sign-in cookie is never sent to an invitation host, and one invitation's guest cookie never to another. The production example sets `SESSION_SECURE_COOKIE=true` and `SESSION_SAME_SITE=lax` explicitly, so a change of `APP_URL` can't weaken them silently. `Strict` was considered and rejected: it would drop the cookie when a customer opens the verification link from their mail app, signing them out of the flow that needs them signed in.
- `SESSION_LIFETIME` stays 90 days for guests, who need to edit their wish until the wedding. A signed-in customer's session follows the same lifetime; changing the password or "sign out other devices" ends the others, and the account page lists that option. Separate lifetimes for the platform and invitation hosts would need two session configurations, which the framework doesn't offer. Separate session policies for administrators and customers (a much shorter administrator session, re-confirming the password before privileged actions) are mandatory before commercial launch, recorded as P11-10; nothing privileged exists until Phase 10.

### Compatibility with Phase 1

- The couple's account stays a customer, verified, owning `owies-israa`; their sign-in, dashboard and the live domain's `/admin` bookmarks keep working.
- Every new route is on the platform's host only, and invitation hosts still answer only their guest routes; a test checks that `/register`, `/forgot-password` and `/account` are 404 on an invitation host.
- `InvitationPolicy`, `CurrentInvitation` and the isolation tests are untouched; the new tests extend them to the new routes.

### Mail in production

The production example uses the `log` mailer, which delivers nothing. Verification and reset need a real one. The framework supports Resend and Amazon SES (and failover between them). Until the platform launches nothing needs to send, so this is a decision, not a blocker; development and tests use `log` and `mail::fake`. `QUEUE_CONNECTION=sync` sends mail during the request. With the `log` mailer that costs little, but a real mailer makes the forgot-password answer slower for addresses that have an account, which tells them apart. Before a real mailer is configured, mail must go through a queue worker (`QUEUE_CONNECTION=database` and `queue:work`), so the request only stores the encrypted email (P11-5). Delivery failures are then retried by the worker and never reach the response; until then they are logged and the answer stays the same. Sign-up itself says when an address is taken, so the platform doesn't hide who has an account; the reset form just shouldn't add a second way to find out.

## Database changes

One migration, `add_role_to_users_table`:

- `users.role`: string, not null, default `customer`, indexed, with a check constraint (`users_role_check`) that allows only `customer` and `admin`.
- Dated `2026_12_10`, before Phase 1's invitations migration. When that migration stops because there are wishes but no account, the documented fix is `account:create`, which writes a role; running in this order, the column is there by then. Neither migration has run in production, so the order is free to choose.
- `UPDATE users SET email_verified_at = COALESCE(email_verified_at, created_at, CURRENT_TIMESTAMP)` for accounts that exist before this phase, all made by the server's operator.

No new tables: sessions, reset tokens and rate limits already have their storage. Nothing changes in `invitations` or `wishes`.

## Affected files

| File | Change |
| --- | --- |
| `database/migrations/…_add_role_to_users_table.rs` | New |
| `src/models/user.rs` | `role`, `Role`, `is_admin`, `MustVerifyEmail`, mail address; factory `admin()` state; `AdminPolicy` |
| `src/http/middleware/reject_cross_site_writes.rs` | New |
| `src/app.rs` | The middleware, Inertia history encryption |
| `src/config/services.rs` | `REGISTRATION_OPEN` |
| `src/routes/web.rs` | New platform routes and their throttles; `/admin` |
| `src/http/handlers/registration.rs`, `verification.rs`, `passwords.rs`, `account/` (`profile.rs`, `email.rs`, `password.rs`, `sessions.rs`, `mod.rs` for deletion), `admin.rs` | New |
| `src/http/handlers/sessions.rs` | Throttle, history clearing |
| `src/console/create_admin.rs`, `create_account.rs` | Administrators; customers |
| `resources/js/pages/Register.vue`, `VerifyEmail.vue`, `ForgotPassword.vue`, `ResetPassword.vue`, `ResetLinkExpired.vue`, `Account.vue`, `Admin/Home.vue` | New |
| `resources/js/pages/Login.vue`, `Home.vue`, `Dashboard/Invitations.vue`, `layouts/AdminLayout.vue` | Links to sign-up, forgot password and account; empty dashboard |
| `resources/views/vendor/laravel/auth/verify-email.html`, `reset-password.html` | Bilingual emails |
| `deploy/production.env.example`, `.env.example` | `REGISTRATION_OPEN`, `SESSION_SECURE_COOKIE`, `SESSION_SAME_SITE`, mailer settings |
| `tests/registration.rs`, `verification.rs`, `passwords.rs`, `account.rs`, `roles.rs`, `security.rs` | New |
| README, `AGENTS.md`, backlog, this plan | Updated |

## Acceptance criteria

- With sign-up open, a person registers, gets a verification email, opens the link and reaches an empty dashboard, without anyone's help. With it closed, `/register` is 404.
- An unverified customer reaches only the notice, account settings and sign-out; every `/dashboard` route redirects to the notice.
- A forgotten password can be reset from the emailed link; the response to "forgot password" is the same for known and unknown addresses; a used or expired link can't be used again; a reset signs out every other session.
- Changing the email requires the current password, un-verifies the account and invalidates links sent to the old address. Changing the password signs out every other session.
- Deleting an account removes its invitations, wishes, attachment files and share cards, and its sessions, and leaves every other account's data untouched.
- A customer gets 403 at `/admin`; an administrator gets 403 on a customer's invitation; no form can set `role`.
- Every form in the rate limit table is limited as listed.
- A cross-site `POST` to the platform gets 403 and no `Set-Cookie`, and the signed-in user stays signed in (checked in a browser too).
- A form on an invitation subdomain posting to the platform without a token gets 419, and none of the new routes exist on invitation hosts.
- The couple's existing account signs in, is verified, and still owns and manages `owies-israa`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check` and `npm run build` pass.

## Test scenarios

Feature tests, with `mail::fake` for every email:

- **Sign-up**: success logs in and sends one verification mail to the new address; duplicate email (any letter case) refused; weak or unconfirmed password refused; closed sign-up is 404; signed-in users are sent away from `/register`; `role=admin` in the form is ignored.
- **Verification**: the emailed link verifies; a link for another account, an old address, a changed or expired signature goes back to the notice unverified; resend does nothing for a verified account; `/dashboard` redirects unverified accounts to the notice; `/account` and sign-out stay reachable.
- **Password reset**: known and unknown addresses get the same response, and only the known one gets mail; the link resets once; reuse and expiry fail; other sessions are signed out (a second session's next request is a guest's); the user is not signed in by the reset.
- **Account**: name change; email change requires the password, clears verification and mails the new address, and the old link fails; password change requires the current one and signs out other sessions; "other devices" does the same without a new password; deletion requires the password and the typed email, removes the account's invitations, wishes and stored files (checked on the fake disk) and its sessions, and leaves a second account's invitation, wishes and files untouched.
- **Roles**: customer 403 on `/admin`; administrator 403 on a customer's dashboard routes and 200 on `/admin`; `admin:create` makes a verified administrator; the migration keeps existing accounts as verified customers who still own their invitations (in `tests/legacy_migration.rs`, which already runs migrations on an old schema).
- **Rate limits**: each form refuses the attempt after its limit, and a successful sign-in clears its failures.
- **Security** (`tests/security.rs`): a `POST`, `PATCH` and `DELETE` with `Sec-Fetch-Site: cross-site` and no cookies get 403 with no `Set-Cookie`, before any session exists; the same with `same-origin` reaches the route; without the header the token check still applies (419); a subdomain's form to the platform without a token is 419; the new routes are 404 on invitation hosts and on an own domain; reset and verification links in the faked mails point at the platform's host.

A browser check, as in the Phase 1 review, repeats the forced sign-out scenario and confirms the user stays signed in, and confirms cookie attributes on the new pages.

## Pull requests

All target `saas`, in this order, each passing the full checks on its own:

1. **Roles and the cross-site guard** (P2-6, P2-8, part of P2-7). Migration, `Role`, `AdminPolicy`, `/admin` placeholder, `admin:create` and `account:create`, `RejectCrossSiteWrites`, the sign-in throttle, history encryption, `tests/roles.rs`, `tests/security.rs`.
2. **Sign-up and email verification** (P2-1, half of P2-2). `REGISTRATION_OPEN`, registration, verification routes and pages, `RequireVerifiedEmail` on the dashboard, bilingual verification email, their throttles and tests.
3. **Password reset** (half of P2-2). Routes, pages, bilingual email, throttles, tests.
4. **Account settings and deletion** (P2-3). `/account` and its tests.
5. **Dashboard for new customers, and docs** (P2-4, P2-5). The empty dashboard that says invitations come next, links between the pages, README, `AGENTS.md`, backlog.

## Review of #13

An independent review of #13 at `094378b` raised seven findings.

| ID | Finding | Verdict | Resolution |
| --- | --- | --- | --- |
| F01 | Writes without `Sec-Fetch-Site` still reach the session and CSRF middleware | Partially confirmed: the exposure was real for browsers without Fetch Metadata, but they send `Origin`, and the tests didn't use the real sign-out route (`DELETE /session`) | The guard falls back to `Origin` and refuses foreign origins and `Origin: null`. Tests now cover `DELETE /session`, `POST` with `_method=DELETE`, requests without `Sec-Fetch-Site`, same-site posts from an invitation subdomain (419, session kept) and that the session cookie still signs the user in afterwards. Checked in Chromium: a form on another site gets 403 with no cookie and the user stays signed in, with and without the `Sec-Fetch-*` headers. |
| F02 | No limit on guesses for one account across many addresses | Confirmed | 20 failures an hour per account, a token bucket; browsers that signed in to the account before skip it, so it can't lock the owner out. |
| F03 | `invitation:create` gives an invitation to an administrator | Confirmed | Refused, with a test. |
| F04 | The Phase 1 migration's fix (`account:create`) needs `users.role`, which a later migration adds | Confirmed: the command failed on the pre-Phase-1 schema | The role migration now runs first. A test runs the whole recovery on the pre-Phase-1 schema: the migration stops, `account:create` succeeds, the migration then succeeds, and wishes and attachment files are unchanged. It fails with the old order. |
| F05 | Nothing in the database limits `users.role` | Confirmed | A check constraint, through the schema builder's `table.check`, with a test. |
| F06 | One 90-day session lifetime for every account | Confirmed, deferred as agreed | Separate administrator and customer session policies are mandatory before commercial launch (P11-10). |
| F07 | Administrators land on the customers' dashboard | Confirmed | `/dashboard`, the sign-in's default destination, sends administrators to `/admin`, which now has a sign-out button. |

### Final review of #13

The final review of #13 at `0350380` asked for four more checks before merging.

| Check | Result |
| --- | --- |
| The `known_device` cookie is encrypted, signed, `HttpOnly`, `Secure` in production and host-only; a test with a raw, altered cookie; a bounded lifetime | Confirmed by a test of the raw `Set-Cookie` header (no email in it, `HttpOnly`, `Secure` with `SESSION_SECURE_COOKIE`, `SameSite=Lax`, no `Domain`) and a test that sends raw cookies, bypassing the test client's encryption: the plain email and an altered sealed value are ignored, the sealed value works. The lifetime is now 90 days, renewed at each sign-in, instead of the browser maximum. |
| Schemeful same-site for the `Origin` fallback, with URL parsing | `Origin` is parsed with the `url` crate and must have the request's scheme; the platform's own hosts over the other scheme are refused, with tests. The framework's token check still follows. |
| The legacy migration can't make an administrator the owner | It considered every account. It now looks only at customers: with only an administrator it stops for want of a customer, and `LEGACY_INVITATION_OWNER` naming an administrator stops it too. Both tested on the pre-Phase-1 schema; both tests fail without the change. |
| Known-device invalidation for the coming flows | Recorded above under [Rate limits](#rate-limits-p2-7), as a requirement of PRs 3 and 4 with a test each. |

## Review of #15

An independent review of #15 at `8966f9f` raised five points.

| Point | Verdict | Resolution |
| --- | --- | --- |
| Reset tokens consumed atomically, with a concurrent test | Confirmed sound; no concurrent test | `Passwords::reset` goes on only if its own delete of the token removed it, a single conditional `DELETE` in the `database` cache store. A test sending two resets at once passed, but it broke the framework's per-test database: later tests then failed to boot with "database is locked" in 2 of 4 local runs, against 0 of 6 without it (and on `saas`). The test harness gives each test one connection, so it can't run requests in parallel safely; the guarantee is the framework's, and the sequential test (`the_emailed_link_sets_a_new_password_once`) shows a used link fails. Recorded under TD-3. |
| `Referrer-Policy` and `Cache-Control` on the reset pages; tokens in logs | Confirmed: neither header was set, and the token is in logged paths | Both pages send `no-store` and `no-referrer`, with a test. The logs are recorded under [Password reset](#password-reset-p2-2), with the rule for logs shipped elsewhere in P11-4. |
| The known-device documentation claimed an email change was covered | Confirmed | Corrected under [Rate limits](#rate-limits-p2-7); PR 4 ends the cookies on an email change, with a test. |
| Timing and mail failures with `QUEUE_CONNECTION=sync` | Confirmed | A failed send is logged and answered like a success, with a test using a mailer that refuses. A queue worker before any real mailer is a production requirement (P11-5), recorded under [Mail in production](#mail-in-production). |
| An end-to-end test that a real reset ends known-device exemptions | Added | `a_reset_ends_every_known_device` signs in, resets through the emailed link and shows the old cookie no longer exempts. |

## Decisions to confirm

| Decision | Proposed |
| --- | --- |
| Mail provider for production | Resend or Amazon SES, chosen before launch; `log` until then. Needed before sign-up opens, not for this phase's code. |
| Sign-up in production | Closed (`REGISTRATION_OPEN` unset) until launch. |
| Verification gate | Required before the dashboard, not only before publishing. |
| Account deletion | Immediate, with password and typed email; no grace period. |
| Session lifetime | Keep 90 days for everyone; separate lifetimes recorded for Phase 11. |
| Onboarding (P2-5) | In this phase only as the empty dashboard's welcome; the step-by-step first invitation comes with the builder in Phase 3. |
| `/admin` on the platform | Becomes the administrators' area; the live domain's `/admin` keeps redirecting to the dashboard. |

## Risks

- Mail that never arrives locks customers out of the dashboard. The notice page always offers a resend, the account page lets them fix the address, and sign-up stays closed until a real mailer is configured and tested.
- The cross-site guard refuses a legitimate cross-site `POST` if one is ever added (a payment provider's redirect that posts back, for example). Phase 6 must list such routes explicitly; the guard's test documents the rule.
- Account deletion is irreversible and removes guests' messages. It asks twice, and the README says backups keep deleted data for their retention period, which Phase 11 states as a privacy rule.
- The role migration runs on the live database at the next deploy. It only adds a column and fills `email_verified_at`, in one transaction, after the required backup.

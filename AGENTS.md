# Laravel for Rust Application

This is a Laravel for Rust application: Owies & Israa's wedding invitation, a guest wishes wall stored in SQLite, and an admin panel at `/admin` for moderating wishes. Pages are Inertia v3 + Vue 3 + TypeScript components styled with Tailwind CSS v4 and built by Vite.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware.
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `src/support/wedding.rs` — The wedding details: the couple edit them at `/admin/theme` with a live preview, they are validated as one input, stored as JSON in `settings`, and passed to every theme as typed props.
- `src/support/share_card.rs` — Draws the link preview picture from the active theme's `og.svg` and the saved details with the fonts in `resources/fonts/`; redrawn whenever the theme or details change.
- `resources/js/components/` — Components every theme shares (`WishForm.vue`, `ApprovedWishes.vue`, `WishMedia.vue`, `WishMediaPicker.vue`), coloured by the theme's tokens.
- `resources/js/themes/` — The theme library: one folder per theme (`Theme.vue`, `theme.json`, optional `theme.css`), discovered automatically. Read its `README.md` before adding or changing a theme, and never hard-code a couple's details in one.
- `resources/js/invitation/useInvitation.ts` — What every theme shares: language, dates, countdown, links and music.
- `resources/js/pages/` — Inertia Vue page components (`Invitation.vue`, `Admin/`, `Error.vue`); shared types in `resources/js/types.ts`.
- `resources/css/app.css` — Tailwind entry point and the default tokens that themes override.
- `resources/views/app.html` — The Inertia root view.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Roadmap

The app is becoming a multi-tenant invitation platform. `docs/roadmap.md` holds the phases and how each is run, `docs/prd.md` the product requirements, and `docs/backlog.md` the work items and their status. Platform pull requests target the `saas` branch, not `main`. Work only on the current phase, and update the backlog in the same pull request that changes an item's status.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Build frontend assets: `npm run build`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Never add Claude or AI attribution to commits: no `Co-Authored-By` trailers, session links, or generated-with lines.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

![Laravel Rust CCPA Minors](banners/laravel-rust-ccpa-minors.png)

# Laravel Rust CCPA Minors

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-ccpa-minors?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ccpa-minors/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-ccpa-minors/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ccpa-minors/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-ccpa-minors?style=flat-square)](LICENSE.md)

CCPA/CPRA minors (Cal. Civ. Code §1798.120(c)) for [Laravel for Rust](https://laravel.com/rust): keep the age from age checks that expire (never the document, selfie or birth date), never sell or share the personal information of a consumer under 16 without an opt-in (from the consumer at 13 to 15, from a verified parent or guardian under 13), optionally treat users with no age result as under 13, and guard routes with the `EnsureVerifiedAdult` middleware.

Rust port of [jeffersongoncalves/laravel-ccpa-minors](https://github.com/jeffersongoncalves/laravel-ccpa-minors).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own.

## Installation

```toml
[dependencies]
laravel-rust-privacy = { git = "https://github.com/jeffersongoncalves/laravel-rust-privacy" }
laravel-rust-ccpa-minors = { git = "https://github.com/jeffersongoncalves/laravel-rust-ccpa-minors" }
```

```rust
providers.add(laravel_rust_ccpa_minors::CcpaMinorsServiceProvider); // migrations + ccpa:minors
```

| Env | Default | |
|---|---|---|
| `CCPA_MINORS_TREAT_UNKNOWN_AS_MINOR` | `false` | The law applies on actual knowledge of the age (willful disregard counts). Turn it on to treat users with no age result as under 13, e.g. for a service directed to children |
| `CCPA_MINORS_VERIFY_URL` | | Where `EnsureVerifiedAdult` sends users without a reliable adult result; unset = 403 |

The ages (16 and 13), the reliable methods and how long each result stays valid live in `MinorsConfig` (`config.section_mut::<MinorsConfig>()`). Self-declaration is never reliable; OS and store signals last 30 days, the rest a year.

## Usage

```rust
use laravel_rust_ccpa_minors::{self as minors, AssuranceMethod};
use laravel_rust_privacy::Subject;

let ana = Subject::new("User", 1);
let bob = Subject::new("User", 2);

minors::assure(&ana, 12, AssuranceMethod::Document, Some("idnow")).await?; // the age only
minors::age(Some(&ana)).await?;                     // Some(12): reliable results win, youngest counts
minors::needs_parent(Some(&ana)).await?;            // true: under 13
minors::allows_sale_or_sharing(Some(&ana)).await?;  // false until someone opts in

let dad = minors::link(&ana, &bob, Some("father"), true).await?; // verified link
minors::opt_in(&ana, Some(&dad)).await?;            // a parent's opt-in under 13
minors::allows_sale_or_sharing(Some(&ana)).await?;  // true
minors::revoke_opt_in(&ana).await?;

minors::opt_in(&teen, None).await?;                 // 13 to 15: the consumer opts in
minors::without_opt_in().await?;                    // known under 16 without an opt-in
minors::is_verified_adult(Some(&bob)).await?;
```

A consumer's own opt-in stops counting once they turn out to be under 13. Combine `allows_sale_or_sharing` with [laravel-rust-ccpa-opt-out](https://github.com/jeffersongoncalves/laravel-rust-ccpa-opt-out).

```rust
route.get("/adults", handler).middleware(EnsureVerifiedAdult::<User>::new());
```

```bash
your-app ccpa:minors          # users under 16 without an opt-in, and who must give it
your-app ccpa:minors --json
```

## Errors

Every async function returns `laravel::Result`: an age above 130 and an opt-in under 13 without an active guardian link of that minor are errors. Differences from the PHP package: subjects are `Subject { kind, id }` instead of Eloquent models.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).

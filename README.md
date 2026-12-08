# Laravel Cache Control

Choose explicit Cache-Control directives in Laravel Rust handlers. The default policy is `no-store`. The package also offers private revalidation, private freshness and explicitly opt-in public freshness.

## Install

```sh
cargo add laravel-cache-control --git https://github.com/byteminus/laravel-cache-control --tag v1.0.0
```

## Laravel Rust handler

Send `no-store` for a private report view through Laravel's [response header API](https://laravel.com/rust/docs/responses#status-codes-and-headers):

```rust
use laravel::prelude::*;
use laravel::view::View;
use laravel_cache_control::CachePolicy;

pub async fn show_report() -> View {
    view("reports.show", data! {})
        .with_header("cache-control", CachePolicy::NoStore.to_string())
}
```

## Apply to a final HTTP response

Use `CachePolicy::apply` with an `http::Response` to replace all existing Cache-Control values and then prevent storage for anything other than 200 OK or for an HTTP response with Set-Cookie. Run it after other response mutators to make the check effective.

```rust
use std::num::NonZeroU32;
use laravel_cache_control::CachePolicy;

let mut catalog = http::Response::new("Unpersonalized public product catalog");
let ttl = NonZeroU32::new(300).unwrap();
CachePolicy::PublicFor(ttl).apply(&mut catalog);
assert_eq!(catalog.headers()["cache-control"], "public, max-age=300, must-revalidate");
```

The manual Laravel header example uses direct formatting. The response guards run when calling `apply`. Choose public freshness only for genuinely public, unpersonalized responses. Conditional requests, ETags and Vary handling belong to your application.

Run `cargo test --all-targets` to validate the rendered directives and tested response behavior.

MIT licensed. An independent Byteminus package.


See the package documentation for Laravel Rust integration. This release documents compatibility with the Laravel Rust 0.2 API.

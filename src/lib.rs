//! Typed response Cache-Control policies with conservative defaults.

#![forbid(unsafe_code)]

use http::header::{CACHE_CONTROL, SET_COOKIE};
use http::{HeaderValue, Response, StatusCode};
use std::fmt;
use std::num::NonZeroU32;

/// A Cache-Control policy chosen by the response's owner.
///
/// Only choose a shared policy for a response whose contents are publicly
/// cacheable and independent of identity, credentials and cookies.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CachePolicy {
    /// Forbid storage by private and shared caches.
    #[default]
    NoStore,
    /// Allow private storage but require validation before each reuse.
    RevalidatePrivate,
    /// Allow a browser's private cache to reuse a fresh response.
    PrivateFor(NonZeroU32),
    /// Explicitly allow shared caches to reuse a fresh public response.
    PublicFor(NonZeroU32),
}

impl CachePolicy {
    /// Replace Cache-Control on the final HTTP response.
    ///
    /// Any response other than 200 OK, or any response carrying Set-Cookie,
    /// receives `no-store` regardless of the requested policy.
    pub fn apply<B>(self, response: &mut Response<B>) {
        let effective =
            if response.status() != StatusCode::OK || response.headers().contains_key(SET_COOKIE) {
                Self::NoStore
            } else {
                self
            };
        let value = HeaderValue::from_str(&effective.to_string())
            .expect("cache directives contain only fixed ASCII strings and integers");
        response.headers_mut().insert(CACHE_CONTROL, value);
    }
}

impl fmt::Display for CachePolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStore => f.write_str("no-store"),
            Self::RevalidatePrivate => f.write_str("private, no-cache"),
            Self::PrivateFor(seconds) => write!(f, "private, max-age={seconds}, must-revalidate"),
            Self::PublicFor(seconds) => write!(f, "public, max-age={seconds}, must-revalidate"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ttl(seconds: u32) -> NonZeroU32 {
        NonZeroU32::new(seconds).unwrap()
    }

    #[test]
    fn renders_exact_directives_and_all_supported_age_values() {
        assert_eq!(CachePolicy::default().to_string(), "no-store");
        assert_eq!(
            CachePolicy::RevalidatePrivate.to_string(),
            "private, no-cache"
        );
        assert_eq!(
            CachePolicy::PrivateFor(ttl(1)).to_string(),
            "private, max-age=1, must-revalidate",
        );
        assert_eq!(
            CachePolicy::PublicFor(ttl(u32::MAX)).to_string(),
            "public, max-age=4294967295, must-revalidate",
        );
    }

    #[test]
    fn replaces_all_existing_values_and_preserves_other_headers() {
        let mut response = Response::builder()
            .header(CACHE_CONTROL, "no-cache")
            .header(CACHE_CONTROL, "no-store")
            .header("vary", "accept-language")
            .body("public catalog")
            .unwrap();

        CachePolicy::PublicFor(ttl(300)).apply(&mut response);

        assert_eq!(
            response.headers()[CACHE_CONTROL],
            "public, max-age=300, must-revalidate",
        );
        assert_eq!(response.headers().get_all(CACHE_CONTROL).iter().count(), 1);
        assert_eq!(response.headers()["vary"], "accept-language");
        assert_eq!(response.body(), &"public catalog");
    }

    #[test]
    fn avoids_storage_for_responses_that_set_cookies() {
        let mut response = Response::builder()
            .header(SET_COOKIE, "session=demo; HttpOnly")
            .body(())
            .unwrap();
        CachePolicy::PublicFor(ttl(300)).apply(&mut response);
        assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
        assert_eq!(response.headers()[SET_COOKIE], "session=demo; HttpOnly");
    }

    #[test]
    fn avoids_storage_for_non_ok_statuses() {
        for status in [
            StatusCode::NO_CONTENT,
            StatusCode::PARTIAL_CONTENT,
            StatusCode::MOVED_PERMANENTLY,
            StatusCode::NOT_FOUND,
            StatusCode::INTERNAL_SERVER_ERROR,
        ] {
            let mut response = Response::builder().status(status).body(()).unwrap();
            CachePolicy::PrivateFor(ttl(300)).apply(&mut response);
            assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
            assert_eq!(response.status(), status);
        }
    }
}

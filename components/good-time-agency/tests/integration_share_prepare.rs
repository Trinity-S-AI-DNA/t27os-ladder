//! `POST /api/share/prepare` is authenticated on strict HMAC validation, and
//! this file guards that gate.
//!
//! **The history matters, because this file used to assert the opposite.** The
//! live server logged `kind=signed-but-invalid` for every request: the HMAC
//! failed for every real client. Read as a property of Telegram, that forced a
//! choice — refuse everyone, or accept unverified initData. The API chose the
//! second, and twenty-one endpoints ran on `check_owner_lenient`, which is to
//! say on no authentication at all: the fallback read `user.id` out of the
//! *unsigned* payload, so sending `user={"id":<victim>}` was enough to act as
//! any customer.
//!
//! The premise was wrong. The HMAC secret is derived from the bot token, and
//! the token in Railway was stale — production logged `Api(InvalidToken)` in a
//! loop. Telegram signed initData with the real token; the server checked it
//! against a different one. No real client *could* validate. The symptom was a
//! token mismatch wearing the costume of a Telegram quirk, and the cost of the
//! workaround was an auth bypass across roughly thirty endpoints.
//!
//! With the token corrected, signature validation is the only path
//! (`603402b`), and `ALLOW_LENIENT_OWNER_AUTH=1` restores the old behaviour as
//! an emergency lever, off by default. The tests below now assert what that
//! change means: invalid HMAC is refused, valid HMAC is served.
//!
//! The lesson worth keeping: "it fails for every user" is evidence of a
//! misconfiguration far more often than evidence that the check is wrong.
//! Widening an auth gate to make a symptom go away hides the cause and pays
//! for it in blast radius.
//!
//! Run with:
//! ```sh
//! DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/woody_test \
//!   cargo test --features backend --test integration_share_prepare -- --ignored --test-threads=1
//! ```

#![cfg(feature = "backend")]

mod common;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::{make_app_with_db, make_init_data};
use tower::ServiceExt;

const OWNER: i64 = 8420420131;

/// initData shaped like Telegram's but with a hash that cannot validate. This
/// is the production condition: a real payload whose HMAC fails.
fn signed_but_invalid(user_id: i64) -> String {
    let real = make_init_data(user_id, "dummy_test_token");
    // Keep every field and every ordering; corrupt only the digest. Replacing
    // the whole string with junk would test a different thing — a malformed
    // request rather than a real one that fails the check.
    match real.rfind("hash=") {
        Some(at) => format!("{}hash={}", &real[..at], "0".repeat(64)),
        None => real,
    }
}

async fn prepare(app: &axum::Router, init_data: &str, body: &str) -> (StatusCode, String) {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/share/prepare")
        .header("X-Telegram-Init-Data", init_data)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let resp = app.clone().oneshot(req).await.expect("response");
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .expect("body");
    (status, String::from_utf8_lossy(&bytes).to_string())
}

/// initData that is present, well-formed and fails its HMAC must be refused.
///
/// This is the assertion that carries the security fix. The payload here is
/// the attack: every field is attacker-supplied, including the `user.id` the
/// lenient path used to trust. If this test ever goes green on 404, the bypass
/// is back and any customer can be impersonated.
#[tokio::test]
#[ignore]
async fn initdata_whose_hmac_fails_is_refused() {
    let Some((app, _db)) = make_app_with_db().await else {
        eprintln!("DATABASE_URL unset — skipping");
        return;
    };

    let body = format!(r#"{{"kind":"set","id":"no-such-set","telegram_id":{OWNER}}}"#);
    let (status, text) = prepare(&app, &signed_but_invalid(OWNER), &body).await;

    // 401, not 404: the gate must fire *before* the lookup. A 404 would mean
    // the request reached the set lookup, i.e. it was treated as authenticated.
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "unverified initData reached past the gate — the auth bypass of 603402b \
         is back: {text}"
    );
}

/// The gate still exists. Without this, the test above passes just as well
/// against an endpoint with no authentication at all.
#[tokio::test]
#[ignore]
async fn a_request_with_no_credentials_at_all_is_still_refused() {
    let Some((app, _db)) = make_app_with_db().await else {
        eprintln!("DATABASE_URL unset — skipping");
        return;
    };

    let body = format!(r#"{{"kind":"set","id":"no-such-set","telegram_id":{OWNER}}}"#);
    let (status, _) = prepare(&app, "", &body).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// A well-formed request from a correctly-signed client reaches the lookup too,
/// so the change did not trade one cohort for another.
#[tokio::test]
#[ignore]
async fn a_correctly_signed_client_still_reaches_the_lookup() {
    let Some((app, _db)) = make_app_with_db().await else {
        eprintln!("DATABASE_URL unset — skipping");
        return;
    };

    let body = format!(r#"{{"kind":"set","id":"no-such-set","telegram_id":{OWNER}}}"#);
    let (status, text) = prepare(&app, &make_init_data(OWNER, "dummy_test_token"), &body).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
}

/// An unparseable `kind` is refused before any Telegram call is attempted.
///
/// Signed correctly on purpose: authentication now runs ahead of input
/// validation, so an invalid signature here would answer 401 and this test
/// would be asserting the gate a second time instead of the `kind` check.
#[tokio::test]
#[ignore]
async fn an_unknown_kind_is_refused_without_calling_telegram() {
    let Some((app, _db)) = make_app_with_db().await else {
        eprintln!("DATABASE_URL unset — skipping");
        return;
    };

    let body = format!(r#"{{"kind":"spaceship","id":"x","telegram_id":{OWNER}}}"#);
    let (status, text) = prepare(&app, &make_init_data(OWNER, "dummy_test_token"), &body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{text}");
}

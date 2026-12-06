//! Debug helpers for Telegram WebApp initData validation.
//!
//! These endpoints exist ONLY to diagnose Mini App auth problems in
//! production without exposing secrets. They accept the same
//! `X-Telegram-Init-Data` header the rest of the API uses and return
//! structured validation diagnostics.

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Json,
    routing::get,
    Router,
};
use serde_json::{json, Value};

use crate::api::auth::validate_init_data_debug;
use crate::AppState;

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route("/debug/validate-init-data", get(validate_init_data_handler))
}

/// Return validation info for the `X-Telegram-Init-Data` header the caller sent.
///
/// Deliberately returns only *derived booleans* and a machine-readable reason.
/// Two things it used to return and must never return again:
///
///   - `expected_hash_*` — the HMAC this server computes under the bot token
///     over caller-supplied fields. That is a **signing oracle**: submit
///     `user={"id":<any id>}&auth_date=…`, read back the expected hash, resend
///     it as `hash=` and the real validator accepts it. Any caller could have
///     impersonated the owner. This endpoint is unauthenticated, by design —
///     it has to work for a client whose auth is broken — so nothing else was
///     standing in the way.
///   - `data_check_string_*` — the caller's whole initData, `query_id` and
///     all, which the Mini App then printed into an on-screen error banner and
///     straight into screenshots.
///
/// Whether a given variant matched is all a diagnosis needs; the hashes and the
/// strings behind them are not diagnostics, they are credentials.
async fn validate_init_data_handler(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<Value>, StatusCode> {
    let init_data = headers
        .get("X-Telegram-Init-Data")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let len = init_data.len();
    let has_hash = init_data.contains("hash=");
    let has_user = init_data.contains("user=");
    let has_auth_date = init_data.contains("auth_date=");

    let info = validate_init_data_debug(&init_data, &state.config.bot_token);

    // When validation bails out early the expected hash and the received hash
    // are both empty, and a naive comparison of the two reports a match — so
    // an initData with no hash at all came back `ok_decoded: true`. Report
    // `null` ("not determined") rather than a cheerful lie: these three fields
    // exist to be read during an outage, which is exactly when a false green
    // costs the most.
    let matched = |expected: &str| -> Value {
        if info.hash.is_empty() || expected.is_empty() {
            Value::Null
        } else {
            Value::Bool(constant_time_eq::constant_time_eq(
                expected.as_bytes(),
                info.hash.as_bytes(),
            ))
        }
    };

    Ok(Json(json!({
        "valid": info.ok,
        "init_data_len": len,
        "has_hash": has_hash,
        "has_user": has_user,
        "has_auth_date": has_auth_date,
        "user_id": info.user.as_ref().map(|u| u.id),
        "keys": info.keys,
        "reason": info.error,
        // Which variant of the data-check-string matched, without disclosing
        // either the string or the hash. This is enough to tell "wrong token"
        // from "wrong field set" — the distinction that actually mattered.
        "ok_decoded": matched(&info.expected_hash_decoded),
        "ok_raw": matched(&info.expected_hash_raw),
        "ok_with_signature": matched(&info.expected_hash_with_signature),
    })))
}

#[cfg(test)]
mod tests {
    /// Locks in the removal of the signing oracle.
    ///
    /// This endpoint is unauthenticated on purpose, so anything it returns is
    /// world-readable for caller-chosen input. An `expected_hash_*` field
    /// hands out HMACs under the bot token — a forgery kit for any user id —
    /// and a `data_check_string_*` field hands back the caller's whole
    /// initData for a screenshot to leak. A future debugging session must not
    /// reintroduce either while chasing the next auth puzzle.
    #[test]
    fn the_debug_endpoint_returns_no_hashes_and_no_data_check_strings() {
        let src = include_str!("debug.rs");
        // Look only at the response body, not at this test or the doc comment
        // explaining why the fields are gone.
        let body = src
            .split("Ok(Json(json!({")
            .nth(1)
            .and_then(|s| s.split("})))").next())
            .expect("the handler's response literal");
        // Match JSON *keys* (a leading quote). Reading `info.expected_hash_*`
        // to compare it against the caller's hash is fine — only emitting it is
        // the disclosure.
        for forbidden in ["\"expected_hash", "\"data_check_string", "\"hash\""] {
            assert!(
                !body.contains(forbidden),
                "`{forbidden}` is back in the debug response: it discloses a \
                 bot-token HMAC or the caller's initData"
            );
        }
    }
}

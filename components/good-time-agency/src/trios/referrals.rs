//! Pure referral helpers shared between backend and tests.

/// Deterministically assign a share source from the configured list based on
/// the user's Telegram ID. The same user always gets the same source, making
/// A/B groups stable across sessions and share attempts.
///
/// Returns a clone of the selected source string so callers don't hold a
/// reference into the config vector.
pub fn assign_share_source(telegram_id: i64, sources: &[String]) -> String {
    if sources.is_empty() {
        return "default".to_string();
    }
    // Simple deterministic hash: mix the id, then take a positive remainder.
    let hash = telegram_id.wrapping_mul(31).wrapping_add(17);
    let idx = hash.rem_euclid(sources.len() as i64) as usize;
    sources[idx].clone()
}

/// The full invite deep link a customer shares with a friend.
///
/// The `start` payload is `ref{CODE}` — deliberately **without** an underscore
/// between the marker and the code. An invite travels as ordinary message text
/// (a `t.me/share/url` draft, or a line pasted from the clipboard), and
/// Telegram renders paired underscores in such text as an *italic* entity: in
/// `t.me/Woody_WeedPecker_bot?start=ref_TETZGPFXTAN` the pair
/// `_bot?start=ref_` was swallowed as italics, so the friend received a link
/// to the bare bot plus the code as stray text — `…Woody_WeedPecker
/// bot?start / TETZGPFXTAN` — and the referral was silently lost. Dropping the
/// payload's own underscore removes exactly that pair.
///
/// What this does **not** fix: the bot username itself carries two underscores
/// (`Woody_` `_bot`), which can still pair around `WeedPecker` if the bare
/// link sits in markdown-parsed text. That is why the link must only travel
/// where structure protects it — a prepared-card button URL (the primary
/// share path), a QR value, a clipboard copy — and shared *text* wraps it in a
/// markdown-link label instead of pasting it bare.
pub fn invite_link(bot_username: &str, code: &str) -> String {
    format!("https://t.me/{bot_username}?start=ref{code}")
}

/// Read a `start` payload back into the referral code it carries, if any.
///
/// Accepts both spellings: invites published before the underscore fix carry
/// `ref_{CODE}` and must keep attributing for as long as those delivered
/// messages exist. `ref` alone carries no code and is not a referral.
pub fn parse_invite_payload(payload: &str) -> Option<&str> {
    payload
        .strip_prefix("ref_")
        .or_else(|| payload.strip_prefix("ref"))
        .filter(|code| !code.is_empty())
}

/// The text handed to Telegram's share picker when the prepared card is
/// unavailable: the promo line, then the link wrapped as `[label](url)`.
///
/// The wrapper is the point. A bare link in shared text is what lost
/// referrals before: its two username underscores (`Woody_` `_bot`) pair into
/// an italic entity under markdown rendering and the link arrives eaten. A
/// URL inside a markdown link is not entity-scanned; and if the client sends
/// the draft as plain text instead, the full URL still auto-links inside the
/// brackets. Either way the link survives.
pub fn invite_share_text(link: &str, lang: crate::trios::core::Lang) -> String {
    use crate::trios::i18n::{tf, T_INVITE_LINK_TITLE, T_REFERRAL_SHARE_TEXT};
    format!(
        "{}\n[{}]({})",
        tf(lang, T_REFERRAL_SHARE_TEXT, &[]),
        tf(lang, T_INVITE_LINK_TITLE, &[]),
        link
    )
}

/// Garden invite deep link: `garden__{referrer}[__{source}]`, via the shared
/// `deeplink::payload_for` builder so emit and parse can never disagree.
///
/// Same underscore rules as [`invite_link`]: the payload marker itself is
/// underscores (`garden__…`) on top of the username's own two, so this URL is
/// strictly more pairable than a referral link. It may only travel where
/// structure protects it — a prepared-card button URL (the primary garden
/// share path, server-built in `api::share`), or a markdown-wrapped label
/// (see [`garden_share_text`]). Never a bare `t.me/share/url?url=` draft.
///
/// `source` is an A/B analytics label (e.g. `utm_a`); an untransportable one
/// degrades to a link without it — attribution is nice, a working link is the
/// product.
pub fn garden_invite_link(bot_username: &str, referrer_id: i64, source: Option<&str>) -> String {
    let target = crate::trios::deeplink::Target::Garden {
        referrer: Some(referrer_id),
        source: source.map(|s| s.to_string()),
    };
    let with_source = crate::trios::deeplink::payload_for(&target).filter(|_| source.is_some());
    let payload = with_source.unwrap_or_else(|| {
        // Either no source was asked for, or it failed validation: ship the
        // plain-attribution payload rather than nothing.
        crate::trios::deeplink::payload_for(&crate::trios::deeplink::Target::Garden {
            referrer: Some(referrer_id),
            source: None,
        })
        .unwrap_or_else(|| "garden".to_string())
    });
    format!("https://t.me/{bot_username}?start={payload}")
}

/// Garden fallback share text: the garden invite copy, then the link wrapped
/// as `[label](url)`. Identical contract to [`invite_share_text`] — the
/// wrapper is what keeps `garden__{id}__{source}` alive in a chat draft.
pub fn garden_share_text(link: &str, lang: crate::trios::core::Lang) -> String {
    use crate::trios::i18n::{tf, T_GARDEN_SHARE_TEXT, T_GARDEN_SHARE_TITLE, T_SHARE_OPEN_APP};
    format!(
        "{}\n{}\n[{}]({})",
        tf(lang, T_GARDEN_SHARE_TITLE, &[]),
        tf(lang, T_GARDEN_SHARE_TEXT, &[]),
        tf(lang, T_SHARE_OPEN_APP, &[]),
        link
    )
}

/// Quest invite deep link: `quest_{id}[__{referrer}]`, via the shared
/// `deeplink::payload_for` builder. Same underscore discipline as
/// [`garden_invite_link`]: the payload may only travel where structure
/// protects it — a prepared-card button URL (the primary quest share path,
/// server-built in `api::share`), a QR value, or a markdown-wrapped label.
pub fn quest_invite_link(bot_username: &str, quest_id: i64, referrer_id: Option<i64>) -> String {
    let target = crate::trios::deeplink::Target::Quest {
        id: quest_id,
        referrer: referrer_id,
    };
    let payload =
        crate::trios::deeplink::payload_for(&target).unwrap_or_else(|| format!("quest_{quest_id}"));
    format!("https://t.me/{bot_username}?start={payload}")
}

/// Quest fallback share text: promo copy, then the link wrapped as
/// `[label](url)` — same contract as [`garden_share_text`].
pub fn quest_share_text(link: &str, lang: crate::trios::core::Lang) -> String {
    use crate::trios::i18n::{tf, T_QUEST_SHARE_TEXT, T_QUEST_SHARE_TITLE, T_SHARE_OPEN_APP};
    format!(
        "{}\n{}\n[{}]({})",
        tf(lang, T_QUEST_SHARE_TITLE, &[]),
        tf(lang, T_QUEST_SHARE_TEXT, &[]),
        tf(lang, T_SHARE_OPEN_APP, &[]),
        link
    )
}

/// The admin notice for a referral join: who came in, and via whose link.
///
/// The shop owner asked to see this live — every join attributed to an
/// inviter, in real time. Built pure so the layout is pinnable by a host
/// test; the display strings arrive **already HTML-escaped** (they come from
/// user-authored first names and usernames), and the code is from our own
/// `[A-Z2-9]` alphabet so it needs no escaping.
pub fn admin_join_notice(joiner: &str, referrer: &str, code: &str, source: &str) -> String {
    format!(
        "🤝 <b>Реферал зашёл{}</b>\n━━━━━━━━━━━━━━━━\n👤 {}\n🔗 По ссылке: {}\n🏷 Код: \
         <code>{}</code>\n📍 Источник: {}",
        entry_word(source),
        joiner,
        referrer,
        code,
        source
    )
}

/// Which door the joiner used, as a word for the headline.
fn entry_word(source: &str) -> &'static str {
    match source {
        "telegram_start" => " в бота",
        _ => " в приложение",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assign_share_source_is_deterministic() {
        let sources = vec!["utm_a".to_string(), "utm_b".to_string()];
        let a = assign_share_source(12345, &sources);
        let b = assign_share_source(12345, &sources);
        assert_eq!(a, b);
    }

    #[test]
    fn test_assign_share_source_balances_groups() {
        let sources = vec!["utm_a".to_string(), "utm_b".to_string()];
        let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for tid in 1..=100 {
            *counts
                .entry(assign_share_source(tid, &sources))
                .or_insert(0) += 1;
        }
        // With 100 sequential IDs and 2 sources, expect near-even split.
        assert!(counts["utm_a"] > 30, "utm_a under-assigned: {counts:?}");
        assert!(counts["utm_b"] > 30, "utm_b under-assigned: {counts:?}");
    }

    #[test]
    fn test_assign_share_source_falls_back_for_empty() {
        assert_eq!(assign_share_source(42, &[]), "default");
    }

    #[test]
    fn test_assign_share_source_negative_id() {
        let sources = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let idx: i64 = -7;
        let result = assign_share_source(idx, &sources);
        assert!(sources.contains(&result));
    }

    // ── invite link spelling ─────────────────────────────────────────

    #[test]
    fn invite_payload_adds_no_underscore_of_its_own() {
        let bot = "Woody_WeedPecker_bot";
        let link = invite_link(bot, "TETZGPFXTAN");
        assert_eq!(
            link, "https://t.me/Woody_WeedPecker_bot?start=refTETZGPFXTAN",
            "the payload marker must not be ref_"
        );
        // The reported incident: the underscore pair `_bot?start=ref_` was
        // rendered as italics and the link arrived cut in half. The payload
        // after `start=` must contribute zero underscores of its own.
        let payload = link
            .rsplit_once("start=")
            .expect("invite link has start=")
            .1;
        assert!(
            !payload.contains('_'),
            "payload reintroduced an underscore: {payload}"
        );
        // The two underscores that remain are the username's own — documented,
        // not fixed: renaming the bot is not on the table, so bare-text
        // sharing must wrap the link instead (see the doc comment on
        // `invite_link`). If this count ever changes, a new underscore just
        // became pairable somewhere.
        assert_eq!(
            link.matches('_').count(),
            bot.matches('_').count(),
            "the link must not carry more underscores than the username itself"
        );
    }

    #[test]
    fn invite_payload_round_trips_for_both_spellings() {
        let code = "TETZGPFXTAN";
        let link = invite_link("Woody_WeedPecker_bot", code);
        let payload = link
            .rsplit_once("start=")
            .expect("invite link always carries start=")
            .1;
        assert_eq!(parse_invite_payload(payload), Some(code));
        // Legacy invites already sitting in delivered chats must keep
        // attributing their referrer.
        assert_eq!(parse_invite_payload(&format!("ref_{code}")), Some(code));
    }

    #[test]
    fn a_bare_ref_marker_is_not_a_referral() {
        assert_eq!(parse_invite_payload("ref"), None);
        assert_eq!(parse_invite_payload(""), None);
        // A Mini App payload must never be mistaken for a referral code.
        assert_eq!(parse_invite_payload("p_set_42"), None);
        assert_eq!(parse_invite_payload("garden__7"), None);
    }

    #[test]
    fn admin_join_notice_names_both_sides_and_the_code() {
        let text = admin_join_notice(
            "Аня (@anya) · id 42",
            "Борис (@boris)",
            "TETZGPFXTAN",
            "telegram_start",
        );
        assert!(text.contains("Реферал зашёл в бота"), "{text}");
        assert!(text.contains("Аня (@anya)"), "joiner missing: {text}");
        assert!(text.contains("По ссылке: Борис (@boris)"), "{text}");
        assert!(text.contains("<code>TETZGPFXTAN</code>"), "{text}");
        assert!(text.contains("telegram_start"), "{text}");
    }

    #[test]
    fn admin_join_notice_says_app_for_garden_door() {
        let text = admin_join_notice("#7", "#9", "ABC23456", "garden_utm_a");
        assert!(text.contains("зашёл в приложение"), "{text}");
    }

    // ── share text ───────────────────────────────────────────────────

    #[test]
    fn invite_share_text_never_leaves_the_link_bare() {
        let link = invite_link("Woody_WeedPecker_bot", "TETZGPFXTAN");
        let text = invite_share_text(&link, crate::trios::core::Lang::Russian);
        // The link must ride inside the markdown wrapper — the trailing
        // position of a bare link is exactly where the incident ate it.
        assert!(
            text.contains(&format!("]({link})")),
            "link not wrapped: {text}"
        );
        assert!(!text.ends_with(&link), "bare link as the last line: {text}");
        assert!(
            text.contains("Присоединяйся к Woody Weed"),
            "promo line missing: {text}"
        );
    }

    #[test]
    fn invite_share_text_is_localized() {
        let link = invite_link("Woody_WeedPecker_bot", "TETZGPFXTAN");
        let en = invite_share_text(&link, crate::trios::core::Lang::English);
        assert!(
            en.contains("Join Woody Weed"),
            "english promo line missing: {en}"
        );
        assert!(
            en.contains("Get your Woody Weed bonus"),
            "english label missing: {en}"
        );
    }

    // ── garden invite links ─────────────────────────────────────────

    #[test]
    fn garden_invite_link_round_trips_with_and_without_source() {
        let bot = "Woody_WeedPecker_bot";
        let plain = garden_invite_link(bot, 12345, None);
        assert!(
            plain.ends_with("start=garden__12345"),
            "unexpected plain link: {plain}"
        );
        let with_source = garden_invite_link(bot, 12345, Some("utm_a"));
        assert!(
            with_source.ends_with("start=garden__12345__utm_a"),
            "unexpected sourced link: {with_source}"
        );
        // The parse side is the app's; both payloads must resolve back to the
        // same referrer or the attribution is fiction.
        for link in [&plain, &with_source] {
            let payload = link.rsplit_once("start=").expect("start=").1;
            let parsed = crate::trios::deeplink::parse(payload).expect("garden payload must parse");
            assert_eq!(
                parsed,
                crate::trios::deeplink::Target::Garden {
                    referrer: Some(12345),
                    source: if link.ends_with("utm_a") {
                        Some("utm_a".to_string())
                    } else {
                        None
                    }
                }
            );
        }
    }

    #[test]
    fn garden_invite_link_drops_an_unusable_source_instead_of_the_link() {
        // A source with characters the parser rejects must not take the whole
        // link down — the invite matters more than the analytics label.
        let link = garden_invite_link("Woody_WeedPecker_bot", 7, Some("utm!"));
        assert!(
            link.ends_with("start=garden__7"),
            "expected fallback to plain attribution: {link}"
        );
    }

    #[test]
    fn garden_share_text_never_leaves_the_link_bare() {
        // `garden__{id}__{source}` carries four-plus underscores — more
        // pairable than the referral link the incident was reported on. The
        // markdown wrapper is the only safe vehicle in shared text.
        let link = garden_invite_link("Woody_WeedPecker_bot", 12345, Some("utm_a"));
        let text = garden_share_text(&link, crate::trios::core::Lang::Russian);
        assert!(
            text.contains(&format!("]({link})")),
            "link not wrapped: {text}"
        );
        assert!(!text.ends_with(&link), "bare link as the last line: {text}");
        assert!(
            text.contains("Загляни в мой сад"),
            "garden promo line missing: {text}"
        );
    }
}

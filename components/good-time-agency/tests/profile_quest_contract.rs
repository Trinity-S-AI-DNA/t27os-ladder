//! Pure acceptance rules for profile quests.
//!
//! Database-backed endpoint coverage lives beside this file, but these rules
//! must stay runnable without Postgres: they are the lock that prevents the UI
//! or admin panel from silently redefining what "active" and "completed" mean.

use woody_weed_bot::trios::profile_quests::{classify_quest, normalize_code_word, QuestLifecycle};

#[test]
fn code_words_ignore_case_and_accidental_outer_whitespace() {
    assert_eq!(normalize_code_word("  Зелёный Дракон  "), "зелёный дракон");
    assert_eq!(normalize_code_word("RUNTZ"), "runtz");
}

#[test]
fn an_unfinished_published_quest_is_active() {
    assert_eq!(classify_quest(true, 4, 1), Some(QuestLifecycle::Active));
}

#[test]
fn every_stage_completed_moves_the_quest_to_memory_archive() {
    assert_eq!(classify_quest(true, 4, 4), Some(QuestLifecycle::Completed));
}

#[test]
fn a_completed_quest_stays_in_the_archive_after_admin_hides_it() {
    assert_eq!(classify_quest(false, 4, 4), Some(QuestLifecycle::Completed));
}

#[test]
fn a_hidden_unfinished_or_empty_quest_is_not_visible() {
    assert_eq!(classify_quest(false, 4, 1), None);
    assert_eq!(classify_quest(true, 0, 0), None);
}

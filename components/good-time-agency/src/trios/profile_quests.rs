//! Pure rules shared by the profile-quest API and its acceptance tests.

/// A quest has exactly two participant-facing homes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestLifecycle {
    Active,
    Completed,
}

/// Normalise what a person types without making the secret surprising.
///
/// Case and accidental surrounding/repeated whitespace do not matter. We do
/// not transliterate or replace `ё`: those transformations can turn genuinely
/// different words into the same password.
pub fn normalize_code_word(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Decide whether a quest belongs in the active list, the memory archive, or
/// nowhere. Completion wins over publication: switching a quest off must not
/// erase it from somebody's history.
pub fn classify_quest(
    is_published: bool,
    total_stages: usize,
    completed_stages: usize,
) -> Option<QuestLifecycle> {
    if total_stages == 0 {
        return None;
    }
    if completed_stages >= total_stages {
        Some(QuestLifecycle::Completed)
    } else if is_published {
        Some(QuestLifecycle::Active)
    } else {
        None
    }
}

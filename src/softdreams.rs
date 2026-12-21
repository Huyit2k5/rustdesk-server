//! Softdreams: temporary support codes as peer IDs.
//!
//! IDs starting with SD_CODE_PREFIX (e.g. "SD482913") are session codes issued
//! by the Softdreams backend, not permanent machine IDs: another machine may
//! take a code over once its previous holder has been silent for
//! SD_CODE_IDLE_SECS, and code IDs are kept in memory only (never in the DB),
//! so a code can be reissued to the next customer. Unset prefix = stock behaviour.

use std::time::Duration;

lazy_static::lazy_static! {
    static ref PREFIX: String = std::env::var("SD_CODE_PREFIX").unwrap_or_default();
    static ref IDLE: Duration = Duration::from_secs(
        std::env::var("SD_CODE_IDLE_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(120),
    );
}

/// True when id is a Softdreams session code.
pub fn is_code_id(id: &str) -> bool {
    is_code(&PREFIX, id)
}

/// True when a different machine may register this code now.
pub fn may_take_over(id: &str, idle: Duration) -> bool {
    take_over(&PREFIX, *IDLE, id, idle)
}

fn is_code(prefix: &str, id: &str) -> bool {
    !prefix.is_empty() && id.starts_with(prefix)
}

fn take_over(prefix: &str, max_idle: Duration, id: &str, idle: Duration) -> bool {
    is_code(prefix, id) && idle >= max_idle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_behaviour_without_prefix() {
        assert!(!is_code("", "SD482913"));
        assert!(!take_over("", Duration::ZERO, "SD482913", Duration::from_secs(9999)));
    }

    #[test]
    fn codes_change_hands_only_after_idle() {
        let ttl = Duration::from_secs(120);
        assert!(is_code("SD", "SD482913"));
        assert!(!is_code("SD", "123456789"));
        assert!(!take_over("SD", ttl, "SD482913", Duration::from_secs(30)));
        assert!(take_over("SD", ttl, "SD482913", Duration::from_secs(121)));
        assert!(!take_over("SD", ttl, "123456789", Duration::from_secs(9999)));
    }
}

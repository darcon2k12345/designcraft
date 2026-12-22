//! Patronus support link (Help menu, About, start screen, title bar, CLI, MCP).

use serde_json::{Value, json};

/// Patronus support email address.
pub const SUPPORT_EMAIL: &str = "support@patronusuk.com";
/// Mailto URI opened by Request Support.
pub const SUPPORT: &str = "mailto:support@patronusuk.com";

/// All links as JSON (the `app.links` command).
pub fn all() -> Value {
    json!({
        "support": SUPPORT,
        "supportEmail": SUPPORT_EMAIL,
    })
}

/// A link by key (`requestSupport` / `support`).
pub fn get(key: &str) -> Option<&'static str> {
    match key {
        "requestSupport" | "support" => Some(SUPPORT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_link_is_a_mailto_uri() {
        assert_eq!(SUPPORT, format!("mailto:{SUPPORT_EMAIL}"));
        assert_eq!(get("requestSupport"), Some(SUPPORT));
        assert_eq!(get("support"), Some(SUPPORT));
        assert_eq!(all()["support"], SUPPORT);
        assert_eq!(all()["supportEmail"], SUPPORT_EMAIL);
        for removed in ["discord", "website", "appPage", "github", "issues"] {
            assert!(get(removed).is_none(), "{removed} should be removed");
        }
    }
}

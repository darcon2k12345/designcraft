//! Patronus Design support link (Help menu, About, start screen, CLI, MCP).

use serde_json::{Value, json};

/// Patronus support email address.
pub const SUPPORT_EMAIL: &str = "support@patronusuk.com";
/// Mailto link that opens the user's email app addressed to Patronus support.
pub const SUPPORT: &str = "mailto:support@patronusuk.com";

/// All links as JSON (the `app.links` command).
pub fn all() -> Value {
    json!({
        "support": SUPPORT,
    })
}

/// A link by key (`support`).
pub fn get(key: &str) -> Option<&'static str> {
    Some(match key {
        "support" => SUPPORT,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_link_points_to_patronus_email() {
        assert_eq!(SUPPORT, format!("mailto:{SUPPORT_EMAIL}"));
        assert_eq!(get("support"), Some(SUPPORT));
        assert_eq!(all()["support"], SUPPORT);
        for removed in ["discord", "website", "appPage", "github", "issues"] {
            assert_eq!(get(removed), None, "{removed} should be removed");
            assert!(all().get(removed).is_none(), "{removed} should not appear in app.links");
        }
    }
}

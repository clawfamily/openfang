//! Utilities for Feishu/Lark-specific migration behavior.

/// Convert a legacy Feishu/Lark domain value into a normalized Open Platform base URL.
///
/// Examples:
/// - `example.feishu.cn` -> `https://example.feishu.cn`
/// - `https://open.larksuite.com/` -> `https://open.larksuite.com`
pub fn domain_to_base_url(domain: &str) -> String {
    format!(
        "https://{}",
        domain
            .trim()
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_end_matches('/')
    )
}

#[cfg(test)]
mod tests {
    use super::domain_to_base_url;

    #[test]
    fn trims_scheme_and_trailing_slash() {
        assert_eq!(
            domain_to_base_url("https://open.larksuite.com/"),
            "https://open.larksuite.com"
        );
    }

    #[test]
    fn adds_scheme_when_missing() {
        assert_eq!(
            domain_to_base_url("example.feishu.cn"),
            "https://example.feishu.cn"
        );
    }
}

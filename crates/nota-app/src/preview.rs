use url::Url;

pub fn external_navigation_target(uri: &str) -> Option<Url> {
    let url = Url::parse(uri).ok()?;
    matches!(url.scheme(), "http" | "https" | "mailto").then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_navigation_requires_an_allowed_scheme() {
        assert!(external_navigation_target("https://example.com").is_some());
        assert!(external_navigation_target("mailto:hello@example.com").is_some());
        assert!(external_navigation_target("file:///etc/passwd").is_none());
        assert!(external_navigation_target("javascript:alert(1)").is_none());
    }
}

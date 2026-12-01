use url::Url;

pub fn external_navigation_target(uri: &str, user_activated: bool) -> Option<Url> {
    if !user_activated {
        return None;
    }
    let url = Url::parse(uri).ok()?;
    matches!(url.scheme(), "http" | "https" | "mailto").then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_navigation_requires_user_activation_and_an_allowed_scheme() {
        assert!(external_navigation_target("https://example.com", true).is_some());
        assert!(external_navigation_target("mailto:hello@example.com", true).is_some());
        assert!(external_navigation_target("https://example.com", false).is_none());
        assert!(external_navigation_target("file:///etc/passwd", true).is_none());
        assert!(external_navigation_target("javascript:alert(1)", true).is_none());
    }
}

use tauri::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationDecision {
    AllowInApp,
    OpenExternal,
    Block,
}

const ALLOWED_MAIN_HOSTS: &[&str] = &[
    "muse.ai",
    "auth.muse.ai",
    "www.facebook.com",
    "www.instagram.com",
    "auth.meta.com",
];

pub fn decide_main_navigation(url: &Url) -> NavigationDecision {
    match url.scheme() {
        "about" | "blob" => NavigationDecision::AllowInApp,
        "emus"
            if url.host_str() == Some("localhost")
                && matches!(url.path(), "/offline" | "/retry") =>
        {
            NavigationDecision::AllowInApp
        }
        "https" => match url.host_str() {
            Some(host) if ALLOWED_MAIN_HOSTS.contains(&host) => NavigationDecision::AllowInApp,
            Some(_) => NavigationDecision::OpenExternal,
            None => NavigationDecision::Block,
        },
        "http" | "mailto" | "tel" => NavigationDecision::OpenExternal,
        _ => NavigationDecision::Block,
    }
}

pub fn decide_frame_navigation(url: &Url) -> NavigationDecision {
    match url.scheme() {
        "emus"
            if url.host_str() == Some("localhost")
                && matches!(url.path(), "/offline" | "/retry") =>
        {
            NavigationDecision::AllowInApp
        }
        "http" | "https" | "about" | "blob" | "data" => NavigationDecision::AllowInApp,
        "mailto" | "tel" => NavigationDecision::OpenExternal,
        _ => NavigationDecision::Block,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_decision(url: &str) -> NavigationDecision {
        decide_main_navigation(&Url::parse(url).unwrap())
    }

    fn frame_decision(url: &str) -> NavigationDecision {
        decide_frame_navigation(&Url::parse(url).unwrap())
    }

    #[test]
    fn allows_muse_and_observed_login_hosts() {
        for url in [
            "https://muse.ai/chat",
            "https://auth.muse.ai/login",
            "https://www.facebook.com/login",
            "https://www.instagram.com/accounts/login",
            "https://auth.meta.com/login",
            "about:blank",
        ] {
            assert_eq!(main_decision(url), NavigationDecision::AllowInApp, "{url}");
        }
    }

    #[test]
    fn allows_only_the_local_offline_page() {
        assert_eq!(
            main_decision("emus://localhost/offline"),
            NavigationDecision::AllowInApp
        );
        assert_eq!(
            main_decision("emus://localhost/other"),
            NavigationDecision::Block
        );
        assert_eq!(
            frame_decision("emus://localhost/offline"),
            NavigationDecision::AllowInApp
        );
        assert_eq!(
            main_decision("emus://localhost/retry"),
            NavigationDecision::AllowInApp
        );
        assert_eq!(
            frame_decision("emus://localhost/retry"),
            NavigationDecision::AllowInApp
        );
        assert_eq!(
            frame_decision("emus://localhost/other"),
            NavigationDecision::Block
        );
    }

    #[test]
    fn opens_other_web_pages_externally() {
        for url in [
            "https://example.com",
            "https://muse.ai.evil.com",
            "https://evil-muse.ai",
            "http://muse.ai",
            "mailto:halo@example.com",
            "tel:+628123456789",
        ] {
            assert_eq!(
                main_decision(url),
                NavigationDecision::OpenExternal,
                "{url}"
            );
        }
    }

    #[test]
    fn blocks_dangerous_main_schemes() {
        for url in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,halo",
            "custom-scheme://open",
        ] {
            assert_eq!(main_decision(url), NavigationDecision::Block, "{url}");
        }
    }

    #[test]
    fn allows_embedded_frames_but_blocks_dangerous_schemes() {
        for url in [
            "https://js.stripe.com/v3",
            "https://x-marketing.fbthirdpartypixel.com/pixel",
            "data:text/html,embed",
        ] {
            assert_eq!(frame_decision(url), NavigationDecision::AllowInApp, "{url}");
        }

        assert_eq!(
            frame_decision("mailto:halo@example.com"),
            NavigationDecision::OpenExternal
        );
        assert_eq!(
            frame_decision("javascript:alert(1)"),
            NavigationDecision::Block
        );
        assert_eq!(
            frame_decision("file:///etc/passwd"),
            NavigationDecision::Block
        );
    }
}

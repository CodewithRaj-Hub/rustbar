//! Keep secrets out of the clipboard history.
//! The patterns are few and strict: a commit, an address or a page about
//! passwords must still be remembered.

/// True when the text looks like an access key, a token or a private key.
pub fn looks_secret(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() || t.len() > 50_000 {
        return false;
    }
    // Private keys / certificates with a PEM header.
    if t.contains("-----BEGIN ") && t.contains("PRIVATE KEY-----") {
        return true;
    }
    // The whole text must be one token (no spaces or newlines): secrets are
    // copied alone, prose about them is not.
    if t.split_whitespace().count() != 1 {
        return false;
    }
    let token = t;
    // GitHub tokens.
    for p in ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"] {
        if let Some(rest) = token.strip_prefix(p) {
            if rest.len() >= 20 && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return true;
            }
        }
    }
    // AWS access key id: AKIA + 16 upper-case letters/digits.
    if let Some(rest) = token.strip_prefix("AKIA") {
        if rest.len() == 16 && rest.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
            return true;
        }
    }
    // Slack tokens.
    for p in ["xoxb-", "xoxp-", "xoxa-", "xoxr-", "xoxs-"] {
        if token.starts_with(p) && token.len() >= 20 {
            return true;
        }
    }
    // Stripe live/secret keys.
    for p in ["sk_live_", "rk_live_", "sk_test_"] {
        if let Some(rest) = token.strip_prefix(p) {
            if rest.len() >= 16 && rest.chars().all(|c| c.is_ascii_alphanumeric()) {
                return true;
            }
        }
    }
    // OpenAI-style keys: sk-<20+ alnum>
    if let Some(rest) = token.strip_prefix("sk-") {
        if rest.len() >= 20 && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return true;
        }
    }
    // JSON Web Token: three base64url parts, the first starts with "eyJ".
    if token.starts_with("eyJ") {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() == 3
            && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            && parts[2].len() >= 10
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_token_shapes_are_caught() {
        let gh = format!("ghp_{}", "a1B2".repeat(9));
        assert!(looks_secret(&gh));
        let pat = format!("github_pat_{}", "x".repeat(30));
        assert!(looks_secret(&pat));
        let aws = format!("AKIA{}", "ABCDEFGH12345678");
        assert!(looks_secret(&aws));
        let slack = format!("xoxb-{}", "1".repeat(20));
        assert!(looks_secret(&slack));
        let stripe = format!("sk_live_{}", "9".repeat(20));
        assert!(looks_secret(&stripe));
        let openai = format!("sk-{}", "A".repeat(24));
        assert!(looks_secret(&openai));
        assert!(looks_secret("-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----"));
    }

    #[test]
    fn jwt_shape_is_caught() {
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abcdefghij1234";
        assert!(looks_secret(jwt));
        // A sentence that starts with eyJ is not a token.
        assert!(!looks_secret("eyJ is not a word"));
    }

    #[test]
    fn ordinary_copied_things_stay() {
        for s in [
            "hello world",
            "Commit 1234567890abcdef",
            "https://example.com/page?x=1",
            "meeting at 10:30",
            "Dentist at 3pm tomorrow",
            "How do I store my password safely?",
            "user@example.com",
            "sk-short",
            "ghp_tooshort",
            "AKIA123",
            "-----BEGIN CERTIFICATE-----\nabc",
        ] {
            assert!(!looks_secret(s), "must stay remembered: {s}");
        }
    }
}

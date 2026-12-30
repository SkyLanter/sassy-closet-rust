//! Fixture smoke check for a generated storefront preview.
//! NOT a sanitizer and NOT an HTML parser: it only greps fixed literals in
//! fixtures emitted by our own generator. Never treat it as a security
//! boundary or run it on untrusted input.

/// Validate one generated preview fixture against the exact fixed `brand`
/// and a positive expected number of product cards.
///
/// Requires: exact `<title>{brand}</title>` and `<h1>{brand}</h1>`, a
/// `TEST ONLY` notice, exactly `expected_cards` `<article` openings, and
/// anchor+ID pairs (`href="#name"` plus `id="name"`) for `collection` and
/// `sizing`. Rejects the literals `<form`, `<script`, `http://`, `https://`
/// (checked case-insensitively).
pub fn check_fixture(html: &str, brand: &str, expected_cards: usize) -> Result<(), String> {
    if expected_cards == 0 {
        return Err("expected_cards must be positive".into());
    }
    let lower = html.to_ascii_lowercase();
    for banned in ["<form", "<script", "http://", "https://"] {
        if lower.contains(banned) {
            return Err(format!("banned literal present: {banned}"));
        }
    }
    if !html.contains(&format!("<title>{brand}</title>")) {
        return Err(format!("missing exact title for {brand}"));
    }
    if !html.contains(&format!("<h1>{brand}</h1>")) {
        return Err(format!("missing exact h1 for {brand}"));
    }
    if !html.contains("TEST ONLY") {
        return Err("missing TEST ONLY notice".into());
    }
    let articles = html.matches("<article").count();
    if articles != expected_cards {
        return Err(format!("expected {expected_cards} articles, found {articles}"));
    }
    for name in ["collection", "sizing"] {
        let href = format!("href=\"#{name}\"");
        let id = format!("id=\"{name}\"");
        if !html.contains(&href) {
            return Err(format!("missing {href}"));
        }
        if !html.contains(&id) {
            return Err(format!("missing {id}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_fixture;

    fn fixture(brand: &str, cards: usize) -> String {
        let mut html = format!(
            "<!doctype html><html><head><title>{brand}</title></head><body>\
             <p>TEST ONLY fixture</p><h1>{brand}</h1>\
             <a href=\"#collection\">Collection</a><a href=\"#sizing\">Sizing</a>\
             <section id=\"collection\"></section><section id=\"sizing\"></section>"
        );
        for i in 0..cards {
            html.push_str(&format!("<article>card {i}</article>"));
        }
        html.push_str("</body></html>");
        html
    }

    const A: &str = "Aurora Threads";
    const B: &str = "Cobalt & Pine";

    #[test]
    fn accepts_two_synthetic_storefronts() {
        assert_eq!(check_fixture(&fixture(A, 2), A, 2), Ok(()));
        assert_eq!(check_fixture(&fixture(B, 3), B, 3), Ok(()));
    }

    #[test]
    fn rejects_bad_title_and_h1() {
        let html = fixture(A, 2).replace(&format!("<title>{A}</title>"), "<title>Other</title>");
        assert!(check_fixture(&html, A, 2).unwrap_err().contains("title"));
        let html = fixture(A, 2).replace(&format!("<h1>{A}</h1>"), "<h1>Other</h1>");
        assert!(check_fixture(&html, A, 2).unwrap_err().contains("h1"));
    }

    #[test]
    fn rejects_missing_notice_and_wrong_card_count() {
        let html = fixture(A, 2).replace("TEST ONLY", "");
        assert!(check_fixture(&html, A, 2).unwrap_err().contains("TEST ONLY"));
        assert!(check_fixture(&fixture(A, 2), A, 3).unwrap_err().contains("articles"));
        assert!(check_fixture(&fixture(A, 2), A, 1).unwrap_err().contains("articles"));
    }

    #[test]
    fn rejects_missing_anchor_or_id_pairs() {
        for needle in [
            "href=\"#collection\"",
            "id=\"collection\"",
            "href=\"#sizing\"",
            "id=\"sizing\"",
        ] {
            let html = fixture(A, 2).replace(needle, "");
            assert!(check_fixture(&html, A, 2).unwrap_err().contains(needle), "{needle}");
        }
    }

    #[test]
    fn rejects_banned_literals_and_non_positive_count() {
        for bad in ["<form action=x>", "<script>", "http://x", "https://x"] {
            let html = fixture(A, 2).replace("</body>", &format!("{bad}</body>"));
            assert!(check_fixture(&html, A, 2).is_err(), "{bad}");
        }
        assert!(check_fixture(&fixture(A, 1), A, 0).is_err());
    }
}

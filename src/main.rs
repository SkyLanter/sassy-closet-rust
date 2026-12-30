use std::fmt::Write;
use std::process::ExitCode;

extern crate catalog;

use catalog::{Catalog, CatalogError, PublicItem, Record, Status};

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

fn format_cents(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn render(products: &[PublicItem]) -> String {
    let mut h = String::from("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Sassy Closet Rust</title><style>");
    h.push_str("body{margin:0;font-family:system-ui,sans-serif;background:#fff7f2;color:#2a1a14}header{padding:2rem 1rem;text-align:center;background:#7a2e1d;color:#fff}h1{margin:0 0 .5rem}main{max-width:60rem;margin:auto;padding:1rem}.test{display:inline-block;padding:.25rem .75rem;border:2px solid currentColor;font-weight:700;letter-spacing:.1em}nav a{color:#7a2e1d;margin:0 .5rem}.grid{display:grid;gap:1rem;grid-template-columns:repeat(auto-fit,minmax(14rem,1fr))}article{background:#fff;border:1px solid #e6cfc6;border-radius:.75rem;padding:1rem}footer{padding:2rem 1rem;text-align:center;font-size:.85rem;color:#6b4a3e}@media(max-width:30rem){header{padding:1.5rem .75rem}}");
    h.push_str("</style></head><body><header><h1>");
    h.push_str(&esc("Sassy Closet Rust"));
    h.push_str("</h1><p class=\"test\">TEST ONLY</p><p>Fictional clothing items. Sample copy only; categories, sizes and fit details are fictional and unconfirmed.</p></header><main><nav><a href=\"#collection\">Collection</a><a href=\"#sizing\">Sizing</a></nav><section id=\"collection\"><h2>Collection</h2><div class=\"grid\">");
    for p in products {
        let _ = write!(
            h,
            "<article><h3>{}</h3><p>Mock SKU: {} | Mock price: {} (fictional)</p></article>",
            esc(&p.title),
            esc(&p.sku),
            format_cents(p.price_cents)
        );
    }
    h.push_str("</div></section><section id=\"sizing\"><h2>Sizing</h2><p>Sample sizing copy only. Categories, sizes and fit details are fictional and unconfirmed; these size labels are placeholders for layout testing only.</p></section></main><footer>Demo storefront - nothing is sold here. TEST ONLY.</footer></body></html>");
    h
}

fn record(
    sku: &str,
    title: &str,
    status: Status,
    stock: u64,
    approved_price_cents: Option<u64>,
) -> Record {
    Record {
        sku: sku.to_string(),
        title: title.to_string(),
        status,
        stock,
        approved_price_cents,
        private_cost_cents: 500,
        private_notes: "fictional internal note".to_string(),
    }
}

fn fixture_catalog() -> Result<Catalog, CatalogError> {
    Catalog::new(vec![
        record("FICT-001", "Rust & Rose", Status::Active, 3, Some(2800)),
        record("FICT-002", "Copper Coil", Status::Active, 2, Some(3400)),
        record("FICT-003", "Ember Tip", Status::Active, 1, Some(5200)),
        record("FICT-CANARY", "HELD CANARY MUST NOT APPEAR", Status::Held, 5, None),
    ])
}

fn main() -> ExitCode {
    let catalog = match fixture_catalog() {
        Ok(catalog) => catalog,
        Err(err) => {
            eprintln!("failed to construct fixture catalog: {err:?}");
            return ExitCode::FAILURE;
        }
    };

    let products = catalog.list();
    print!("{}", render(&products));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_escapes_html_specials() {
        assert_eq!(esc("&<>\"'"), "&amp;&lt;&gt;&quot;&#39;");
    }

    #[test]
    fn esc_preserves_plain_text() {
        assert_eq!(esc("Sassy Closet Rust"), "Sassy Closet Rust");
        assert_eq!(esc("Tops Fictive A / B / C"), "Tops Fictive A / B / C");
    }

    #[test]
    fn format_cents_renders_mock_prices() {
        assert_eq!(format_cents(0), "0.00");
        assert_eq!(format_cents(5), "0.05");
        assert_eq!(format_cents(1299), "12.99");
        assert_eq!(format_cents(2800), "28.00");
    }

    #[test]
    fn render_has_exact_brand_title_and_h1() {
        let catalog = fixture_catalog().expect("fixture catalog should build");
        let html = render(&catalog.list());
        assert!(html.contains("<title>Sassy Closet Rust</title>"));
        assert!(html.contains("<h1>Sassy Closet Rust</h1>"));
    }

    #[test]
    fn render_uses_catalog_list_for_visible_cards() {
        let catalog = fixture_catalog().expect("fixture catalog should build");
        let items = catalog.list();
        assert_eq!(items.len(), 3, "fixture should expose exactly three active items");

        let html = render(&items);
        assert!(html.contains("<h3>Rust &amp; Rose</h3>"));
        assert!(html.contains("<h3>Copper Coil</h3>"));
        assert!(html.contains("<h3>Ember Tip</h3>"));
        assert!(html.contains("Mock SKU: FICT-001"));
        assert!(html.contains("Mock SKU: FICT-002"));
        assert!(html.contains("Mock SKU: FICT-003"));
        assert!(html.contains("Mock price: 28.00 (fictional)"));
        assert!(html.contains("Mock price: 34.00 (fictional)"));
        assert!(html.contains("Mock price: 52.00 (fictional)"));

        assert!(!html.contains("FICT-CANARY"));
        assert!(!html.contains("HELD CANARY MUST NOT APPEAR"));
    }

    #[test]
    fn catalog_visibility_actually_affects_rendering() {
        let visible = Catalog::new(vec![record(
            "VIS-1",
            "Visible One",
            Status::Active,
            2,
            Some(1200),
        )])
        .expect("visible catalog should build");

        let with_hidden = Catalog::new(vec![
            record("VIS-1", "Visible One", Status::Active, 2, Some(1200)),
            record("HELD-1", "Held Canary", Status::Held, 2, Some(9900)),
            record("DRAFT-1", "Draft Canary", Status::Draft, 2, Some(9900)),
            record("SOLD-1", "Sold Canary", Status::Sold, 2, Some(9900)),
            record("UNAPPROVED-1", "Unapproved Canary", Status::Active, 2, None),
            record("ZERO-STOCK-1", "Zero Stock Canary", Status::Active, 0, Some(9900)),
            record("ZERO-PRICE-1", "Zero Price Canary", Status::Active, 2, Some(0)),
        ])
        .expect("catalog with hidden records should build");

        let visible_html = render(&visible.list());
        let with_hidden_html = render(&with_hidden.list());

        assert_eq!(
            visible_html, with_hidden_html,
            "hidden records must not change rendered output"
        );

        for canary in [
            "Held Canary",
            "Draft Canary",
            "Sold Canary",
            "Unapproved Canary",
            "Zero Stock Canary",
            "Zero Price Canary",
        ] {
            assert!(
                !with_hidden_html.contains(canary),
                "hidden canary leaked into rendering: {canary}"
            );
        }
    }

    #[test]
    fn adding_a_visible_item_changes_rendering() {
        let one = Catalog::new(vec![record("A-1", "Alpha", Status::Active, 1, Some(1000))])
            .expect("one-item catalog should build");
        let two = Catalog::new(vec![
            record("A-1", "Alpha", Status::Active, 1, Some(1000)),
            record("B-2", "Beta", Status::Active, 1, Some(2000)),
        ])
        .expect("two-item catalog should build");

        let one_html = render(&one.list());
        let two_html = render(&two.list());

        assert!(!one_html.contains("Beta"));
        assert!(two_html.contains("Beta"));
        assert_ne!(one_html, two_html);
    }

    #[test]
    fn render_escapes_catalog_titles_and_skus() {
        let catalog = Catalog::new(vec![record(
            "SKU<&>\"'",
            "<script>alert(\"x\")</script>",
            Status::Active,
            1,
            Some(100),
        )])
        .expect("escaping catalog should build");

        let html = render(&catalog.list());
        assert!(html.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;"));
        assert!(html.contains("SKU&lt;&amp;&gt;&quot;&#39;"));
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn render_has_correct_mock_and_test_only_labels() {
        let catalog = fixture_catalog().expect("fixture catalog should build");
        let html = render(&catalog.list());

        assert!(html.contains("<p class=\"test\">TEST ONLY</p>"));
        assert!(html.contains("Demo storefront - nothing is sold here. TEST ONLY."));
        assert!(html.contains("Fictional clothing items."));
        assert!(html.contains("Sample sizing copy only."));
        assert!(html.contains("Mock SKU: FICT-001 | Mock price: 28.00 (fictional)"));
        assert!(!html.contains("fictional internal note"));
        assert!(!html.contains("private_cost_cents"));
    }

    #[test]
    fn render_has_valid_local_anchor_targets() {
        let catalog = fixture_catalog().expect("fixture catalog should build");
        let html = render(&catalog.list());

        assert!(html.contains("href=\"#collection\""));
        assert!(html.contains("href=\"#sizing\""));
        assert!(html.contains("id=\"collection\""));
        assert!(html.contains("id=\"sizing\""));

        for target in ["collection", "sizing"] {
            let href = format!("href=\"#{}\"", target);
            let id = format!("id=\"{}\"", target);
            assert!(html.contains(&href), "missing anchor {}", href);
            assert!(html.contains(&id), "missing target {}", id);
        }
    }

    #[test]
    fn render_has_test_only_nav_responsive_and_no_forms_or_remote_assets() {
        let catalog = fixture_catalog().expect("fixture catalog should build");
        let html = render(&catalog.list());

        assert!(html.contains("TEST ONLY"));
        assert!(html.contains("name=\"viewport\"") && html.contains("@media"));

        for banned in [
            "<form", "<script", "<iframe", "<img", "<link", "src=", "url(", "http://", "https://",
            "checkout", "onclick", "fetch(",
        ] {
            assert!(!html.contains(banned), "found {banned}");
        }
    }

    #[test]
    fn render_sizing_section_is_explicitly_fictional() {
        let catalog = fixture_catalog().expect("fixture catalog should build");
        let html = render(&catalog.list());

        assert!(html.contains("<section id=\"sizing\"><h2>Sizing</h2>"));
        assert!(html.contains("fictional and unconfirmed"));
        assert!(html.contains("placeholders for layout testing only"));

        for banned in [
            "true to size", "guaranteed fit", "every size", "standard sizing", "size chart",
        ] {
            assert!(!html.contains(banned), "found misleading sizing claim: {banned}");
        }
    }

    #[test]
    fn render_omits_real_currency_inventory_and_fabric_claims() {
        let catalog = fixture_catalog().expect("fixture catalog should build");
        let html = render(&catalog.list());

        for banned in [
            "$", "USD", "in stock", "inventory", "small-batch", "hand-finished",
            "cotton", "linen", "wool", "leather", "silk", "polyester", "denim",
        ] {
            assert!(!html.contains(banned), "found unsupported claim: {banned}");
        }

        assert!(html.contains("Mock price:"));
        assert!(html.contains("(fictional)"));
    }
}

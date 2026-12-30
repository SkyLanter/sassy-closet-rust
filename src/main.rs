use std::fmt::Write;

struct Product {
    name: &'static str,
    category: &'static str,
    sizes: &'static str,
}

const PRODUCTS: [Product; 3] = [
    Product { name: "Rust & Rose", category: "Tops", sizes: "Fictive A / B / C" },
    Product { name: "Copper Coil", category: "Bottoms", sizes: "Fictive A / B / C" },
    Product { name: "Ember Tip", category: "Outerwear", sizes: "Fictive A / B / C" },
];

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

fn render(products: &[Product]) -> String {
    let mut h = String::from("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Sassy Closet Rust</title><style>");
    h.push_str("body{margin:0;font-family:system-ui,sans-serif;background:#fff7f2;color:#2a1a14}header{padding:2rem 1rem;text-align:center;background:#7a2e1d;color:#fff}h1{margin:0 0 .5rem}main{max-width:60rem;margin:auto;padding:1rem}.test{display:inline-block;padding:.25rem .75rem;border:2px solid currentColor;font-weight:700;letter-spacing:.1em}nav a{color:#7a2e1d;margin:0 .5rem}.grid{display:grid;gap:1rem;grid-template-columns:repeat(auto-fit,minmax(14rem,1fr))}article{background:#fff;border:1px solid #e6cfc6;border-radius:.75rem;padding:1rem}footer{padding:2rem 1rem;text-align:center;font-size:.85rem;color:#6b4a3e}@media(max-width:30rem){header{padding:1.5rem .75rem}}");
    h.push_str("</style></head><body><header><h1>");
    h.push_str(&esc("Sassy Closet Rust"));
    h.push_str("</h1><p class=\"test\">TEST ONLY</p><p>Fictional clothing items. Sample copy only; categories, sizes and fit details are fictional and unconfirmed.</p></header><main><nav><a href=\"#collection\">Collection</a><a href=\"#sizing\">Sizing</a></nav><section id=\"collection\"><h2>Collection</h2><div class=\"grid\">");
    for p in products {
        let _ = write!(
            h,
            "<article><h3>{}</h3><p>Category: {} | Sizes: {} (fictional)</p></article>",
            esc(p.name),
            esc(p.category),
            esc(p.sizes)
        );
    }
    h.push_str("</div></section><section id=\"sizing\"><h2>Sizing</h2><p>Sample sizing copy only. Categories, sizes and fit details are fictional and unconfirmed; these size labels are placeholders for layout testing only.</p></section></main><footer>Demo storefront - nothing is sold here. TEST ONLY.</footer></body></html>");
    h
}

fn main() {
    print!("{}", render(&PRODUCTS));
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
    fn render_has_exact_brand_title_and_h1() {
        let html = render(&PRODUCTS);
        assert!(html.contains("<title>Sassy Closet Rust</title>"));
        assert!(html.contains("<h1>Sassy Closet Rust</h1>"));
    }

    #[test]
    fn render_has_category_labels_for_each_item() {
        let html = render(&PRODUCTS);
        assert!(html.contains("Category: Tops"));
        assert!(html.contains("Category: Bottoms"));
        assert!(html.contains("Category: Outerwear"));
        assert!(html.contains("Sizes: Fictive A / B / C"));
        for p in &PRODUCTS {
            assert!(html.contains(&esc(p.name)), "missing name {}", p.name);
            assert!(html.contains(p.category), "missing category {}", p.category);
        }
    }

    #[test]
    fn render_has_valid_local_anchor_targets() {
        let html = render(&PRODUCTS);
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
        let html = render(&PRODUCTS);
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
        let html = render(&PRODUCTS);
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
    fn render_escapes_untrusted_fields() {
        let p = [Product {
            name: "<script>alert(\"x\")</script>",
            category: "A&B",
            sizes: "'S'",
        }];
        let html = render(&p);
        assert!(html.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("A&amp;B") && html.contains("&#39;S&#39;"));
    }

    #[test]
    fn render_omits_prices_inventory_and_fabric_claims() {
        let html = render(&PRODUCTS);
        for banned in [
            "$", "price", "USD", "in stock", "inventory", "small-batch", "hand-finished",
            "cotton", "linen", "wool", "leather", "silk", "polyester", "denim",
        ] {
            assert!(!html.contains(banned), "found unsupported claim: {banned}");
        }
    }
}

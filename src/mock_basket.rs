//! Test-only fictional basket totals. Never for real orders.
use std::collections::BTreeSet;

pub type Cents = u64;
pub const TEST_ONLY: bool = true;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineItem {
    pub sku: String,
    pub quantity: u64,
    pub unit_price_cents: Cents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestBasketTotal {
    pub total_cents: Cents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BasketError {
    Empty,
    InvalidSku,
    DuplicateSku,
    ZeroQuantity,
    ZeroPrice,
    LineOverflow,
    TotalOverflow,
}

pub fn validate_sku(sku: &str) -> bool {
    if sku.is_empty() || sku.len() > 32 {
        return false;
    }

    sku.split('-').all(|segment| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    })
}

pub fn test_basket_total(items: &[LineItem]) -> Result<TestBasketTotal, BasketError> {
    if items.is_empty() {
        return Err(BasketError::Empty);
    }

    let mut seen = BTreeSet::new();
    let mut total: Cents = 0;

    for item in items {
        if !validate_sku(&item.sku) {
            return Err(BasketError::InvalidSku);
        }
        if !seen.insert(item.sku.as_str()) {
            return Err(BasketError::DuplicateSku);
        }
        if item.quantity == 0 {
            return Err(BasketError::ZeroQuantity);
        }
        if item.unit_price_cents == 0 {
            return Err(BasketError::ZeroPrice);
        }

        let line = item
            .quantity
            .checked_mul(item.unit_price_cents)
            .ok_or(BasketError::LineOverflow)?;
        total = total.checked_add(line).ok_or(BasketError::TotalOverflow)?;
    }

    Ok(TestBasketTotal { total_cents: total })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(sku: &str, qty: u64, price: Cents) -> LineItem {
        LineItem {
            sku: sku.into(),
            quantity: qty,
            unit_price_cents: price,
        }
    }

    fn expected(total_cents: Cents) -> TestBasketTotal {
        TestBasketTotal { total_cents }
    }

    #[test]
    fn single_line_total() {
        assert_eq!(
            test_basket_total(&[item("SKU-1", 3, 250)]),
            Ok(expected(750))
        );
    }

    #[test]
    fn multiple_lines_sum() {
        let items = [item("SKU-1", 2, 199), item("SKU-2", 3, 450)];
        assert_eq!(test_basket_total(&items), Ok(expected(1748)));
    }

    #[test]
    fn empty_basket_rejected() {
        assert_eq!(test_basket_total(&[]), Err(BasketError::Empty));
    }

    #[test]
    fn duplicate_sku_rejected() {
        let items = [item("SKU-1", 1, 100), item("SKU-1", 2, 200)];
        assert_eq!(test_basket_total(&items), Err(BasketError::DuplicateSku));
    }

    #[test]
    fn invalid_sku_rejected() {
        for sku in ["", "sku-1", "SKU 1", "SKU_1"] {
            assert_eq!(
                test_basket_total(&[item(sku, 1, 100)]),
                Err(BasketError::InvalidSku)
            );
        }
        assert_eq!(
            test_basket_total(&[item(&"A".repeat(33), 1, 100)]),
            Err(BasketError::InvalidSku)
        );
    }

    #[test]
    fn malformed_hyphen_skus_rejected() {
        for sku in [
            "-SKU",
            "SKU-",
            "SKU--1",
            "SKU-1--2",
            "-SKU-1",
            "SKU-1-",
            "-",
            "--",
            "---",
            "----",
            "A--B",
            "-A-B-",
        ] {
            assert_eq!(
                test_basket_total(&[item(sku, 1, 100)]),
                Err(BasketError::InvalidSku),
                "malformed sku {sku:?} should be rejected"
            );
        }
    }

    #[test]
    fn valid_segmented_skus_accepted() {
        for sku in ["A", "AB12", "A-1-B2", "123-456"] {
            assert_eq!(
                test_basket_total(&[item(sku, 1, 100)]),
                Ok(expected(100)),
                "valid sku {sku:?} should be accepted"
            );
        }
    }

    #[test]
    fn zero_quantity_and_price_rejected() {
        assert_eq!(
            test_basket_total(&[item("SKU-1", 0, 100)]),
            Err(BasketError::ZeroQuantity)
        );
        assert_eq!(
            test_basket_total(&[item("SKU-1", 1, 0)]),
            Err(BasketError::ZeroPrice)
        );
    }

    #[test]
    fn line_subtotal_overflow_rejected() {
        assert_eq!(
            test_basket_total(&[item("SKU-1", u64::MAX, 2)]),
            Err(BasketError::LineOverflow)
        );
    }

    #[test]
    fn total_overflow_rejected() {
        let items = [item("SKU-1", 1, u64::MAX), item("SKU-2", 1, 1)];
        assert_eq!(test_basket_total(&items), Err(BasketError::TotalOverflow));
    }
}

//! Test-only synthetic order total wiring. Never for real orders.
//! Prices come only from `Catalog::lookup`; no caller price is accepted.

#[path = "lib.rs"]
pub mod catalog;
pub mod mock_basket;

pub use catalog::{Catalog, CatalogError, PublicItem, Record, Status};
pub use mock_basket::{
    test_basket_total, BasketError, Cents, LineItem, TestBasketTotal, TEST_ONLY,
};

/// A test-only request. It intentionally carries no price.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestOrderRequest {
    pub sku: String,
    pub quantity: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    Unavailable,
    Basket(BasketError),
}

/// Computes a fictional basket total from public catalog lookup results.
/// Any hidden, unknown, or unapproved line makes the whole basket unavailable.
pub fn synthetic_basket_total(
    catalog: &Catalog,
    requests: &[TestOrderRequest],
) -> Result<TestBasketTotal, OrderError> {
    let mut lines = Vec::with_capacity(requests.len());
    for request in requests {
        let item = catalog.lookup(&request.sku).ok_or(OrderError::Unavailable)?;
        lines.push(LineItem {
            sku: item.sku,
            quantity: request.quantity,
            unit_price_cents: item.price_cents,
        });
    }
    test_basket_total(&lines).map_err(OrderError::Basket)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat(records: Vec<Record>) -> Catalog {
        Catalog::new(records).unwrap()
    }

    fn rec(sku: &str, status: Status, stock: u64, price: Option<u64>) -> Record {
        Record {
            sku: sku.into(),
            title: "Synthetic".into(),
            status,
            stock,
            approved_price_cents: price,
            private_cost_cents: 1,
            private_notes: "private".into(),
        }
    }

    fn req(sku: &str, quantity: u64) -> TestOrderRequest {
        TestOrderRequest { sku: sku.into(), quantity }
    }

    #[test]
    fn exact_total_uses_catalog_prices() {
        let c = cat(vec![
            rec("SKU-1", Status::Active, 5, Some(250)),
            rec("SKU-2", Status::Active, 5, Some(199)),
        ]);
        let requests = [req("SKU-1", 3), req("SKU-2", 2)];
        assert_eq!(
            synthetic_basket_total(&c, &requests),
            Ok(TestBasketTotal { total_cents: 1148 })
        );
    }

    #[test]
    fn unknown_and_hidden_are_the_same_unavailable_result() {
        let c = cat(vec![
            rec("OK-1", Status::Active, 5, Some(100)),
            rec("HELD-1", Status::Held, 1, Some(100)),
            rec("SOLD-1", Status::Sold, 1, Some(100)),
            rec("DRAFT-1", Status::Draft, 1, Some(100)),
            rec("NOAPPROVAL-1", Status::Active, 1, None),
            rec("ZEROPRICE-1", Status::Active, 1, Some(0)),
            rec("ZEROSTOCK-1", Status::Active, 0, Some(100)),
        ]);
        let hidden = [
            "HELD-1", "SOLD-1", "DRAFT-1", "NOAPPROVAL-1",
            "ZEROPRICE-1", "ZEROSTOCK-1", "UNKNOWN-1",
        ];
        for sku in hidden {
            assert_eq!(
                synthetic_basket_total(&c, &[req(sku, 1)]),
                Err(OrderError::Unavailable)
            );
        }
        let mixed = [req("OK-1", 1), req("HELD-1", 1), req("UNKNOWN-1", 1)];
        assert_eq!(
            synthetic_basket_total(&c, &mixed),
            Err(OrderError::Unavailable)
        );
    }

    #[test]
    fn duplicate_sku_uses_basket_validation() {
        let c = cat(vec![rec("SKU-1", Status::Active, 5, Some(100))]);
        let requests = [req("SKU-1", 1), req("SKU-1", 2)];
        assert_eq!(
            synthetic_basket_total(&c, &requests),
            Err(OrderError::Basket(BasketError::DuplicateSku))
        );
    }

    #[test]
    fn zero_quantity_uses_basket_validation() {
        let c = cat(vec![rec("SKU-1", Status::Active, 5, Some(100))]);
        assert_eq!(
            synthetic_basket_total(&c, &[req("SKU-1", 0)]),
            Err(OrderError::Basket(BasketError::ZeroQuantity))
        );
    }

    #[test]
    fn overflow_uses_basket_validation() {
        let c = cat(vec![
            rec("SKU-1", Status::Active, 1, Some(u64::MAX)),
            rec("SKU-2", Status::Active, 1, Some(1)),
        ]);
        assert_eq!(
            synthetic_basket_total(&c, &[req("SKU-1", 1), req("SKU-2", 1)]),
            Err(OrderError::Basket(BasketError::TotalOverflow))
        );
        let c2 = cat(vec![rec("SKU-1", Status::Active, 1, Some(2))]);
        assert_eq!(
            synthetic_basket_total(&c2, &[req("SKU-1", u64::MAX)]),
            Err(OrderError::Basket(BasketError::LineOverflow))
        );
    }
}

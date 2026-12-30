use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status { Draft, Held, Active, Sold }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub sku: String,
    pub title: String,
    pub status: Status,
    pub stock: u64,
    pub approved_price_cents: Option<u64>,
    pub private_cost_cents: u64,
    pub private_notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicItem {
    pub sku: String,
    pub title: String,
    pub price_cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogError { DuplicateSku(String) }

#[derive(Debug, Clone)]
pub struct Catalog { records: Vec<Record> }

impl Catalog {
    pub fn new(records: Vec<Record>) -> Result<Self, CatalogError> {
        let mut seen = HashSet::new();
        for record in &records {
            if !seen.insert(record.sku.clone()) {
                return Err(CatalogError::DuplicateSku(record.sku.clone()));
            }
        }
        Ok(Self { records })
    }

    fn visible(record: &Record) -> Option<PublicItem> {
        if record.status != Status::Active || record.stock == 0 { return None; }
        let price_cents = record.approved_price_cents?;
        if price_cents == 0 { return None; }
        Some(PublicItem { sku: record.sku.clone(), title: record.title.clone(), price_cents })
    }

    pub fn list(&self) -> Vec<PublicItem> {
        self.records.iter().filter_map(Self::visible).collect()
    }

    pub fn lookup(&self, sku: &str) -> Option<PublicItem> {
        self.records.iter().find(|r| r.sku == sku).and_then(Self::visible)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(status: Status, stock: u64, price: Option<u64>) -> Record {
        Record { sku: "SKU-1".into(), title: "Widget".into(), status, stock,
                 approved_price_cents: price, private_cost_cents: 400,
                 private_notes: "internal".into() }
    }

    #[test]
    fn draft_is_hidden() {
        let c = Catalog::new(vec![record(Status::Draft, 5, Some(1000))]).unwrap();
        assert!(c.list().is_empty()); assert_eq!(c.lookup("SKU-1"), None);
    }

    #[test]
    fn held_is_hidden() {
        let c = Catalog::new(vec![record(Status::Held, 5, Some(1000))]).unwrap();
        assert!(c.list().is_empty()); assert_eq!(c.lookup("SKU-1"), None);
    }

    #[test]
    fn sold_is_hidden() {
        let c = Catalog::new(vec![record(Status::Sold, 5, Some(1000))]).unwrap();
        assert!(c.list().is_empty()); assert_eq!(c.lookup("SKU-1"), None);
    }

    #[test]
    fn none_approval_is_hidden() {
        let c = Catalog::new(vec![record(Status::Active, 5, None)]).unwrap();
        assert!(c.list().is_empty()); assert_eq!(c.lookup("SKU-1"), None);
    }

    #[test]
    fn zero_approval_is_hidden() {
        let c = Catalog::new(vec![record(Status::Active, 5, Some(0))]).unwrap();
        assert!(c.list().is_empty()); assert_eq!(c.lookup("SKU-1"), None);
    }

    #[test]
    fn zero_stock_is_hidden() {
        let c = Catalog::new(vec![record(Status::Active, 0, Some(1000))]).unwrap();
        assert!(c.list().is_empty()); assert_eq!(c.lookup("SKU-1"), None);
    }

    #[test]
    fn duplicate_sku_is_rejected() {
        let err = Catalog::new(vec![record(Status::Active, 1, Some(100)),
                                    record(Status::Active, 2, Some(200))]).unwrap_err();
        match err { CatalogError::DuplicateSku(sku) => assert_eq!(sku, "SKU-1") }
    }

    #[test]
    fn valid_record_projects_public_fields_only() {
        let mut input = record(Status::Active, 7, Some(1299));
        input.sku = "SKU-9".into(); input.title = "Desk Lamp".into();
        assert_eq!(input.private_cost_cents, 400);
        assert_eq!(input.private_notes, "internal");
        let expected = PublicItem { sku: "SKU-9".into(), title: "Desk Lamp".into(), price_cents: 1299 };
        let c = Catalog::new(vec![input]).unwrap();
        assert_eq!(c.list(), vec![expected.clone()]);
        assert_eq!(c.lookup("SKU-9"), Some(expected));
        assert_eq!(c.lookup("UNKNOWN"), None);
    }
}

use std::collections::BTreeMap;

pub const MAX_TITLE_LEN: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record { pub title: String, pub revision: u64 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    NotFound, MissingRevision,
    StaleRevision { expected: u64, actual: u64 },
    BlankTitle, TitleTooLong { max: usize }, RevisionOverflow,
    AlreadyExists,
}

#[derive(Debug, Default)]
pub struct IntakeFixture { records: BTreeMap<u64, Record> }

impl IntakeFixture {
    pub fn new() -> Self { Self::default() }
    pub fn insert_synthetic(&mut self, id: u64, title: &str) -> Result<u64, SaveError> {
        if title.trim().is_empty() { return Err(SaveError::BlankTitle); }
        if title.chars().count() > MAX_TITLE_LEN {
            return Err(SaveError::TitleTooLong { max: MAX_TITLE_LEN });
        }
        if self.records.contains_key(&id) { return Err(SaveError::AlreadyExists); }
        self.records.insert(id, Record { title: title.to_owned(), revision: 1 });
        Ok(1)
    }
    pub fn record(&self, id: u64) -> Option<&Record> { self.records.get(&id) }

    pub fn save(&mut self, id: u64, expected: Option<u64>, candidate: &str) -> Result<u64, SaveError> {
        if candidate.trim().is_empty() { return Err(SaveError::BlankTitle); }
        if candidate.chars().count() > MAX_TITLE_LEN {
            return Err(SaveError::TitleTooLong { max: MAX_TITLE_LEN });
        }
        let expected = expected.ok_or(SaveError::MissingRevision)?;
        let current = self.records.get(&id).ok_or(SaveError::NotFound)?;
        if expected != current.revision {
            return Err(SaveError::StaleRevision { expected, actual: current.revision });
        }
        let next = current.revision.checked_add(1).ok_or(SaveError::RevisionOverflow)?;
        let record = self.records.get_mut(&id).ok_or(SaveError::NotFound)?;
        record.title = candidate.to_owned();
        record.revision = next;
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> IntakeFixture {
        let mut fx = IntakeFixture::new();
        assert_eq!(fx.insert_synthetic(7, "Initial synthetic title"), Ok(1));
        fx
    }
    fn title(fx: &IntakeFixture) -> &str { &fx.record(7).unwrap().title }

    #[test]
    fn successful_write_updates_title_and_revision() {
        let mut fx = fixture();
        assert_eq!(fx.save(7, Some(1), "Updated synthetic title"), Ok(2));
        assert_eq!(fx.record(7), Some(&Record { title: "Updated synthetic title".into(), revision: 2 }));
    }
    #[test]
    fn same_revision_attempted_twice_second_is_stale() {
        let mut fx = fixture();
        assert_eq!(fx.save(7, Some(1), "First candidate"), Ok(2));
        assert_eq!(fx.save(7, Some(1), "Second candidate"),
            Err(SaveError::StaleRevision { expected: 1, actual: 2 }));
        assert_eq!(title(&fx), "First candidate");
        assert_eq!(fx.record(7).unwrap().revision, 2);
    }
    #[test]
    fn blank_title_is_rejected_without_mutation() {
        let mut fx = fixture();
        assert_eq!(fx.save(7, Some(1), " \t\n "), Err(SaveError::BlankTitle));
        assert_eq!(fx.record(7).unwrap().revision, 1);
        assert_eq!(title(&fx), "Initial synthetic title");
    }
    #[test]
    fn oversized_title_is_rejected_without_mutation() {
        let mut fx = fixture();
        let oversized = "x".repeat(MAX_TITLE_LEN + 1);
        assert_eq!(fx.save(7, Some(1), &oversized),
            Err(SaveError::TitleTooLong { max: MAX_TITLE_LEN }));
        assert_eq!(fx.record(7).unwrap().revision, 1);
        assert_eq!(title(&fx), "Initial synthetic title");
    }
    #[test]
    fn missing_revision_is_rejected_without_mutation() {
        let mut fx = fixture();
        assert_eq!(fx.save(7, None, "No revision"), Err(SaveError::MissingRevision));
        assert_eq!(fx.record(7).unwrap().revision, 1);
        assert_eq!(title(&fx), "Initial synthetic title");
    }
    #[test]
    fn stale_revision_is_rejected_without_mutation() {
        let mut fx = fixture();
        assert_eq!(fx.save(7, Some(0), "Stale"), Err(SaveError::StaleRevision { expected: 0, actual: 1 }));
        assert_eq!(fx.record(7).unwrap().revision, 1);
        assert_eq!(title(&fx), "Initial synthetic title");
    }
    #[test]
    fn revision_increment_overflow_is_rejected_without_mutation() {
        let mut fx = fixture();
        fx.records.insert(7, Record { title: "At max".into(), revision: u64::MAX });
        assert_eq!(fx.save(7, Some(u64::MAX), "Overflow"), Err(SaveError::RevisionOverflow));
        assert_eq!(fx.record(7), Some(&Record { title: "At max".into(), revision: u64::MAX }));
    }
    #[test]
    fn no_partial_update_on_failed_validation_or_stale() {
        let mut fx = fixture();
        assert!(fx.save(7, Some(1), " ").is_err());
        assert!(fx.save(7, Some(99), "Stale").is_err());
        assert!(fx.save(7, Some(1), &"y".repeat(MAX_TITLE_LEN + 1)).is_err());
        assert_eq!(fx.record(7), Some(&Record { title: "Initial synthetic title".into(), revision: 1 }));
    }
    #[test]
    fn duplicate_insert_after_save_preserves_title_and_revision() {
        let mut fx = fixture();
        assert_eq!(fx.save(7, Some(1), "Saved title"), Ok(2));
        assert_eq!(fx.insert_synthetic(7, "Overwriting title"), Err(SaveError::AlreadyExists));
        assert_eq!(fx.record(7), Some(&Record { title: "Saved title".into(), revision: 2 }));
    }
    #[test]
    fn duplicate_insert_on_initial_record_is_rejected_without_mutation() {
        let mut fx = fixture();
        assert_eq!(fx.insert_synthetic(7, "Another title"), Err(SaveError::AlreadyExists));
        assert_eq!(fx.record(7), Some(&Record { title: "Initial synthetic title".into(), revision: 1 }));
    }
    #[test]
    fn invalid_new_record_title_is_rejected_without_insertion() {
        let mut fx = IntakeFixture::new();
        assert_eq!(fx.insert_synthetic(9, " \t\n "), Err(SaveError::BlankTitle));
        assert_eq!(fx.record(9), None);
        let oversized = "x".repeat(MAX_TITLE_LEN + 1);
        assert_eq!(fx.insert_synthetic(9, &oversized),
            Err(SaveError::TitleTooLong { max: MAX_TITLE_LEN }));
        assert_eq!(fx.record(9), None);
    }
    #[test]
    fn distinct_new_record_can_be_inserted() {
        let mut fx = fixture();
        assert_eq!(fx.insert_synthetic(8, "Second synthetic title"), Ok(1));
        assert_eq!(fx.record(8), Some(&Record { title: "Second synthetic title".into(), revision: 1 }));
        assert_eq!(fx.record(7), Some(&Record { title: "Initial synthetic title".into(), revision: 1 }));
    }
}

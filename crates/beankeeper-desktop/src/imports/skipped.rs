//! Rows an import skipped because they look like a transaction in the books.

use std::fmt::Write as _;

use beankeeper::types::DebitOrCredit;
use beankeeper_cli::db::ids::TransactionId;
use serde::Deserialize;

/// Rows named in the text. The structured result lists every one.
const NAMED: usize = 20;

#[derive(Default, Deserialize)]
#[serde(transparent)]
pub(super) struct SkippedRows(Vec<SkippedRow>);

#[derive(Deserialize)]
struct SkippedRow {
    date: String,
    description: String,
    amount_display: String,
    currency: String,
    #[serde(default)]
    direction: Option<DebitOrCredit>,
    transaction_id: TransactionId,
    #[serde(default)]
    import_key: Option<String>,
}

impl SkippedRows {
    /// Name each row to check. `option` is the caller's way to confirm a key.
    pub(super) fn message(&self, option: &str) -> Option<String> {
        let Self(rows) = self;
        if rows.is_empty() {
            return None;
        }
        let mut message = format!(
            "{} of the skipped rows may be separate purchases. Each has the date, description and \
             amount of a transaction already in the books, and no bank reference:",
            rows.len()
        );
        for row in rows.iter().take(NAMED) {
            let sign = if row.direction == Some(DebitOrCredit::Credit) {
                "-"
            } else {
                ""
            };
            let _ = write!(
                message,
                "\n- {} \"{}\" {sign}{} {}, like transaction {}",
                row.date, row.description, row.amount_display, row.currency, row.transaction_id
            );
            if let Some(key) = &row.import_key {
                let _ = write!(message, ", key {key}");
            }
        }
        if let Some(more) = rows.len().checked_sub(NAMED).filter(|more| *more > 0) {
            let _ = write!(message, "\n- {more} more in skipped_rows");
        }
        let _ = write!(
            message,
            "\nTo record a separate purchase, import the statement again with a new reference and \
             its key in {option}."
        );
        Some(message)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::SkippedRows;

    fn rows(count: usize) -> Result<SkippedRows, serde_json::Error> {
        let row = json!({
            "date":"2026-02-27", "description":"Coffee", "amount":450, "amount_display":"4.50",
            "currency":"USD", "direction":"credit", "transaction_id":12,
            "import_key":"238702dcb6b6c3fb:2"
        });
        serde_json::from_value(Value::Array(vec![row; count]))
    }

    #[test]
    fn a_skipped_row_names_its_match_and_key() -> Result<(), serde_json::Error> {
        assert!(rows(0)?.message("import_skipped").is_none());
        let message = rows(1)?.message("import_skipped").unwrap_or_default();
        assert!(
            message.contains(
                "\n- 2026-02-27 \"Coffee\" -4.50 USD, like transaction 12, key 238702dcb6b6c3fb:2\n"
            ),
            "{message}"
        );
        assert!(message.ends_with("its key in import_skipped."), "{message}");
        Ok(())
    }

    #[test]
    fn a_full_overlap_keeps_the_text_short() -> Result<(), serde_json::Error> {
        let message = rows(500)?.message("--import-skipped").unwrap_or_default();
        assert!(message.starts_with("500 of the skipped rows"), "{message}");
        assert_eq!(message.matches("Coffee").count(), 20);
        assert!(message.contains("480 more in skipped_rows"), "{message}");
        Ok(())
    }
}

//! Per-view filter sets shared by the CLI, MCP and saved URLs.

use std::str::FromStr;

use super::{
    LinkError, LinkFlag, REPORTS, REVIEW_PREFIX, RawLinkFlags, ReportKind, TRANSACTION_PREFIX,
    encode_path, fields,
    values::{
        AccountCode, AccountSelection, BudgetWindow, Clearance, Currency, Date, DecimalAmount,
        IncludeReversed, LinkCompany, MinorAmount, Offset, ProposalId, Threshold, TransactionId,
        Year,
    },
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::Error};

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(transparent)]
pub(crate) struct Validated<T>(T);

pub(crate) trait Validate {
    fn validate(&self) -> Result<(), LinkError>;
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Validated<T>
where
    Self: TryFrom<T, Error = LinkError>,
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::try_from(T::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

// Every default below is the valid, unfiltered view. Detail IDs have no default.
impl<T: Default + Validate> Default for Validated<T> {
    fn default() -> Self {
        Self(T::default())
    }
}

macro_rules! validated_filter {
    ($name:ident) => {
        impl TryFrom<$name> for Validated<$name> {
            type Error = LinkError;

            fn try_from(value: $name) -> Result<Self, Self::Error> {
                value.validate()?;
                Ok(Self(value))
            }
        }
    };
}

macro_rules! filter_set {
    ($name:ident { $($(#[$doc:meta])* $field:ident: $ty:ty),* $(,)? }) => {
        #[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub(crate) struct $name { $( $(#[$doc])* $field: Option<$ty>, )* }

        validated_filter!($name);

        impl TryFrom<&mut RawLinkFlags> for Validated<$name> {
            type Error = LinkError;

            fn try_from(flags: &mut RawLinkFlags) -> Result<Self, Self::Error> {
                let RawLinkFlags { $($field,)* .. } = flags;
                Self::try_from($name { $($field: LinkFlag::take($field)?,)* })
            }
        }
    };
}

filter_set!(Empty {});
filter_set!(BookFilter {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany
});
filter_set!(Dashboard {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency
});
filter_set!(Summary {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// First date of the period to show, inclusive, as YYYY-MM-DD. It must not be after `to`.
    from: Date,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// First date of a comparison period as YYYY-MM-DD. Send it together with `compare_to`, or omit
    /// both for no comparison.
    compare_from: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date,
    /// Account code, or a list of codes, to count as cash. Defaults to the accounts classified as
    /// cash or cash equivalents.
    cash_account: AccountSelection,
    /// Account code, or a list of codes, to count as receivables. Defaults to accounts named
    /// receivable.
    receivable_account: AccountSelection,
    /// Account code, or a list of codes, to count as payables. Defaults to accounts named payable.
    payable_account: AccountSelection,
});
filter_set!(Transactions {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// Account code to show, as listed by `account_list`.
    account: AccountCode,
    /// Tax category to match exactly on an entry, such as `sched-c:24b`.
    category: String,
    /// Payee to match exactly against the `payee` annotation of a transaction.
    payee: String,
    /// First date of the period to show, inclusive, as YYYY-MM-DD. It must not be after `to`.
    from: Date,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// First date of a comparison period as YYYY-MM-DD. Send it together with `compare_to`, or omit
    /// both for no comparison.
    compare_from: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date,
    /// Show transactions with an entry of at least this amount, as a nonnegative integer in minor
    /// units of `currency`, such as 2500 for 25.00 USD.
    min_amount: MinorAmount,
    /// Show transactions with an entry of at most this amount, as a nonnegative integer in minor
    /// units of `currency`. It must not be below `min_amount`.
    max_amount: MinorAmount,
    /// Text to find in a transaction's description or reference, ignoring case.
    search: String,
    /// Clearing state of the entries to show: `uncleared`, `cleared` or `reconciled`.
    status: Clearance,
    /// Number of register rows to skip, for paging. Defaults to 0.
    offset: Offset,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// Set true to also show reversed and cancelled transaction pairs. Defaults to false.
    include_reversed: IncludeReversed,
});
filter_set!(Catalog {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency
});
filter_set!(Period {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// First date of the period to show, inclusive, as YYYY-MM-DD. It must not be after `to`.
    from: Date,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// First date of a comparison period as YYYY-MM-DD. Send it together with `compare_to`, or omit
    /// both for no comparison.
    compare_from: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date,
});
filter_set!(Balance {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date
});
filter_set!(CashFlowFilters {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// First date of the period to show, inclusive, as YYYY-MM-DD. It must not be after `to`.
    from: Date,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// First date of a comparison period as YYYY-MM-DD. Send it together with `compare_to`, or omit
    /// both for no comparison.
    compare_from: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date,
    /// Account code, or a list of codes, to count as cash. Defaults to the accounts classified as
    /// cash or cash equivalents.
    cash_account: AccountSelection,
});
filter_set!(Trend {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// First date of the period to show, inclusive, as YYYY-MM-DD. It must not be after `to`.
    from: Date,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// First date of a comparison period as YYYY-MM-DD. Send it together with `compare_to`, or omit
    /// both for no comparison.
    compare_from: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date,
    /// Width of each trend column: `month` (the default), `quarter` or `year`.
    period: TrendPeriod,
    /// Trend to show: `spending` (the default), net expense activity by expense account, or
    /// `net-worth`, assets minus liabilities at each period end.
    metric: TrendMetric,
});
filter_set!(Budget {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// First date of the period to show, inclusive, as YYYY-MM-DD. It must not be after `to`.
    from: Date,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// First date of a comparison period as YYYY-MM-DD. Send it together with `compare_to`, or omit
    /// both for no comparison.
    compare_from: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date,
    /// Budget year as four digits, such as 2026. Use it instead of `from` and `to`, which must
    /// otherwise cover whole months of one year.
    year: Year,
});
filter_set!(Vendor {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// First date of the period to show, inclusive, as YYYY-MM-DD. It must not be after `to`.
    from: Date,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// First date of a comparison period as YYYY-MM-DD. Send it together with `compare_to`, or omit
    /// both for no comparison.
    compare_from: Date,
    /// Last date of a comparison period as YYYY-MM-DD, on or after `compare_from`.
    compare_to: Date,
    /// Smallest total paid to a vendor that the 1099 view lists, as a decimal in major units of
    /// `currency`, such as 600.00.
    threshold: Threshold,
});
filter_set!(Reconciliation {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: LinkCompany,
    /// ISO 4217 currency code of the amounts to show, such as USD. Required when the book holds
    /// more than one currency; otherwise it defaults to the book's only currency.
    currency: Currency,
    /// Account code to show, as listed by `account_list`.
    account: AccountCode,
    /// Last date of the period to show, inclusive, as YYYY-MM-DD.
    to: Date,
    /// Reconciliation to show: `bank` (the default) checks clearings against a statement;
    /// `settlement` matches payments to the charges they settle.
    mode: ReconciliationMode,
    /// Statement ID stored on clearings by `txn_clear`. Only clearings made for it count in the
    /// cleared and reconciled balances; outstanding items still reflect all clearings.
    statement: String,
    /// Ending balance on the statement as a decimal in major units of `currency`, to show the
    /// difference from the cleared balance.
    statement_balance: DecimalAmount,
    /// Metadata key holding a settlement's link to its charge, in `settlement` mode only. Defaults
    /// to `applies_to`.
    link_key: String,
});

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Transaction {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: Option<LinkCompany>,
    /// Transaction ID to open, as returned by `txn_post` or listed by `txn_list`.
    #[serde(rename = "transaction_id")]
    id: TransactionId,
    /// Number of audit history rows of this transaction to skip, for paging. Defaults to 0.
    offset: Option<Offset>,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReviewDetail {
    /// Slug of the book to show, as listed by `company_list`. Omit for a link without a book
    /// filter.
    company: Option<LinkCompany>,
    /// Ledger proposal ID or document review ID to open in the review queue, as listed by
    /// `txn_proposals` or `document_proposals`.
    proposal_id: ProposalId,
}

validated_filter!(Transaction);
validated_filter!(ReviewDetail);

impl TryFrom<&mut RawLinkFlags> for Validated<Transaction> {
    type Error = LinkError;

    fn try_from(flags: &mut RawLinkFlags) -> Result<Self, Self::Error> {
        Self::try_from(Transaction {
            company: LinkFlag::take(&mut flags.company)?,
            id: LinkFlag::take(&mut flags.transaction_id)?.ok_or(LinkError::INVALID_FILTERS)?,
            offset: LinkFlag::take(&mut flags.offset)?,
        })
    }
}

impl TryFrom<&mut RawLinkFlags> for Validated<ReviewDetail> {
    type Error = LinkError;

    fn try_from(flags: &mut RawLinkFlags) -> Result<Self, Self::Error> {
        Self::try_from(ReviewDetail {
            company: LinkFlag::take(&mut flags.company)?,
            proposal_id: LinkFlag::take(&mut flags.proposal_id)?
                .ok_or(LinkError::INVALID_FILTERS)?,
        })
    }
}

impl Validated<Transaction> {
    pub(super) fn route(&self) -> String {
        format!("{TRANSACTION_PREFIX}{}", self.0.id)
    }
}
impl Validated<ReviewDetail> {
    pub(super) fn route(&self) -> String {
        format!("{REVIEW_PREFIX}{}", self.0.proposal_id)
    }
}

macro_rules! filter_choices {
    ($name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
        #[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
        pub(super) enum $name {
            $(#[serde(rename = $wire)] $variant,)+
        }

        impl FromStr for $name {
            type Err = LinkError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    $($wire => Ok(Self::$variant),)+
                    _ => Err(LinkError::INVALID_FILTERS),
                }
            }
        }
    };
}

filter_choices!(TrendPeriod {
    Month => "month",
    Quarter => "quarter",
    Year => "year",
});
filter_choices!(TrendMetric {
    Spending => "spending",
    NetWorth => "net-worth",
});
filter_choices!(ReconciliationMode {
    Bank => "bank",
    Settlement => "settlement",
});

fn chronological(from: Option<Date>, to: Option<Date>) -> Result<(), LinkError> {
    if matches!((from, to), (Some(from), Some(to)) if from.date() > to.date()) {
        return Err(LinkError("The start date must not be after the end date."));
    }
    Ok(())
}
fn comparison(from: Option<Date>, to: Option<Date>) -> Result<(), LinkError> {
    match (from, to) {
        (None, None) => Ok(()),
        (Some(_), Some(_)) => chronological(from, to),
        _ => Err(LinkError(
            "Comparison requires compare_from and compare_to in chronological order.",
        )),
    }
}
macro_rules! no_relations {
    ($($name:ident),*) => { $( impl Validate for $name {
        fn validate(&self) -> Result<(), LinkError> { Ok(()) }
    } )* };
}
no_relations!(
    Empty,
    BookFilter,
    Dashboard,
    Catalog,
    Balance,
    Transaction,
    ReviewDetail
);
macro_rules! period_relations {
    ($($name:ident),*) => { $( impl Validate for $name {
        fn validate(&self) -> Result<(), LinkError> {
            chronological(self.from, self.to)?;
            comparison(self.compare_from, self.compare_to)
        }
    } )* };
}
period_relations!(Period, CashFlowFilters, Trend, Summary);
impl Validate for Transactions {
    fn validate(&self) -> Result<(), LinkError> {
        chronological(self.from, self.to)?;
        comparison(self.compare_from, self.compare_to)?;
        if matches!((&self.min_amount, &self.max_amount), (Some(min), Some(max)) if min > max) {
            return Err(LinkError("Minimum amount must not exceed maximum amount."));
        }
        Ok(())
    }
}
impl Validate for Budget {
    fn validate(&self) -> Result<(), LinkError> {
        BudgetWindow::new(self.from, self.to, self.year.as_ref())?;
        comparison(self.compare_from, self.compare_to)?;
        BudgetWindow::new(self.compare_from, self.compare_to, None)?;
        Ok(())
    }
}
impl Validate for Vendor {
    fn validate(&self) -> Result<(), LinkError> {
        chronological(self.from, self.to)?;
        comparison(self.compare_from, self.compare_to)?;
        if let (Some(amount), Some(currency)) = (&self.threshold, &self.currency) {
            amount.validate_currency(currency)?;
        }
        Ok(())
    }
}
impl Validate for Reconciliation {
    fn validate(&self) -> Result<(), LinkError> {
        if let (Some(amount), Some(currency)) = (&self.statement_balance, &self.currency) {
            amount.validate_currency(currency)?;
        }
        Ok(())
    }
}

/// Compatibility spelling: reports + `report_kind` has the same typed alternatives
/// as direct report view IDs. A catalog has no report-specific filters.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(untagged)]
pub(crate) enum ReportSelector {
    Catalog(Validated<Catalog>),
    Selected(ReportAddress),
}
impl Default for ReportSelector {
    fn default() -> Self {
        Self::Catalog(Validated::default())
    }
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "report_kind", rename_all = "kebab-case")]
pub(crate) enum ReportAddress {
    IncomeStatement(Validated<Period>),
    BalanceSheet(Validated<Balance>),
    CashFlow(Validated<CashFlowFilters>),
    Trend(Validated<Trend>),
    BudgetVariance(Validated<Budget>),
    ScheduleC(Validated<Period>),
    #[serde(rename = "1099")]
    Vendor1099(Validated<Vendor>),
    Reconciliation(Validated<Reconciliation>),
}

impl TryFrom<&mut RawLinkFlags> for ReportSelector {
    type Error = LinkError;

    fn try_from(flags: &mut RawLinkFlags) -> Result<Self, Self::Error> {
        let Some(kind) = LinkFlag::take(&mut flags.report_kind)? else {
            return Ok(Self::Catalog(flags.try_into()?));
        };
        Ok(Self::Selected(match kind {
            ReportKind::Income => ReportAddress::IncomeStatement(flags.try_into()?),
            ReportKind::Balance => ReportAddress::BalanceSheet(flags.try_into()?),
            ReportKind::Cash => ReportAddress::CashFlow(flags.try_into()?),
            ReportKind::Trend => ReportAddress::Trend(flags.try_into()?),
            ReportKind::Budget => ReportAddress::BudgetVariance(flags.try_into()?),
            ReportKind::Schedule => ReportAddress::ScheduleC(flags.try_into()?),
            ReportKind::Vendor => ReportAddress::Vendor1099(flags.try_into()?),
            ReportKind::Reconciliation => ReportAddress::Reconciliation(flags.try_into()?),
        }))
    }
}

impl ReportSelector {
    pub(super) fn path(&self) -> Result<String, &'static str> {
        let (route, fields) = match self {
            Self::Catalog(state) => (REPORTS, fields(state)?),
            Self::Selected(report) => match report {
                ReportAddress::IncomeStatement(state) => {
                    (ReportKind::Income.path(), fields(state)?)
                }
                ReportAddress::BalanceSheet(state) => (ReportKind::Balance.path(), fields(state)?),
                ReportAddress::CashFlow(state) => (ReportKind::Cash.path(), fields(state)?),
                ReportAddress::Trend(state) => (ReportKind::Trend.path(), fields(state)?),
                ReportAddress::BudgetVariance(state) => (ReportKind::Budget.path(), fields(state)?),
                ReportAddress::ScheduleC(state) => (ReportKind::Schedule.path(), fields(state)?),
                ReportAddress::Vendor1099(state) => (ReportKind::Vendor.path(), fields(state)?),
                ReportAddress::Reconciliation(state) => {
                    (ReportKind::Reconciliation.path(), fields(state)?)
                }
            },
        };
        encode_path(route.into(), &fields)
    }
}

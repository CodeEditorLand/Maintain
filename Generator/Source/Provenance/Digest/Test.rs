//! # Provenance::Digest::Test: provenance Digest unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Temp::Fn` builds a temporary provenance-store scratch
//!   root and `Row::Fn` builds one StateAuthority derived-row fixture.
//! - The tests pin the derived-section round-trip/restore negative controls,
//!   the canonical derived-row codec refusal cases, session freshness and row
//!   parity with the canonical digest functions, cache-location exclusions and
//!   declared-input ordering/digest agreement.
//!
//! ## Limits
//!
//! - Tests use temporary directories under the system temp directory only and
//!   write no repository artifact.

mod Temp;

mod Row;

mod SectionBytesRoundTripRestoresDerivedKindAndRejectsInvalidBytes;

mod DecodeRefusesAmbiguousMultiShapeColumnsAndNonCanonicalText;

mod SessionFreshnessMatchesCanonicalFreshnessForUnchangedChangedAndRemovedRows;

mod SessionRowsMatchCanonicalInputAndOutputRows;

mod CacheLocationExcludesEveryLayoutFamilyPrefixAndOverride;

mod InputsPreservesDeclaredOrderAndMatchesInputRows;

//! # Test::Provenance::Coverage: certificate coverage classification, policy and finding kind cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `CertificateCoveredRowCountsAsCertificateCovered`,
//!   `CheckReportsTypedCoverageAndCertificateKinds`,
//!   `CoverageClassifiesCertificateGateAndDirectiveRows`,
//!   `CoverageRequiresExplicitCertificatePolicy`,
//!   `GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild`,
//!   `LedgerRowsAreCertificateOrGateCovered`, `ProblemCodesMapToTypedFindingKinds`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Coverage/CertificateCoveredRowCountsAsCertificateCovered.rs"]
pub mod CertificateCoveredRowCountsAsCertificateCovered;

#[path = "Coverage/CheckReportsTypedCoverageAndCertificateKinds.rs"]
pub mod CheckReportsTypedCoverageAndCertificateKinds;

#[path = "Coverage/CoverageClassifiesCertificateGateAndDirectiveRows.rs"]
pub mod CoverageClassifiesCertificateGateAndDirectiveRows;

#[path = "Coverage/CoverageRequiresExplicitCertificatePolicy.rs"]
pub mod CoverageRequiresExplicitCertificatePolicy;

#[path = "Coverage/GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild.rs"]
pub mod GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild;

#[path = "Coverage/LedgerRowsAreCertificateOrGateCovered.rs"]
pub mod LedgerRowsAreCertificateOrGateCovered;

#[path = "Coverage/ProblemCodesMapToTypedFindingKinds.rs"]
pub mod ProblemCodesMapToTypedFindingKinds;

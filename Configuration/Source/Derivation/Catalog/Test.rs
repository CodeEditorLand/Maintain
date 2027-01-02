//! # Derivation::Catalog::Test: catalog stage-cache unit tests and fixtures
//!
//! ## Contract
//!
//! - One leaf per test and per shared fixture; bodies, assertions and negative controls are preserved from the former inline test module.
//! - Fixtures cover zero-artifact, drift, opaque, conditional and file-artifact domains; helpers install the stage sink, read markers and build identities.
//!
//! ## Limits
//!
//! - Test-only; not compiled in non-test builds; writes only under the OS temp directory.

mod Stage_Lock;

mod Captured;

mod Capture;

mod Capture_Guard;

mod Captured_Stage;

mod Zero;

mod Drift;

mod Opaque;

mod Conditional;

mod Identity_For;

mod Read_Marker;

mod Temp;

mod File_Artifact;

mod File_Artifact_Marker_Output;

mod File_Artifact_Probe;

mod ZeroArtifactEmitRecordsVerifiedIdentityAndHitsWhenUnchanged;

mod ZeroArtifactOutputDriftWithSameKeyMissesAndHeals;

mod ZeroArtifactWithoutOutputIdentityStaysUncached;

mod PoisonedIdentityMarkerCannotHitAndEmitHealsIt;

mod ConditionalArtifactsCannotBeHiddenByIdentityOnlyMarker;

mod CheckZeroArtifactUsesVerifiedIdentityAndNeverWritesMarkers;

mod FileArtifactEmitCachesColdWarmAndExplainsChanges;

mod FileArtifactCheckUsesCacheWithoutWritingMarkers;

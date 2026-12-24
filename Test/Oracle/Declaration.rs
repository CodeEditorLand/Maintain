//! # Test::Oracle::Declaration: Declaration cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ClassMembersIncludeConstructorStaticAndProperty`, `EnumMembersCarryTheirInitialisers`, `EveryTopLevelDeclarationKindIsReported`, `ExternalHeritageIsNamedNotDescribed`, `ProxyBindingCarriesItsContextAndShape`, `SameFileBaseMembersArriveMarkedInherited`, `TypeAliasRecordsItsTarget`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ClassMembersIncludeConstructorStaticAndProperty;

pub mod EnumMembersCarryTheirInitialisers;

pub mod EveryTopLevelDeclarationKindIsReported;

pub mod ExternalHeritageIsNamedNotDescribed;

pub mod ProxyBindingCarriesItsContextAndShape;

pub mod SameFileBaseMembersArriveMarkedInherited;

pub mod TypeAliasRecordsItsTarget;

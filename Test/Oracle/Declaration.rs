//! # Test::Oracle::Declaration: Declaration cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `ClassMembersIncludeConstructorStaticAndProperty`,
//!   `EnumMembersCarryTheirInitialisers`,
//!   `EveryTopLevelDeclarationKindIsReported`,
//!   `ExternalHeritageIsNamedNotDescribed`,
//!   `ProxyBindingCarriesItsContextAndShape`,
//!   `SameFileBaseMembersArriveMarkedInherited`, `TypeAliasRecordsItsTarget`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Declaration/ClassMembersIncludeConstructorStaticAndProperty.rs"]
pub mod ClassMembersIncludeConstructorStaticAndProperty;

#[path = "Declaration/EnumMembersCarryTheirInitialisers.rs"]
pub mod EnumMembersCarryTheirInitialisers;

#[path = "Declaration/EveryTopLevelDeclarationKindIsReported.rs"]
pub mod EveryTopLevelDeclarationKindIsReported;

#[path = "Declaration/ExternalHeritageIsNamedNotDescribed.rs"]
pub mod ExternalHeritageIsNamedNotDescribed;

#[path = "Declaration/ProxyBindingCarriesItsContextAndShape.rs"]
pub mod ProxyBindingCarriesItsContextAndShape;

#[path = "Declaration/SameFileBaseMembersArriveMarkedInherited.rs"]
pub mod SameFileBaseMembersArriveMarkedInherited;

#[path = "Declaration/TypeAliasRecordsItsTarget.rs"]
pub mod TypeAliasRecordsItsTarget;

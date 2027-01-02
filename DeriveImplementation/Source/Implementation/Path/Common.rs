//! # DeriveImplementation::Implementation::Path::Common: the Common source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel`, `CommonDTO`, `SkyEvent`,
//!   `SkyChannels`, `StoreVocabulary`, `StoreVocabularyDirectory`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Common/Channel.rs"]
pub mod Channel;

#[path = "Common/CommonDTO.rs"]
pub mod CommonDTO;

#[path = "Common/SkyEvent.rs"]
pub mod SkyEvent;

#[path = "Common/SkyChannels.rs"]
pub mod SkyChannels;

#[path = "Common/StoreVocabulary.rs"]
pub mod StoreVocabulary;

#[path = "Common/StoreVocabularyDirectory.rs"]
pub mod StoreVocabularyDirectory;

//! # Build::Resolution::Text: the two product-name transforms
//!
//! ## Contract
//!
//! - Declares the two name transforms: `Pascal` (delimiter-separated text to
//!   PascalCase) and `Word` (PascalCase to lowercase words).
//! - `MUST` `Pascal` and `Word` are the only transforms and agree on the
//!   product-name boundary.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   transforms.
//!
//! Schema index: `Text` declares the two name transforms.

pub mod Pascal;

pub mod Word;

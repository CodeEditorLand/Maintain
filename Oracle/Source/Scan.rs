//! # Oracle::Scan: scan a source's modules into a corpus
//!
//! ## Contract
//!
//! - `Corpus::ScanCorpus`, `Skip::ScanSkip`, `Proxy::ScanProxy`, `Import::ScanImport` and
//!   `Tree::Fn`: the corpus report, the skipped files, the proxy/import rows
//!   and the scan entry.
//!
//! ## Limits
//!
//! - One category router of `Oracle`; each leaf owns one item.

pub mod Corpus;

pub mod Import;

pub mod Proxy;

pub mod Skip;

pub mod Tree;

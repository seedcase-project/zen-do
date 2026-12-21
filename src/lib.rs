//! Manage [Zenodo](https://zenodo.org/) deposits from the command line or Rust.
//!
//! zen-do reads deposit metadata from `.zenodo.toml` so you can version it
//! alongside the files you publish. This crate provides the library behind
//! the `zen-do` command-line tool.
//!
//! ## Example: Sync `CITATION.cff`
//!
//! Run this from a project directory with a valid `.zenodo.toml` to update
//! `CITATION.cff` without contacting Zenodo.
//!
//! ```no_run
//! use std::path::Path;
//! use zen_do::metadata::read_metadata;
//! use zen_do::sync::{CitationCff, sync_format};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let project = Path::new(".");
//! let metadata = read_metadata(&project.join(".zenodo.toml"))?;
//! sync_format::<CitationCff>(&metadata, project)?;
//! # Ok(())
//! # }
//! ```
//!
//! To work with a deposit on Zenodo or its sandbox, use
//! [`session::create_session`]. For command-line workflows, see the
//! [user guide](https://zen-do.seedcase-project.org/docs/guide).

pub mod cli;
pub mod deposit;
pub mod get_token;
pub mod metadata;
pub mod session;
pub mod sync;

#[cfg(test)]
mod test_utils;

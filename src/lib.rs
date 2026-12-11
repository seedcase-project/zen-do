// `lib.rs` is the file to indicate that this is a library crate. A library
// crate is a collection of Rust code that can be used by other Rust programs.

pub mod cli;
pub mod deposit;
pub mod get_token;
pub mod metadata;
pub mod session;
pub mod sync;

#[cfg(test)]
mod test_utils;

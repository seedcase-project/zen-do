use clap::Args;
use std::io::{self, Write};
use std::path::PathBuf;

pub mod discard;
pub mod init;
pub mod list;
pub mod publish;
pub mod set_version;
pub mod sync;
pub mod update;

/// Message shown after discarding changes to a published record.
pub const DISCARDED_DRAFT_CHANGES: &str =
    "Discarded draft changes. The published record is unchanged.";

#[derive(Args, Debug)]
pub struct DraftArg {
    /// Whether to save the deposit as a draft without publishing it.
    #[arg(long, short, default_value_t = false)]
    pub draft: bool,
}

#[derive(Args, Debug)]
pub struct YesArg {
    /// Publish without prompting, unless `--draft` is set.
    #[arg(long)]
    pub yes: bool,
}

#[derive(Args, Debug)]
pub struct GetArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    #[command(flatten)]
    pub sandbox: SandboxArg,
}

#[derive(Args, Debug)]
pub struct SandboxArg {
    /// Whether to use the Zenodo sandbox environment (for testing).
    #[arg(long, short, default_value_t = false)]
    pub sandbox: bool,
}

#[derive(Args, Debug)]
pub struct MetadataPathArg {
    /// The path to `.zenodo.toml`.
    #[arg(default_value = ".zenodo.toml")]
    pub metadata_path: PathBuf,
}

/// Prompts the user to confirm publishing.
///
/// # Errors
///
/// Returns an error if flushing stdout or reading the reply fails.
pub fn confirm_publish(prompt: &str) -> io::Result<bool> {
    print!("{prompt} [y/N] ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    let answer = answer.trim();
    Ok(answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"))
}

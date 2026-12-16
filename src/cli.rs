use clap::Args;
use std::path::PathBuf;

pub mod discard;
pub mod init;
pub mod list;
pub mod publish;
pub mod set_version;
pub mod sync;

#[derive(Args, Debug)]
pub struct DraftArg {
    /// Whether to save the deposit as a draft without publishing it.
    #[arg(long, short, default_value_t = false)]
    pub draft: bool,
}

#[derive(Args, Debug)]
pub struct UpdateArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    #[command(flatten)]
    pub sandbox: SandboxArg,

    #[command(flatten)]
    pub draft: DraftArg,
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

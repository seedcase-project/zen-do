use crate::cli::{DraftArg, MetadataPathArg, SandboxArg};
use clap::Args;
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct PublishArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    // TODO: Also as NonEmpty (or NonEmptyVec from non_empty_vec?)
    /// The path(s) to the file(s) to upload.
    #[arg(long, short, required = true)]
    pub files: Vec<PathBuf>,

    #[command(flatten)]
    pub sandbox: SandboxArg,

    #[command(flatten)]
    pub draft: DraftArg,
}

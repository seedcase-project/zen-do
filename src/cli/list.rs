use crate::cli::SandboxArg;
use clap::Args;

#[derive(Args, Debug)]
pub struct ListArgs {
    #[command(flatten)]
    pub sandbox: SandboxArg,
}

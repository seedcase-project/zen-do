use crate::deposit::DepositState;
use crate::session::Session;
use clap::Args;
use std::error::Error;
use std::path::PathBuf;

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

#[derive(Args, Debug)]
pub struct DiscardArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    #[command(flatten)]
    pub sandbox: SandboxArg,
}

/// Discards the deposit in the session.
///
/// # Errors
///
/// Errors if the deposit is in an error state or if the discard request fails.
pub fn discard(mut session: Session) -> Result<String, Box<dyn Error>> {
    let Some(deposit_state) = session
        .deposit
        .as_ref()
        .map(|deposit| deposit.state.clone())
    else {
        return Ok(format!(
            "No deposit found with zen-do ID {}, nothing to discard.",
            session.zendo_id.as_ref().map_or("N/A", |id| id.as_str())
        ));
    };

    if deposit_state == DepositState::Error {
        return Err("Deposit is in an error state and cannot be discarded.".into());
    }

    if !session.is_draft() {
        return Ok("Deposit is not a draft and cannot be discarded.".into());
    }

    session.discard_deposit()?;

    let message = match deposit_state {
        DepositState::InProgress => {
            "Discarded draft changes. The published record is unchanged.".into()
        }
        DepositState::Unsubmitted => "Deleted unpublished draft.".into(),
        _ => format!("Discarded deposit with unexpected state {deposit_state:?}."),
    };
    Ok(message)
}

use crate::cli::{MetadataPathArg, SandboxArg};
use crate::session::Session;
use clap::Args;
use std::error::Error;

#[derive(Args, Debug)]
pub struct GetArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    #[command(flatten)]
    pub sandbox: SandboxArg,
}

/// Get a Zenodo deposit based on its zen-do ID
///
/// Uses the `zendo_id` in the TOML metadata file to find the matching deposit
/// in the user's Zenodo account, and prints it as JSON. Useful for
/// checking if a deposit already exists before updating or publishing it.
///
/// Only prints the fields kept in [`Deposit`].
/// Missing values are printed as `null` and empty lists as `[]`. `files` is
/// always empty for drafts, because Zenodo's search doesn't include them.
///
/// # Arguments
///
/// - `session`: The [`Session`] with details about connecting to Zenodo.
///
/// # Errors
///
/// Errors if the TOML metadata file or user's token can't be read, if the
/// request to Zenodo fails, or if there isn't exactly one matching deposit.
pub fn get(session: Session) -> Result<String, Box<dyn Error>> {
    let Some(deposit) = session.deposit else {
        let api = if session.url.as_str().contains("sandbox") {
            "Zenodo's sandbox environment"
        } else {
            "Zenodo"
        };
        return Err(format!(
            "Found no deposit on {api} with the zen-do ID '{}'.",
            session.zendo_id_as_str()
        )
        .into());
    };

    let serialised_deposit = serde_json::to_string_pretty(&deposit)?;

    Ok(serialised_deposit)
}

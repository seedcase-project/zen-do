use crate::{
    cli::{DraftArg, MetadataPathArg, SandboxArg, YesArg, get_deposit_page_url},
    deposit::DepositState,
    metadata::Metadata,
    session::Session,
};
use clap::Args;
use nonempty::NonEmpty;
use std::{error::Error, path::PathBuf};

#[derive(Args, Debug)]
pub struct PublishArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    /// The path(s) to the file(s) to upload.
    #[arg(long, short, required = true, num_args = 1..)]
    pub files: Vec<PathBuf>,

    #[command(flatten)]
    pub sandbox: SandboxArg,

    #[command(flatten)]
    pub draft: DraftArg,

    #[command(flatten)]
    pub yes: YesArg,
}

/// Creates a new deposit or updates the matching deposit if it exists.
///
/// If `args.draft.draft` is true, the deposit is left in a draft state and is
/// not published. If `args.draft.draft` is false and `args.yes.yes` is true,
/// the deposit is published.
///
/// # Errors
///
/// Errors if both `args.draft.draft` and `args.yes.yes` are false, if the
/// deposit is missing, unpublished, or in an error state, or if a Zenodo
/// request fails.
pub fn publish(
    mut session: Session,
    args: &PublishArgs,
    metadata: &Metadata,
) -> Result<String, Box<dyn Error>> {
    let draft = args.draft.draft;
    if !draft && !args.yes.yes {
        return Err("Confirm publication or use `--draft` to save without publishing.".into());
    }

    if let Some(deposit) = session.deposit.as_ref() {
        if deposit.state == DepositState::Error {
            return Err("The Zenodo deposit is in an error state and cannot be updated.".into());
        }
        if session.is_draft() {
            return Err(
                "Cannot publish a deposit in draft state. Discard the changes first.".into(),
            );
        }
        session.create_new_version()?.delete_files()?;
    } else {
        session.create_deposit(metadata)?;
    }

    let files =
        NonEmpty::from_vec(args.files.clone()).ok_or("At least one file must be provided.")?;
    session.add_files(&files)?.update_deposit(metadata)?;

    if !draft {
        session.publish_deposit()?;
    }

    let deposit = session
        .deposit
        .ok_or("Zenodo did not return the published deposit.")?;

    let url = get_deposit_page_url(deposit, args.sandbox.sandbox, draft);
    let target = if draft { "draft" } else { "record" };
    Ok(format!("Published {target}: {url}"))
}

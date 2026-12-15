use crate::get_token::get_token;
use crate::deposit::DepositState;
use crate::metadata::read_metadata;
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

#[derive(Args, Debug)]
pub struct GetArgs {
    #[command(flatten)]
    metadata_path: MetadataPathArg,

    #[command(flatten)]
    sandbox: SandboxArg,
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


/// Get a Zenodo deposit based on its zen-do ID
///
/// Uses the `zendo_id` in the TOML metadata file to find the matching deposit
/// in the user's Zenodo account, and prints it as JSON. Useful for
/// checking if a deposit already exists before updating or publishing it.
///
/// Only prints the fields kept in [`Deposit`](zen_do::deposit::Deposit).
/// Missing values are printed as `null` and empty lists as `[]`. `files` is
/// always empty for drafts, because Zenodo's search doesn't include them.
///
/// # Arguments
///
/// - `args`: The arguments given to the function. See [`GetArgs`].
///
/// # Errors
///
/// Errors if the TOML metadata file or user's token can't be read, if the
/// request to Zenodo fails, or if there isn't exactly one matching deposit.
pub fn get(args: &GetArgs) -> Result<String, Box<dyn Error>> {
    let zendo_id = read_metadata(&args.metadata_path.metadata_path)?.zendo_id;
    let sandbox = args.sandbox.sandbox;

    let token = get_token(sandbox)?;
    // Clone to be able to use zendo_id for error messages.
    let session = Session::new(sandbox, &token, Some(zendo_id.clone()))?;

    let Some(deposit) = session.deposit else {
        let api = if sandbox {
            "Zenodo's sandbox environment"
        } else {
            "Zenodo"
        };
        return Err(format!(
            "Found no deposit on {api} with the zen-do ID '{}'.",
            zendo_id.as_str()
        )
        .into());
    };

    let serialised_deposit = serde_json::to_string_pretty(&deposit)?;

    Ok(serialised_deposit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{create_test_deposit, create_test_session, mock_discard};
    use httpmock::MockServer;

    #[test]
    fn discard_deletes_draft_changes() {
        let server = MockServer::start();
        let session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::InProgress, true)),
        );
        let mock_discard = mock_discard(&server, None);

        let message = discard(session).unwrap();

        mock_discard.assert();
        assert!(message.contains("Discarded draft changes"));
    }

    #[test]
    fn discard_deletes_unpublished_draft() {
        let server = MockServer::start();
        let session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::Unsubmitted, false)),
        );
        let mock_discard = mock_discard(&server, None);

        let message = discard(session).unwrap();

        mock_discard.assert();
        assert!(message.contains("Deleted unpublished draft"));
    }

    #[test]
    fn discard_takes_no_action_if_deposit_not_found() {
        let server = MockServer::start();
        let session = create_test_session(&server, None);
        let mock_discard = mock_discard(&server, None);

        let message = discard(session).unwrap();

        mock_discard.assert_calls(0);
        assert_eq!(
            message,
            "No deposit found with zen-do ID test:test-project:test, nothing to discard."
        );
    }

    #[test]
    fn discard_takes_no_action_if_deposit_not_draft() {
        let server = MockServer::start();
        let session =
            create_test_session(&server, Some(create_test_deposit(DepositState::Done, true)));
        let mock_discard = mock_discard(&server, None);

        let message = discard(session).unwrap();

        mock_discard.assert_calls(0);
        assert_eq!(message, "Deposit is not a draft and cannot be discarded.");
    }

    #[test]
    fn discard_errors_if_deposit_in_error_state() {
        let server = MockServer::start();
        let session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::Error, false)),
        );
        let mock_discard = mock_discard(&server, None);

        let error = discard(session).unwrap_err();

        mock_discard.assert_calls(0);
        assert_eq!(
            error.to_string(),
            "Deposit is in an error state and cannot be discarded."
        );
    }

    #[test]
    fn discard_errors_if_request_fails() {
        let server = MockServer::start();
        let session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::Unsubmitted, false)),
        );
        let mock_discard = mock_discard(&server, Some(500));

        let error = discard(session).unwrap_err();

        mock_discard.assert();
        assert!(error.to_string().contains("500"));
    }
}

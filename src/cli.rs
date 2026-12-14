use crate::deposit::DepositState;
use crate::session::Session;
use clap::Args;
use std::error::Error;
use std::io::{self, Write};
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

/// Prompts on stderr and returns whether the user confirms publication.
///
/// # Errors
///
/// Returns an error if flushing stderr or reading the reply fails.
pub fn confirm_publish(prompt: &str) -> io::Result<bool> {
    eprint!("{prompt} [y/N] ");
    io::stderr().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    let answer = answer.trim();
    Ok(answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"))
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

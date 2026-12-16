use crate::deposit::{Deposit, DepositState};
use crate::metadata::Metadata;
use crate::session::{Session, zenodo_host};
use clap::Args;
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;

/// Message shown after discarding changes to a published record.
pub const DISCARDED_DRAFT_CHANGES: &str =
    "Discarded draft changes. The published record is unchanged.";
const DISCARD_DRAFT_WARNING: &str = "Declining will discard all pending draft changes.";
const UPDATE_REQUIRES_PUBLISHED_RECORD: &str =
    "The deposit must be published before its metadata can be updated.";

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

    /// Publish the update without prompting, unless `--draft` is set.
    #[arg(long)]
    pub yes: bool,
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
        DepositState::InProgress => DISCARDED_DRAFT_CHANGES.into(),
        DepositState::Unsubmitted => "Deleted unpublished draft.".into(),
        _ => format!("Discarded deposit with unexpected state {deposit_state:?}."),
    };
    Ok(message)
}

/// Replaces the metadata of the session's previously published deposit.
///
/// Saves the metadata to a draft before calling `confirm`. If `draft` is set,
/// returns the saved draft without prompting or publishing. Otherwise, `yes`
/// skips confirmation and publishes immediately. Declining discards all
/// pending draft changes and returns `None`; publishing returns the record.
///
/// # Errors
///
/// Errors if the deposit is missing, has never been published, or is in an
/// error state, or if a request to Zenodo or the confirmation fails.
pub fn update(
    mut session: Session,
    metadata: &Metadata,
    draft: bool,
    yes: bool,
    confirm: impl FnOnce(&str) -> io::Result<bool>,
) -> Result<Option<Deposit>, Box<dyn Error>> {
    let deposit = session.deposit.as_ref().ok_or_else(|| {
        format!(
            "No Zenodo deposit matches Zendo ID '{}'.",
            metadata.zendo_id.as_str()
        )
    })?;
    // Declining would delete a never-published draft, not just discard edits.
    if !deposit.submitted {
        return Err(UPDATE_REQUIRES_PUBLISHED_RECORD.into());
    }
    if matches!(deposit.state, DepositState::Error) {
        return Err("The Zenodo deposit is in an error state and cannot be updated.".into());
    }
    session.as_draft()?.update_deposit(metadata)?;

    let updated_draft = session
        .deposit
        .as_ref()
        .ok_or("Zenodo did not return the updated draft.")?;
    if draft {
        return Ok(session.deposit);
    }

    if !yes {
        let environment = if session.url.host_str() == Some(zenodo_host(true)) {
            "Zenodo sandbox"
        } else {
            "Zenodo"
        };
        let review_link = updated_draft
            .links
            .html
            .as_ref()
            .map_or_else(String::new, |url| format!("Review the draft: {url}\n"));
        let prompt = format!(
            "{review_link}{DISCARD_DRAFT_WARNING}\nPublish metadata updates to {environment} record with Zendo ID '{}'?",
            metadata.zendo_id.as_str()
        );
        if !confirm(&prompt)? {
            if !session.is_draft() {
                return Err("A draft deposit is required to discard its changes.".into());
            }
            session.discard_deposit()?;
            return Ok(None);
        }
    }

    session.publish_deposit()?;
    let published = session
        .deposit
        .ok_or("Zenodo did not return the updated record.")?;
    Ok(Some(published))
}

/// Returns the Zenodo page URL for the deposit, using the ID if no link was returned.
#[must_use]
pub fn get_deposit_page_url(deposit: Deposit, sandbox: bool, draft: bool) -> String {
    deposit.links.html.unwrap_or_else(|| {
        let host = zenodo_host(sandbox);
        let page = if draft { "deposit" } else { "records" };
        format!("https://{host}/{page}/{}", deposit.id)
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{
        create_test_deposit, create_test_metadata, create_test_session, mock_discard,
    };
    use httpmock::{
        Method::{POST, PUT},
        MockServer,
    };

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
        assert_eq!(message, DISCARDED_DRAFT_CHANGES);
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

    fn assert_update_requests(existing_draft: bool, leave_draft: bool, yes: bool) {
        let metadata = create_test_metadata();
        let server = MockServer::start();
        let deposit_path = format!("{}/1", Session::API_PATH);
        let draft_page = server.url("/deposit/1");
        let record_page = server.url("/records/1");
        let mut draft = create_test_deposit(DepositState::InProgress, true);
        draft.links.html = Some(draft_page.clone());
        draft.metadata.title = Some("Original title".into());
        let mut record = create_test_deposit(DepositState::Done, true);
        record.links.html = Some(record_page.clone());
        record.metadata.title = draft.metadata.title.clone();

        let edit = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{deposit_path}/actions/edit"));
            then.status(201).json_body_obj(&draft);
        });
        let mut saved = create_test_deposit(DepositState::InProgress, true);
        saved.links.html = Some(draft_page.clone());
        saved.metadata.title = Some(metadata.title.clone());
        let put = server.mock(|when, then| {
            when.method(PUT).path(&deposit_path);
            then.status(200).json_body_obj(&saved);
        });
        let mut published = create_test_deposit(DepositState::Done, true);
        published.links.html = Some(record_page.clone());
        published.metadata.title = Some(metadata.title.clone());
        let publish = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{deposit_path}/actions/publish"));
            then.status(202).json_body_obj(&published);
        });
        let session =
            create_test_session(&server, Some(if existing_draft { draft } else { record }));

        let mut prompted = false;
        let deposit = update(session, &metadata, leave_draft, yes, |prompt| {
            assert!(!leave_draft && !yes, "--draft and --yes must not prompt");
            prompted = true;
            put.assert();
            publish.assert_calls(0);
            assert!(prompt.contains(&draft_page));
            assert!(prompt.contains(DISCARD_DRAFT_WARNING));
            assert!(prompt.contains(&format!("Zendo ID '{}'", metadata.zendo_id.as_str())));
            Ok(true)
        })
        .expect("update the record")
        .expect("updated deposit");

        assert_eq!(prompted, !leave_draft && !yes);
        assert_eq!(
            deposit.metadata.title.as_deref(),
            Some(metadata.title.as_str())
        );
        assert_eq!(
            get_deposit_page_url(deposit, true, leave_draft),
            if leave_draft { draft_page } else { record_page }
        );
        edit.assert_calls(usize::from(!existing_draft));
        put.assert();
        publish.assert_calls(usize::from(!leave_draft));
    }

    #[test]
    fn update_publishes_changes_to_the_existing_record() {
        assert_update_requests(false, false, false);
    }

    #[test]
    fn update_can_leave_changes_on_an_existing_draft() {
        assert_update_requests(true, true, false);
    }

    #[test]
    fn update_can_open_and_save_a_draft_without_prompting() {
        assert_update_requests(false, true, false);
    }

    #[test]
    fn update_can_publish_without_prompting() {
        assert_update_requests(false, false, true);
    }

    #[test]
    fn update_leaves_a_draft_when_both_draft_and_yes_are_set() {
        assert_update_requests(false, true, true);
    }

    #[test]
    fn get_deposit_page_url_falls_back_when_the_html_link_is_missing() {
        assert_eq!(
            get_deposit_page_url(create_test_deposit(DepositState::Done, true), false, false),
            "https://zenodo.org/records/1"
        );
        assert_eq!(
            get_deposit_page_url(
                create_test_deposit(DepositState::InProgress, true),
                true,
                true
            ),
            "https://sandbox.zenodo.org/deposit/1"
        );
    }

    fn assert_update_does_not_publish(put_status: u16) {
        let server = MockServer::start();
        let deposit_path = format!("{}/1", Session::API_PATH);
        let draft = create_test_deposit(DepositState::InProgress, true);
        let put = server.mock(|when, then| {
            when.method(PUT).path(&deposit_path);
            let response = then.status(put_status);
            if put_status == 200 {
                response.json_body_obj(&draft);
            }
        });
        let discard = mock_discard(&server, None);
        let publish = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{deposit_path}/actions/publish"));
            then.status(202);
        });
        let session = create_test_session(&server, Some(draft));

        let result = update(session, &create_test_metadata(), false, false, |_| {
            assert_eq!(put_status, 200, "should not prompt when saving fails");
            put.assert();
            discard.assert_calls(0);
            Ok(false)
        });

        put.assert();
        publish.assert_calls(0);
        if put_status == 200 {
            assert!(result.expect("discard the draft changes").is_none());
            discard.assert();
        } else {
            assert!(result.is_err());
            discard.assert_calls(0);
        }
    }

    #[test]
    fn update_declined_discards_the_updated_draft_without_publishing() {
        assert_update_does_not_publish(200);
    }

    #[test]
    fn update_does_not_publish_when_the_metadata_request_fails() {
        assert_update_does_not_publish(400);
    }

    #[test]
    fn update_rejects_missing_and_never_published_deposits() {
        let server = MockServer::start();
        let metadata = create_test_metadata();
        let confirm = |_: &str| panic!("should not prompt without a published record");

        let session = create_test_session(&server, None);
        let missing =
            update(session, &metadata, false, false, confirm).expect_err("no record matches");
        assert!(missing.to_string().contains("No Zenodo deposit matches"));

        let draft = create_test_deposit(DepositState::Unsubmitted, false);
        let session = create_test_session(&server, Some(draft));
        let unpublished = update(session, &metadata, false, false, confirm)
            .expect_err("record must already be published");
        assert_eq!(unpublished.to_string(), UPDATE_REQUIRES_PUBLISHED_RECORD);
    }
}

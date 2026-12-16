use crate::cli::{DISCARDED_DRAFT_CHANGES, DraftArg, MetadataPathArg, SandboxArg, YesArg};
use crate::deposit::{Deposit, DepositState};
use crate::metadata::Metadata;
use crate::session::{Session, zenodo_host};
use clap::Args;
use std::error::Error;

const DISCARD_DRAFT_WARNING: &str = "Declining will discard all pending draft changes.";
const UPDATE_REQUIRES_PUBLISHED_RECORD: &str =
    "The deposit must be published before its metadata can be updated.";

#[derive(Args, Debug)]
pub struct UpdateArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    #[command(flatten)]
    pub sandbox: SandboxArg,

    #[command(flatten)]
    pub draft: DraftArg,

    #[command(flatten)]
    pub yes: YesArg,
}

/// Saves the metadata to a draft and returns the prompt to confirm publication.
///
/// # Errors
///
/// Errors if the deposit is missing, has never been published, or is in an
/// error state, or if Zenodo cannot open or save the draft.
pub fn prepare_update(
    session: &mut Session,
    metadata: &Metadata,
) -> Result<String, Box<dyn Error>> {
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

    let draft = session
        .deposit
        .as_ref()
        .ok_or("Zenodo did not return the updated draft.")?;
    let environment = if session.url.host_str() == Some(zenodo_host(true)) {
        "Zenodo sandbox"
    } else {
        "Zenodo"
    };
    let review_link = draft
        .links
        .html
        .as_ref()
        .map_or_else(String::new, |url| format!("Review the draft: {url}\n"));
    Ok(format!(
        "{review_link}{DISCARD_DRAFT_WARNING}\nPublish metadata updates to {environment} deposit with Zendo ID '{}'?",
        metadata.zendo_id.as_str()
    ))
}

/// Finishes an update after [`prepare_update`] has saved the draft.
///
/// Leaves the draft unchanged with `--draft`. Otherwise, publishes if
/// `args.yes.yes` was set by `--yes` or by confirmation, or discards the pending
/// edits if the user declined. Returns the message to print to stdout.
///
/// # Errors
///
/// Errors if the session has no draft of a previously published record or
/// if publishing or discarding the draft fails.
pub fn update(mut session: Session, args: &UpdateArgs) -> Result<String, Box<dyn Error>> {
    if !session
        .deposit
        .as_ref()
        .is_some_and(|deposit| deposit.submitted && deposit.state == DepositState::InProgress)
    {
        return Err("A draft of a published record is required to finish updating.".into());
    }

    let target = if args.draft.draft {
        "draft"
    } else if args.yes.yes {
        session.publish_deposit()?;
        "record"
    } else {
        session.discard_deposit()?;
        return Ok(DISCARDED_DRAFT_CHANGES.into());
    };

    let deposit = session
        .deposit
        .ok_or("Zenodo did not return the updated deposit.")?;
    let url = get_deposit_page_url(deposit, args.sandbox.sandbox, args.draft.draft);
    Ok(format!("Updated {target}: {url}"))
}

fn get_deposit_page_url(deposit: Deposit, sandbox: bool, draft: bool) -> String {
    deposit.links.html.unwrap_or_else(|| {
        let host = zenodo_host(sandbox);
        let page = if draft { "deposit" } else { "records" };
        format!("https://{host}/{page}/{}", deposit.id)
    })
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

    fn update_args(draft: bool, yes: bool) -> UpdateArgs {
        UpdateArgs {
            metadata_path: MetadataPathArg {
                metadata_path: ".zenodo.toml".into(),
            },
            sandbox: SandboxArg { sandbox: true },
            draft: DraftArg { draft },
            yes: YesArg { yes },
        }
    }

    fn assert_update_requests(existing_draft: bool, leave_draft: bool, yes: bool) {
        let metadata = create_test_metadata();
        let server = MockServer::start();
        let deposit_path = format!("{}/1", Session::API_PATH);
        let draft_page = server.url("/deposit/1");
        let record_page = server.url("/records/1");
        let mut draft = create_test_deposit(DepositState::InProgress, true);
        draft.metadata.title = Some("Original title".into());
        let record = create_test_deposit(DepositState::Done, true);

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
        let discard = mock_discard(&server, None);
        let mut session =
            create_test_session(&server, Some(if existing_draft { draft } else { record }));

        let prompt = prepare_update(&mut session, &metadata).expect("save the draft");

        edit.assert_calls(usize::from(!existing_draft));
        put.assert();
        publish.assert_calls(0);
        discard.assert_calls(0);
        assert_eq!(
            session.deposit.as_ref().unwrap().metadata.title.as_deref(),
            Some(metadata.title.as_str())
        );
        assert!(prompt.contains(&draft_page));
        assert!(prompt.contains(DISCARD_DRAFT_WARNING));
        assert!(prompt.contains(&format!(
            "deposit with Zendo ID '{}'",
            metadata.zendo_id.as_str()
        )));

        let message = update(session, &update_args(leave_draft, yes)).expect("finish the update");

        let expected = if leave_draft {
            format!("Updated draft: {draft_page}")
        } else if yes {
            format!("Updated record: {record_page}")
        } else {
            DISCARDED_DRAFT_CHANGES.into()
        };
        assert_eq!(message, expected);
        publish.assert_calls(usize::from(!leave_draft && yes));
        discard.assert_calls(usize::from(!leave_draft && !yes));
    }

    #[test]
    fn update_publishes_changes_when_confirmed() {
        assert_update_requests(false, false, true);
    }

    #[test]
    fn update_can_leave_changes_on_an_existing_draft() {
        assert_update_requests(true, true, false);
    }

    #[test]
    fn update_can_open_and_save_a_draft() {
        assert_update_requests(false, true, false);
    }

    #[test]
    fn update_leaves_a_draft_when_both_draft_and_yes_are_set() {
        assert_update_requests(false, true, true);
    }

    #[test]
    fn update_declined_discards_the_updated_draft_without_publishing() {
        assert_update_requests(true, false, false);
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

    #[test]
    fn prepare_update_returns_no_prompt_when_the_metadata_request_fails() {
        let server = MockServer::start();
        let deposit_path = format!("{}/1", Session::API_PATH);
        let put = server.mock(|when, then| {
            when.method(PUT).path(&deposit_path);
            then.status(400);
        });
        let draft = create_test_deposit(DepositState::InProgress, true);
        let mut session = create_test_session(&server, Some(draft));

        let error = prepare_update(&mut session, &create_test_metadata())
            .expect_err("no prompt if the draft could not be saved");

        put.assert();
        assert!(error.to_string().contains("400"));
    }

    #[test]
    fn prepare_update_rejects_missing_and_never_published_deposits() {
        let server = MockServer::start();
        let metadata = create_test_metadata();
        let mut session = create_test_session(&server, None);
        let missing = prepare_update(&mut session, &metadata).expect_err("no record matches");
        assert!(missing.to_string().contains("No Zenodo deposit matches"));

        session.deposit = Some(create_test_deposit(DepositState::Unsubmitted, false));
        let unpublished =
            prepare_update(&mut session, &metadata).expect_err("record must already be published");
        assert_eq!(unpublished.to_string(), UPDATE_REQUIRES_PUBLISHED_RECORD);
    }

    #[test]
    fn update_does_not_discard_a_never_published_draft() {
        let server = MockServer::start();
        let draft = create_test_deposit(DepositState::Unsubmitted, false);
        let session = create_test_session(&server, Some(draft));
        let discard = mock_discard(&server, None);

        let error =
            update(session, &update_args(false, false)).expect_err("not an editable record");

        discard.assert_calls(0);
        assert!(error.to_string().contains("draft of a published record"));
    }
}

use crate::cli::{DraftArg, MetadataPathArg, SandboxArg, YesArg};
use crate::deposit::{Deposit, DepositState};
use crate::metadata::Metadata;
use crate::session::{Session, zenodo_host};
use clap::Args;
use std::error::Error;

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

/// Replaces the metadata of a previously published record.
///
/// Saves the metadata to a draft. With `--draft` it stops there; otherwise,
/// `args.yes.yes` must be set by `--yes` or by confirmation before calling
/// this function. Returns the message to print to stdout.
///
/// # Errors
///
/// Errors if neither `--draft` nor confirmation is set, if the deposit is
/// missing, unpublished, or in an error state, or if a Zenodo request fails.
pub fn update(
    mut session: Session,
    metadata: &Metadata,
    args: &UpdateArgs,
) -> Result<String, Box<dyn Error>> {
    if !args.draft.draft && !args.yes.yes {
        return Err("Confirm publication or use `--draft` to save without publishing.".into());
    }

    let deposit = session.deposit.as_ref().ok_or_else(|| {
        format!(
            "No Zenodo deposit matches Zendo ID '{}'.",
            metadata.zendo_id.as_str()
        )
    })?;
    if !deposit.submitted {
        return Err(UPDATE_REQUIRES_PUBLISHED_RECORD.into());
    }
    if matches!(deposit.state, DepositState::Error) {
        return Err("The Zenodo deposit is in an error state and cannot be updated.".into());
    }
    session.as_draft()?.update_deposit(metadata)?;

    let target = if args.draft.draft {
        "draft"
    } else {
        session.publish_deposit()?;
        "record"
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
    use crate::sync::ZenodoJson;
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
            when.method(PUT)
                .path(&deposit_path)
                .json_body(serde_json::json!({
                    "metadata": ZenodoJson::from(&metadata)
                }));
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
        let session =
            create_test_session(&server, Some(if existing_draft { draft } else { record }));

        let message =
            update(session, &metadata, &update_args(leave_draft, yes)).expect("update the deposit");

        let expected = if leave_draft {
            format!("Updated draft: {draft_page}")
        } else {
            format!("Updated record: {record_page}")
        };
        assert_eq!(message, expected);
        edit.assert_calls(usize::from(!existing_draft));
        put.assert();
        publish.assert_calls(usize::from(!leave_draft));
        discard.assert_calls(0);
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
    fn update_does_not_publish_when_saving_fails() {
        let server = MockServer::start();
        let deposit_path = format!("{}/1", Session::API_PATH);
        let put = server.mock(|when, then| {
            when.method(PUT).path(&deposit_path);
            then.status(400);
        });
        let publish = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{deposit_path}/actions/publish"));
            then.status(202);
        });
        let draft = create_test_deposit(DepositState::InProgress, true);
        let session = create_test_session(&server, Some(draft));

        let error = update(session, &create_test_metadata(), &update_args(false, true))
            .expect_err("the draft could not be saved");

        put.assert();
        publish.assert_calls(0);
        assert!(error.to_string().contains("400"));
    }

    #[test]
    fn update_rejects_missing_and_never_published_deposits() {
        let server = MockServer::start();
        let metadata = create_test_metadata();
        let args = update_args(false, true);
        let session = create_test_session(&server, None);
        let missing = update(session, &metadata, &args).expect_err("no record matches");
        assert!(missing.to_string().contains("No Zenodo deposit matches"));

        let draft = create_test_deposit(DepositState::Unsubmitted, false);
        let session = create_test_session(&server, Some(draft));
        let unpublished =
            update(session, &metadata, &args).expect_err("record must already be published");
        assert_eq!(unpublished.to_string(), UPDATE_REQUIRES_PUBLISHED_RECORD);
    }

    #[test]
    fn update_does_not_touch_the_draft_without_confirmation() {
        let server = MockServer::start();
        let deposit_path = format!("{}/1", Session::API_PATH);
        let draft = create_test_deposit(DepositState::InProgress, true);
        let session = create_test_session(&server, Some(draft));
        let put = server.mock(|when, then| {
            when.method(PUT).path(&deposit_path);
            then.status(200);
        });
        let publish = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{deposit_path}/actions/publish"));
            then.status(202);
        });
        let discard = mock_discard(&server, None);

        let error = update(session, &create_test_metadata(), &update_args(false, false))
            .expect_err("publication was not confirmed");

        put.assert_calls(0);
        publish.assert_calls(0);
        discard.assert_calls(0);
        assert!(error.to_string().contains("Confirm publication"));
    }
}

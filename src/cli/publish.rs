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
/// deposit is unpublished or in an error state, or if a Zenodo request fails.
pub fn publish(
    mut session: Session,
    args: &PublishArgs,
    metadata: &Metadata,
) -> Result<String, Box<dyn Error>> {
    let draft = args.draft.draft;
    if !draft && !args.yes.yes {
        return Err("Confirm publication or use `--draft` to save without publishing.".into());
    }
    let files =
        NonEmpty::from_vec(args.files.clone()).ok_or("At least one file must be provided.")?;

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

#[cfg(test)]
mod tests {
    use httpmock::{Method, Mock, MockServer};
    use tempfile::TempDir;

    use crate::{
        deposit::{Deposit, DepositFile, DepositLinks},
        test_utils::{
            TEST_BUCKET_URL, create_test_deposit, create_test_file, create_test_metadata,
            create_test_session, mock_any, mock_create_deposit, mock_delete_file, mock_new_version,
            mock_publish, mock_update, mock_upload_file,
        },
    };

    use super::*;

    fn mock_any_delete(server: &MockServer) -> Mock<'_> {
        server.mock(|when, then| {
            when.method(Method::DELETE);
            then.status(500);
        })
    }

    fn create_publish_args(temp_dir: &TempDir, draft: bool) -> PublishArgs {
        let file_name = "file_1.txt";
        let file = create_test_file(temp_dir.path(), file_name, "file 1 contents");

        PublishArgs {
            metadata_path: MetadataPathArg {
                metadata_path: PathBuf::from("path"),
            },
            files: vec![file.to_path_buf()],
            sandbox: SandboxArg { sandbox: false },
            draft: DraftArg { draft },
            yes: YesArg { yes: true },
        }
    }

    fn create_old_and_new_deposits(server: &MockServer) -> (Deposit, Deposit) {
        let old_deposit = Deposit {
            id: 2,
            files: vec![DepositFile {
                id: "old-file-id".into(),
                filename: "old-file.txt".into(),
            }],
            ..create_test_deposit(DepositState::Done, true)
        };
        let new_deposit = Deposit {
            files: old_deposit.files.clone(),
            links: DepositLinks {
                bucket: Some(server.url(TEST_BUCKET_URL)),
                latest_draft: None,
                html: None,
            },
            ..create_test_deposit(DepositState::Unsubmitted, false)
        };
        (old_deposit, new_deposit)
    }

    struct PublishMocks<'a> {
        new_version: Mock<'a>,
        create: Mock<'a>,
        upload_file: Mock<'a>,
        update: Mock<'a>,
        publish: Mock<'a>,
        delete_any: Mock<'a>,
        delete_file: Mock<'a>,
    }

    fn set_up_mocks(server: &MockServer) -> PublishMocks<'_> {
        let new_version = mock_new_version(
            &server,
            1,
            create_test_deposit(DepositState::Unsubmitted, false),
        );
        let create = mock_create_deposit(&server, None);
        let upload_file =
            mock_upload_file(&server, "file_1.txt".into(), "file 1 contents".into(), None);
        let update = mock_update(&server, None);
        let publish = mock_publish(&server, None);
        let delete_file = mock_delete_file(&server, "old-file-id".into(), None);
        let delete_any = mock_any_delete(&server);

        PublishMocks {
            new_version,
            create,
            upload_file,
            update,
            publish,
            delete_any,
            delete_file,
        }
    }

    #[test]
    fn fails_if_not_draft_and_not_yes() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mut args = create_publish_args(&temp_dir, false);
        args.yes.yes = false;

        let server = MockServer::start();
        let session = create_test_session(&server, None);
        let mock = mock_any(&server);

        let error = publish(session, &args, &create_test_metadata())
            .expect_err("publish should not have succeeded");

        assert!(error.to_string().contains("Confirm publication"));
        mock.assert_calls(0);
    }

    #[test]
    fn fails_if_deposit_in_error_state() {
        let temp_dir = tempfile::tempdir().unwrap();
        let args = &create_publish_args(&temp_dir, true);

        let server = MockServer::start();
        let session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::Error, true)),
        );
        let mock = mock_any(&server);

        let error = publish(session, args, &create_test_metadata())
            .expect_err("publish should not have succeeded");

        assert!(error.to_string().contains("deposit is in an error state"));
        mock.assert_calls(0);
    }

    #[test]
    fn fails_if_deposit_is_draft() {
        let temp_dir = tempfile::tempdir().unwrap();
        let args = &create_publish_args(&temp_dir, true);

        let server = MockServer::start();
        let session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::InProgress, true)),
        );
        let mock = mock_any(&server);

        let error = publish(session, args, &create_test_metadata())
            .expect_err("publish should not have succeeded");

        assert!(error.to_string().contains("deposit in draft state"));
        mock.assert_calls(0);
    }

    #[test]
    fn fails_if_files_empty() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mut args = create_publish_args(&temp_dir, true);
        args.files.clear();
        let server = MockServer::start();
        let session = create_test_session(&server, None);
        let mock = mock_any(&server);

        let error = publish(session, &args, &create_test_metadata())
            .expect_err("publish should not have succeeded");

        assert!(error.to_string().contains("At least one file"));
        mock.assert_calls(0);
    }

    #[test]
    fn creates_new_draft_deposit_if_deposit_does_not_exist() {
        let temp_dir = tempfile::tempdir().unwrap();
        let args = &create_publish_args(&temp_dir, true);
        let server = MockServer::start();
        let session = create_test_session(&server, None);
        let mocks = set_up_mocks(&server);

        let message =
            publish(session, args, &create_test_metadata()).expect("publish should succeed");

        assert!(message.contains("Published draft"));
        mocks.create.assert();
        mocks.upload_file.assert();
        mocks.update.assert();
        mocks.new_version.assert_calls(0);
        mocks.delete_any.assert_calls(0);
        mocks.publish.assert_calls(0);
    }

    #[test]
    fn creates_and_publishes_new_deposit_if_deposit_does_not_exist() {
        let temp_dir = tempfile::tempdir().unwrap();
        let args = &create_publish_args(&temp_dir, false);
        let server = MockServer::start();
        let session = create_test_session(&server, None);
        let mocks = set_up_mocks(&server);

        let message =
            publish(session, args, &create_test_metadata()).expect("publish should succeed");

        assert!(message.contains("Published record"));
        mocks.create.assert();
        mocks.upload_file.assert();
        mocks.update.assert();
        mocks.publish.assert();
        mocks.new_version.assert_calls(0);
        mocks.delete_any.assert_calls(0);
    }

    #[test]
    fn updates_existing_deposit_in_draft_mode() {
        let temp_dir = tempfile::tempdir().unwrap();
        let args = &create_publish_args(&temp_dir, true);
        let server = MockServer::start();
        let (old_deposit, new_deposit) = create_old_and_new_deposits(&server);
        let session = create_test_session(&server, Some(old_deposit));
        let mock_new_version = mock_new_version(&server, 2, new_deposit.clone());
        let mocks = set_up_mocks(&server);

        let message =
            publish(session, args, &create_test_metadata()).expect("publish should succeed");

        assert!(message.contains("Published draft"));
        mock_new_version.assert();
        mocks.delete_file.assert();
        mocks.upload_file.assert();
        mocks.update.assert();
        mocks.create.assert_calls(0);
        mocks.publish.assert_calls(0);
    }

    #[test]
    fn updates_and_publishes_existing_deposit() {
        let temp_dir = tempfile::tempdir().unwrap();
        let args = &create_publish_args(&temp_dir, false);
        let server = MockServer::start();
        let (old_deposit, new_deposit) = create_old_and_new_deposits(&server);
        let session = create_test_session(&server, Some(old_deposit));
        let mock_new_version = mock_new_version(&server, 2, new_deposit.clone());
        let mocks = set_up_mocks(&server);

        let message =
            publish(session, args, &create_test_metadata()).expect("publish should succeed");

        assert!(message.contains("Published record"));
        mock_new_version.assert();
        mocks.delete_file.assert();
        mocks.upload_file.assert();
        mocks.update.assert();
        mocks.publish.assert();
        mocks.create.assert_calls(0);
    }
}

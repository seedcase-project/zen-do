// The `main.rs` file is the binary entry-point, e.g. for CLIs

use clap::{Args, Parser, Subcommand};
use std::error::Error;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use zen_do::cli::{DiscardArgs, MetadataPathArg, SandboxArg, discard};
use zen_do::deposit::{Deposit, DepositState};
use zen_do::get_token::get_token;
use zen_do::metadata::{Metadata, read_metadata, set_version, write_metadata_example};
use zen_do::session::{Session, create_session};
use zen_do::sync::{CitationCff, ZenodoJson, sync_format};

const DISCARDED_DRAFT_CHANGES: &str = "Discarded draft changes. The published record is unchanged.";

// TODO: Include `verbose` flag everywhere with `clap-verbosity-flag`?
/// Common publishing tasks with Zenodo from the terminal.
#[derive(Parser)]
#[command(author, version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Create a `.zenodo.toml` file with all deposit metadata fields.
    Init(InitArgs),

    /// List all deposits in your Zenodo account as raw JSON.
    List(ListArgs),

    /// Get the JSON of the deposit described by `.zenodo.toml`.
    Get(GetArgs),

    /// Sync `.zenodo.toml` into other formats (e.g. `CITATION.cff`).
    Sync(SyncArgs),

    /// Set the version in `.zenodo.toml`.
    SetVersion(SetVersionArgs),

    /// Discards deposit draft changes.
    ///
    /// When running `update` or `publish` with `--draft`, the changes are
    /// left unpublished. `discard` deletes a new draft deposit or cancels
    /// draft changes to an already published record.
    Discard(DiscardArgs),

    /// Publishes a Zenodo deposit as a record.
    ///
    /// Creates the record if it doesn't exist. To change only the metadata,
    /// use `update`.
    Publish(PublishArgs),

    /// Replace the metadata of a previously published Zenodo deposit.
    ///
    /// Reads `.zenodo.toml` by default. Missing required fields cause an error.
    /// Omitted optional fields are cleared when the draft is published. The
    /// files and DOI stay unchanged.
    Update(UpdateArgs),
}

#[derive(Args, Debug)]
struct DraftArg {
    /// Whether to save the deposit as a draft without publishing it.
    #[arg(long, short, default_value_t = false)]
    draft: bool,
}

#[derive(Args, Debug)]
pub struct InitArgs {
    /// The directory to initiate the `.zenodo.toml` in.
    #[arg(default_value = ".")]
    pub path: PathBuf,
}

#[derive(Args, Debug)]
struct ListArgs {
    #[command(flatten)]
    sandbox: SandboxArg,
}

#[derive(Args, Debug)]
struct UpdateArgs {
    #[command(flatten)]
    metadata_path: MetadataPathArg,

    #[command(flatten)]
    sandbox: SandboxArg,

    #[command(flatten)]
    draft: DraftArg,

    /// Publish the update without prompting, unless `--draft` is set.
    #[arg(long)]
    yes: bool,
}

#[derive(Args, Debug)]
struct GetArgs {
    #[command(flatten)]
    metadata_path: MetadataPathArg,

    #[command(flatten)]
    sandbox: SandboxArg,
}

#[derive(Args, Debug)]
struct PublishArgs {
    #[command(flatten)]
    metadata_path: MetadataPathArg,

    // TODO: Also as NonEmpty (or NonEmptyVec from non_empty_vec?)
    /// The path(s) to the file(s) to upload.
    #[arg(long, short, required = true)]
    files: Vec<PathBuf>,

    #[command(flatten)]
    sandbox: SandboxArg,

    #[command(flatten)]
    draft: DraftArg,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum ToFormats {
    ZenodoJson,
    CitationCff,
}

#[derive(Args, Debug)]
struct SyncArgs {
    #[command(flatten)]
    metadata_path: MetadataPathArg,

    /// The format to sync the metadata file to.
    #[arg(short, long, required = true)]
    to: ToFormats,
}

#[derive(Args, Debug)]
struct SetVersionArgs {
    /// The version to set. Any string is accepted.
    version: String,

    /// The path to `.zenodo.toml`.
    #[arg(long, short = 'm', default_value = ".zenodo.toml")]
    metadata_path: PathBuf,
}

/// Create a `.zenodo.toml` file with all deposit metadata fields
///
/// # Arguments
///
/// - `args`: The arguments given to the function.
///
/// # Errors
///
/// Errors when writing to file, such as if there is a problem with the file
/// itself or where it will be saved.
fn init(args: &InitArgs) -> Result<(), Box<dyn Error>> {
    // makes any relative path explicit
    let path = std::fs::canonicalize(&args.path)?;

    let metadata_path = path.join(".zenodo.toml");

    if metadata_path.is_file() {
        return Err("A `.zenodo.toml` file already exists in this directory.".into());
    }

    write_metadata_example(&metadata_path)?;

    Ok(())
}

fn sync(args: &SyncArgs) -> Result<(), Box<dyn Error>> {
    let metadata_path = &args.metadata_path.metadata_path;
    let metadata = read_metadata(metadata_path)?;
    let parent = metadata_path.parent().unwrap_or(Path::new("."));

    match args.to {
        ToFormats::ZenodoJson => sync_format::<ZenodoJson>(&metadata, parent),
        ToFormats::CitationCff => sync_format::<CitationCff>(&metadata, parent),
    }
}

fn update(args: &UpdateArgs) -> Result<Option<Deposit>, Box<dyn Error>> {
    let metadata = read_metadata(&args.metadata_path.metadata_path)?;
    let sandbox = args.sandbox.sandbox;
    let token = get_token(sandbox)?;
    let mut session = Session::new(sandbox, &token, Some(metadata.zendo_id.clone()))?;

    let ask_to_publish = |draft: &Deposit| -> Result<bool, Box<dyn Error>> {
        if args.yes {
            return Ok(true);
        }
        let environment = if sandbox { "Zenodo sandbox" } else { "Zenodo" };
        if let Some(url) = &draft.links.html {
            eprintln!("Review the draft: {url}");
        }
        eprintln!("Declining will discard all pending draft changes.");
        eprint!(
            "Publish metadata updates to {environment} record {}? [y/N] ",
            draft.id
        );
        io::stderr().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        let answer = answer.trim();
        Ok(answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"))
    };

    update_with_session(&mut session, &metadata, args.draft.draft, ask_to_publish)?;
    Ok(session.deposit)
}

fn update_with_session(
    session: &mut Session,
    metadata: &Metadata,
    draft: bool,
    confirm_publish: impl FnOnce(&Deposit) -> Result<bool, Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    let deposit = session.deposit.as_ref().ok_or_else(|| {
        format!(
            "No Zenodo deposit matches Zendo ID '{}'.",
            metadata.zendo_id.as_str()
        )
    })?;
    if !deposit.submitted {
        return Err("The deposit must be published before its metadata can be updated.".into());
    }
    if matches!(deposit.state, DepositState::Error) {
        return Err("The Zenodo deposit is in an error state and cannot be updated.".into());
    }
    session.as_draft()?.update_deposit(metadata)?;
    if !draft {
        let updated_draft = session
            .deposit
            .as_ref()
            .ok_or("Zenodo did not return the updated draft.")?;
        if !confirm_publish(updated_draft)? {
            if !session.is_draft() {
                return Err("A draft deposit is required to discard its changes.".into());
            }
            session.discard_deposit()?;
            return Ok(());
        }
        session.publish_deposit()?;
    }

    if session.deposit.is_none() {
        return Err("Zenodo did not return the updated deposit.".into());
    }
    Ok(())
}

fn get_deposit_page_url(deposit: Deposit, sandbox: bool, draft: bool) -> String {
    deposit.links.html.unwrap_or_else(|| {
        let host = if sandbox {
            "sandbox.zenodo.org"
        } else {
            "zenodo.org"
        };
        let page = if draft { "deposit" } else { "records" };
        format!("https://{host}/{page}/{}", deposit.id)
    })
}

fn main() -> ExitCode {
    let args = Cli::parse();

    match &args.command {
        Commands::Init(args) => match init(args) {
            Ok(()) => {
                println!("Created an empty `.zenodo.toml` file.");
            }
            Err(err) => {
                eprintln!("Error: {err}");
                return ExitCode::FAILURE;
            }
        },
        // TODO: Remove once implemented
        #[allow(unused_variables)]
        Commands::List(args) => todo!("Not started yet"),

        // TODO: Remove once implemented
        #[allow(unused_variables)]
        Commands::Get(args) => todo!("Not started yet"),

        Commands::Sync(args) => match sync(args) {
            Ok(()) => {
                println!("Synced metadata.");
            }
            Err(err) => {
                eprintln!("Error: {err}");
            }
        },

        Commands::SetVersion(args) => match set_version(&args.version, &args.metadata_path) {
            Ok(()) => {
                println!(
                    "Set version to {} in {}.",
                    args.version,
                    args.metadata_path.display()
                );
            }
            Err(err) => {
                eprintln!("Error: {}: {err}", args.metadata_path.display());
                return ExitCode::FAILURE;
            }
        },

        Commands::Discard(args) => {
            let result = create_session(&args.metadata_path.metadata_path, args.sandbox.sandbox)
                .and_then(discard);

            match result {
                Ok(message) => println!("{message}"),
                Err(err) => {
                    eprintln!("Error: {err}");
                    return ExitCode::FAILURE;
                }
            }
        }

        // TODO: Remove once implemented
        #[allow(unused_variables)]
        Commands::Publish(args) => todo!("Not started yet"),

        Commands::Update(args) => match update(args) {
            Ok(Some(deposit)) => {
                let target = if args.draft.draft { "draft" } else { "record" };
                let url = get_deposit_page_url(deposit, args.sandbox.sandbox, args.draft.draft);
                println!("Updated {target}: {url}");
            }
            Ok(None) => eprintln!("{DISCARDED_DRAFT_CHANGES}"),
            Err(err) => {
                eprintln!("Error: {err}");
                return ExitCode::FAILURE;
            }
        },
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    // To import all code from above in this file.
    use super::*;
    use ::zen_do::metadata::{
        Creator, EXAMPLE_METADATA, RelatedIdentifier, RelatedIdentifierRelation, ZendoId,
    };
    use httpmock::{Method, MockServer};
    use serde_json::{Value, json};
    use std::{collections::BTreeMap, fs};
    use zen_do::sync::{
        CffAuthor, CffIdentifier, CffIdentifierType, CffWorkType, CitationCff, FormatFileName,
        JsonCreator, JsonRelatedIdentifier,
    };

    const DEPOSIT_PATH: &str = "/api/deposit/depositions/1";

    fn update_deposit_response(state: &str, submitted: bool, page: &str) -> Value {
        json!({
            "id": 1,
            "state": state,
            "submitted": submitted,
            "files": [],
            "links": {"html": page},
            "metadata": {"title": "Original title"}
        })
    }

    fn update_test_session(server: &MockServer, deposit: Option<Value>) -> Session {
        let mut session = Session::new(true, "test-token", None).expect("create test session");
        session.url = server
            .url("/api/deposit/depositions")
            .parse()
            .expect("valid mock server URL");
        session.deposit =
            deposit.map(|deposit| serde_json::from_value(deposit).expect("valid deposit fixture"));
        session
    }

    fn assert_update_requests(existing_draft: bool, leave_draft: bool) {
        let metadata: Metadata =
            toml::from_str(zen_do::metadata::EXAMPLE_METADATA).expect("valid TOML fixture");
        let server = MockServer::start();
        let draft_page = server.url("/deposit/1");
        let record_page = server.url("/records/1");
        let draft = update_deposit_response("inprogress", true, &draft_page);
        let record = update_deposit_response("done", true, &record_page);

        let edit = server.mock(|when, then| {
            when.method(Method::POST)
                .path(format!("{DEPOSIT_PATH}/actions/edit"));
            then.status(201).json_body_obj(&draft);
        });
        let read = server.mock(|when, then| {
            when.method(Method::GET).path(DEPOSIT_PATH);
            then.status(200).json_body_obj(&draft);
        });
        let mut saved = draft.clone();
        saved["metadata"]["title"] = json!(metadata.title);
        let put = server.mock(|when, then| {
            when.method(Method::PUT).path(DEPOSIT_PATH);
            then.status(200).json_body_obj(&saved);
        });
        let mut published = record.clone();
        published["metadata"] = saved["metadata"].clone();
        let publish = server.mock(|when, then| {
            when.method(Method::POST)
                .path(format!("{DEPOSIT_PATH}/actions/publish"));
            then.status(202).json_body_obj(&published);
        });
        let mut session =
            update_test_session(&server, Some(if existing_draft { draft } else { record }));

        update_with_session(&mut session, &metadata, leave_draft, |deposit| {
            assert!(!leave_draft, "--draft must not prompt");
            put.assert();
            publish.assert_calls(0);
            assert_eq!(
                deposit.metadata.title.as_deref(),
                Some(metadata.title.as_str())
            );
            assert_eq!(deposit.links.html.as_deref(), Some(draft_page.as_str()));
            Ok(true)
        })
        .expect("update the record");

        let deposit = session.deposit.expect("updated deposit");
        assert_eq!(
            deposit.metadata.title.as_deref(),
            Some(metadata.title.as_str())
        );
        assert_eq!(
            get_deposit_page_url(deposit, true, leave_draft),
            if leave_draft { draft_page } else { record_page }
        );
        edit.assert_calls(usize::from(!existing_draft));
        read.assert();
        put.assert();
        publish.assert_calls(usize::from(!leave_draft));
    }

    #[test]
    fn update_publishes_changes_to_the_existing_record() {
        assert_update_requests(false, false);
    }

    #[test]
    fn update_can_leave_changes_on_an_existing_draft() {
        assert_update_requests(true, true);
    }

    #[test]
    fn update_can_open_and_save_a_draft_without_prompting() {
        assert_update_requests(false, true);
    }

    #[test]
    fn get_deposit_page_url_falls_back_when_the_html_link_is_missing() {
        let deposit = || {
            let mut response = update_deposit_response("inprogress", true, "");
            response["links"] = json!({});
            serde_json::from_value(response).expect("valid deposit fixture")
        };

        assert_eq!(
            get_deposit_page_url(deposit(), false, false),
            "https://zenodo.org/records/1"
        );
        assert_eq!(
            get_deposit_page_url(deposit(), true, true),
            "https://sandbox.zenodo.org/deposit/1"
        );
    }

    fn assert_update_does_not_publish(put_status: u16) {
        let server = MockServer::start();
        let draft = update_deposit_response("inprogress", true, &server.url("/deposit/1"));
        let read = server.mock(|when, then| {
            when.method(Method::GET).path(DEPOSIT_PATH);
            then.status(200).json_body_obj(&draft);
        });
        let put = server.mock(|when, then| {
            when.method(Method::PUT).path(DEPOSIT_PATH);
            let response = then.status(put_status);
            if put_status == 200 {
                response.json_body_obj(&draft);
            }
        });
        let discard = server.mock(|when, then| {
            when.method(Method::POST)
                .path(format!("{DEPOSIT_PATH}/actions/discard"))
                .header("authorization", "Bearer test-token");
            then.status(204);
        });
        let publish = server.mock(|when, then| {
            when.method(Method::POST)
                .path(format!("{DEPOSIT_PATH}/actions/publish"));
            then.status(202);
        });
        let mut session = update_test_session(&server, Some(draft));

        let result = update_with_session(&mut session, &Metadata::default(), false, |_| {
            assert_eq!(put_status, 200, "should not prompt when saving fails");
            put.assert();
            discard.assert_calls(0);
            Ok(false)
        });

        read.assert();
        put.assert();
        publish.assert_calls(0);
        if put_status == 200 {
            result.expect("discard the draft changes");
            discard.assert();
            assert!(session.deposit.is_none());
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
        let mut session = update_test_session(&server, None);
        let metadata: Metadata =
            toml::from_str(zen_do::metadata::EXAMPLE_METADATA).expect("valid TOML fixture");
        let confirm = |_: &Deposit| panic!("should not prompt without a published record");

        let missing = update_with_session(&mut session, &metadata, false, confirm)
            .expect_err("no record matches");
        assert!(missing.to_string().contains("No Zenodo deposit matches"));

        let draft = update_deposit_response("unsubmitted", false, &server.url("/deposit/1"));
        session.deposit = Some(serde_json::from_value(draft).expect("valid draft fixture"));
        let unpublished = update_with_session(&mut session, &metadata, false, confirm)
            .expect_err("record must already be published");
        assert!(unpublished.to_string().contains("must be published"));
    }

    #[test]
    fn test_init_command_no_prior_file() {
        let temp_dir = tempfile::tempdir().unwrap();

        init(&InitArgs {
            path: temp_dir.path().to_path_buf(),
        })
        .unwrap();

        let metadata_path = temp_dir.path().join(".zenodo.toml");

        // 1. Was the file created?
        assert!(metadata_path.is_file());

        // 2. Should fail to read due to placeholder value:
        assert!(read_metadata(&metadata_path).is_err());

        // Remove placeholder:
        let contents = std::fs::read_to_string(&metadata_path).unwrap();
        let contents = contents
            .replace("<github-user>", "my-org")
            .replace("<repo-name>", "zen-do")
            .replace("<output-type>", "docs")
            .replace("relation = \"\"", "relation = \"isIdenticalTo\"");
        std::fs::write(&metadata_path, contents).unwrap();

        // 3. Can read_metadata parse it?
        let metadata = read_metadata(&metadata_path).unwrap();

        assert_eq!(metadata.title, "");
        assert_eq!(metadata.upload_type, "");
        assert_eq!(metadata.creators.len(), 1);
    }

    #[test]
    fn test_init_command_with_prior_file() {
        let temp_dir = tempfile::tempdir().unwrap();

        let (metadata_path, _) = create_zenodo_toml(temp_dir.path());

        // 1. Was the file created?
        assert!(metadata_path.is_file());

        // 2. Fail to write new .zenodo.toml
        assert!(
            init(&InitArgs {
                path: temp_dir.path().to_path_buf(),
            })
            .is_err()
        );
    }

    #[test]
    fn sync_returns_error_when_metadata_file_missing() {
        let temp_dir = tempfile::tempdir().unwrap();
        let metadata_path = temp_dir.path().join(".zenodo.toml");

        assert!(
            sync(&SyncArgs {
                metadata_path: MetadataPathArg {
                    metadata_path: metadata_path.clone(),
                },
                to: ToFormats::ZenodoJson,
            })
            .is_err()
        );
    }

    #[test]
    fn sync_metadata_to_new_zenodo_json() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (metadata_path, metadata) = create_zenodo_toml(temp_dir.path());

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::ZenodoJson,
        })
        .unwrap();

        let zenodo_json_path = metadata_path.parent().unwrap().join(ZenodoJson::FILE_NAME);
        let zenodo_json = read_zenodo_json(&zenodo_json_path);
        assert_zenodo_json_matches_metadata(&zenodo_json, &metadata);
        assert_eq!(zenodo_json.extra, BTreeMap::new());
        let json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&zenodo_json_path).unwrap()).unwrap();
        assert!(json.get("version").is_none());
    }

    #[test]
    fn sync_metadata_to_existing_zenodo_json_no_extra_fields() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (zenodo_toml_path, metadata) = create_zenodo_toml(temp_dir.path());
        let (zenodo_json_path, old_zenodo_json) = create_zenodo_json(temp_dir.path(), None);

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: zenodo_toml_path.clone(),
            },
            to: ToFormats::ZenodoJson,
        })
        .unwrap();

        let zenodo_json = read_zenodo_json(&zenodo_json_path);
        assert_zenodo_json_matches_metadata(&zenodo_json, &metadata);
        assert_eq!(zenodo_json.extra, old_zenodo_json.extra);
        assert_eq!(zenodo_json.version, old_zenodo_json.version);
    }

    #[test]
    fn sync_metadata_to_existing_zenodo_json_with_extra_fields() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (zenodo_toml_path, metadata) = create_zenodo_toml(temp_dir.path());
        let (zenodo_json_path, old_zenodo_json) = create_zenodo_json(
            temp_dir.path(),
            Some(BTreeMap::from([
                ("access_right".into(), "open".into()),
                (
                    "communities".into(),
                    serde_json::json!([
                        {
                            "identifier": "my-project"
                        }
                    ]),
                ),
            ])),
        );

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: zenodo_toml_path.clone(),
            },
            to: ToFormats::ZenodoJson,
        })
        .unwrap();

        let zenodo_json = read_zenodo_json(&zenodo_json_path);
        assert_zenodo_json_matches_metadata(&zenodo_json, &metadata);
        assert_eq!(zenodo_json.extra, old_zenodo_json.extra);
    }

    #[test]
    fn sync_metadata_to_existing_zenodo_json_with_missing_fields() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (zenodo_toml_path, metadata) = create_zenodo_toml(temp_dir.path());
        let zenodo_json_path = temp_dir.path().join(ZenodoJson::FILE_NAME);
        let old_zenodo_json = serde_json::json!({
        "creators": [
            {
              // Missing affiliation
                "name": "Old Test User",
                "orcid": "123"
            }
        ]
        });
        fs::write(
            &zenodo_json_path,
            serde_json::to_string(&old_zenodo_json).unwrap(),
        )
        .unwrap();

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: zenodo_toml_path.clone(),
            },
            to: ToFormats::ZenodoJson,
        })
        .unwrap();

        let zenodo_json = read_zenodo_json(&zenodo_json_path);
        assert_zenodo_json_matches_metadata(&zenodo_json, &metadata);
        assert_eq!(zenodo_json.extra, BTreeMap::new());
    }

    #[test]
    fn sync_metadata_to_new_citation_cff() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (metadata_path, metadata) = create_zenodo_toml(temp_dir.path());

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::CitationCff,
        })
        .unwrap();

        let citation_cff_path = metadata_path.parent().unwrap().join(CitationCff::FILE_NAME);
        let citation_cff = read_citation_cff(&citation_cff_path);

        assert_citation_cff_matches_metadata(&citation_cff, &metadata);
        assert_eq!(citation_cff.extra, BTreeMap::new());
        assert_eq!(citation_cff.cff_version, CitationCff::CFF_VERSION);
        assert!(!citation_cff.message.is_empty());
    }

    #[test]
    fn sync_metadata_to_existing_citation_cff_no_extra_fields() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (metadata_path, metadata) = create_zenodo_toml(temp_dir.path());
        let (citation_cff_path, old_citation_cff) = create_citation_cff(temp_dir.path(), None);

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::CitationCff,
        })
        .unwrap();

        let citation_cff = read_citation_cff(&citation_cff_path);

        assert_citation_cff_matches_metadata(&citation_cff, &metadata);
        assert_eq!(citation_cff.extra, old_citation_cff.extra);
        assert_eq!(citation_cff.cff_version, CitationCff::CFF_VERSION);
        assert_eq!(citation_cff.message, old_citation_cff.message);
    }

    #[test]
    fn sync_metadata_to_existing_citation_cff_with_extra_fields() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (metadata_path, metadata) = create_zenodo_toml(temp_dir.path());
        let extra = BTreeMap::from([
            ("repository-code".into(), "https://example.com".into()),
            (
                "keywords".into(),
                serde_yaml::Value::Sequence(vec!["test".into()]),
            ),
        ]);
        let (citation_cff_path, old_citation_cff) =
            create_citation_cff(temp_dir.path(), Some(extra));

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::CitationCff,
        })
        .unwrap();

        let citation_cff = read_citation_cff(&citation_cff_path);

        assert_citation_cff_matches_metadata(&citation_cff, &metadata);
        assert_eq!(citation_cff.extra, old_citation_cff.extra);
        assert_eq!(citation_cff.cff_version, CitationCff::CFF_VERSION);
        assert_eq!(citation_cff.message, old_citation_cff.message);
    }

    #[test]
    fn sync_metadata_to_existing_citation_cff_with_missing_fields() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (metadata_path, metadata) = create_zenodo_toml(temp_dir.path());
        let citation_cff_path = temp_dir.path().join(CitationCff::FILE_NAME);
        fs::write(
            &citation_cff_path,
            // Missing version, message, title, affiliation, ORCID
            r#"
authors:
  - given-names: Old
    family-names: User
"#,
        )
        .unwrap();

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::CitationCff,
        })
        .unwrap();

        let citation_cff = read_citation_cff(&citation_cff_path);

        assert_citation_cff_matches_metadata(&citation_cff, &metadata);
        assert_eq!(citation_cff.extra, BTreeMap::new());
        assert_eq!(citation_cff.cff_version, CitationCff::CFF_VERSION);
    }

    #[test]
    fn sync_metadata_to_citation_cff_with_no_match_for_upload_type() {
        let temp_dir = tempfile::tempdir().unwrap();
        let metadata_path = temp_dir.path().join(".zenodo.toml");
        fs::write(&metadata_path, EXAMPLE_METADATA).unwrap();
        let (citation_cff_path, old_citation_cff) = create_citation_cff(temp_dir.path(), None);

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::CitationCff,
        })
        .unwrap();

        let citation_cff = read_citation_cff(&citation_cff_path);

        assert_eq!(citation_cff.work_type, old_citation_cff.work_type);
    }

    #[test]
    fn sync_returns_error_when_citation_cff_unsupported_version() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (metadata_path, _) = create_zenodo_toml(temp_dir.path());
        let citation_cff_path = temp_dir.path().join(CitationCff::FILE_NAME);
        fs::write(&citation_cff_path, "cff-version: 1.3.0").unwrap();

        assert!(
            sync(&SyncArgs {
                metadata_path: MetadataPathArg {
                    metadata_path: metadata_path.clone(),
                },
                to: ToFormats::CitationCff,
            })
            .is_err()
        );
    }

    #[test]
    fn sync_metadata_to_citation_cff_omits_empty_fields() {
        let temp_dir = tempfile::tempdir().unwrap();
        let metadata_path = temp_dir.path().join(".zenodo.toml");
        let metadata = r#"
title = "Test"
upload_type = "test"
description = "Test description"
zendo_id = "my-org:project:book"
version = ""

[[creators]]
name = "Test Test"
affiliation = ""
orcid = ""

[[related_identifiers]]
identifier = "test"
relation = "isIdenticalTo"
resource_type = "test"
"#;
        fs::write(&metadata_path, metadata).unwrap();

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::CitationCff,
        })
        .unwrap();

        let citation_cff_path = metadata_path.parent().unwrap().join(CitationCff::FILE_NAME);
        let citation_cff = read_citation_cff(&citation_cff_path);

        // TODO: Uncomment once Metadata types have been updated
        // assert!(citation_cff.version.is_none());
        assert!(citation_cff.authors[0].affiliation.is_none());
        assert!(citation_cff.authors[0].orcid.is_none());
    }

    #[test]
    fn sync_metadata_to_citation_cff_with_single_word_author_name() {
        let temp_dir = tempfile::tempdir().unwrap();
        let metadata_path = temp_dir.path().join(".zenodo.toml");
        let metadata = r#"
title = "Test"
upload_type = "test"
description = "Test description"
zendo_id = "my-org:project:book"
version = ""

[[creators]]
name = "Plato"
affiliation = ""
orcid = ""

[[related_identifiers]]
identifier = "test"
relation = "isIdenticalTo"
resource_type = "test"
"#;
        fs::write(&metadata_path, metadata).unwrap();

        sync(&SyncArgs {
            metadata_path: MetadataPathArg {
                metadata_path: metadata_path.clone(),
            },
            to: ToFormats::CitationCff,
        })
        .unwrap();

        let citation_cff_path = metadata_path.parent().unwrap().join(CitationCff::FILE_NAME);
        let citation_cff = read_citation_cff(&citation_cff_path);

        assert_eq!(citation_cff.authors[0].given_names, None);
        assert_eq!(citation_cff.authors[0].family_names, "Plato");
    }

    fn create_zenodo_toml(temp_dir: &Path) -> (PathBuf, Metadata) {
        let metadata_path = temp_dir.join(".zenodo.toml");

        let metadata = Metadata {
            title: "Test Project".into(),
            version: None,
            upload_type: "dataset".into(),
            zendo_id: ZendoId::try_from("test:test-project:book".to_string()).unwrap(),
            description: "Testing a thing".into(),
            creators: vec![Creator {
                name: "Test Middle User".into(),
                affiliation: "Test Affiliation".into(),
                orcid: "0000-0000-0000-0000".into(),
            }],
            related_identifiers: vec![
                RelatedIdentifier {
                    identifier: "abcd123".into(),
                    relation: RelatedIdentifierRelation::IsIdenticalTo,
                    resource_type: "book".into(),
                    scheme: None,
                },
                RelatedIdentifier {
                    identifier: "10.1000/111".into(),
                    relation: RelatedIdentifierRelation::IsIdenticalTo,
                    resource_type: "book".into(),
                    scheme: Some("doi".into()),
                },
                RelatedIdentifier {
                    identifier: "https://example.com/project".into(),
                    relation: RelatedIdentifierRelation::IsIdenticalTo,
                    resource_type: "book".into(),
                    scheme: Some("url".into()),
                },
                RelatedIdentifier {
                    identifier: "swh:1:dir:0123456789abcdef0123456789abcdef01234567".into(),
                    relation: RelatedIdentifierRelation::IsIdenticalTo,
                    resource_type: "book".into(),
                    scheme: Some("swh".into()),
                },
                RelatedIdentifier {
                    identifier: "10.1000/112".into(),
                    relation: RelatedIdentifierRelation::IsDerivedFrom,
                    resource_type: "book".into(),
                    scheme: Some("doi".into()),
                },
            ],
        };
        let contents = toml::to_string_pretty(&metadata).unwrap();
        fs::write(&metadata_path, contents).unwrap();

        (metadata_path, metadata)
    }
    fn create_zenodo_json(
        temp_dir: &Path,
        extra: Option<BTreeMap<String, serde_json::Value>>,
    ) -> (PathBuf, ZenodoJson) {
        let zenodo_json_path = temp_dir.join(ZenodoJson::FILE_NAME);

        let zenodo_json = ZenodoJson {
            title: "Zenodo JSON Test Project".into(),
            version: Some("0.0.1".into()),
            upload_type: "poster".into(),
            description: "Zenodo JSON Test description".into(),
            creators: vec![JsonCreator {
                name: "Zenodo JSON User".into(),
                affiliation: "Zenodo JSON Affiliation".into(),
                orcid: "EFG".into(),
            }],
            related_identifiers: vec![JsonRelatedIdentifier {
                identifier: "efg789".into(),
                relation: RelatedIdentifierRelation::IsIdenticalTo,
                resource_type: "poster".into(),
                scheme: None,
            }],
            extra: extra.unwrap_or_default(),
        };
        fs::write(
            &zenodo_json_path,
            serde_json::to_string(&zenodo_json).unwrap(),
        )
        .unwrap();

        (zenodo_json_path, zenodo_json)
    }

    fn read_zenodo_json(path: &Path) -> ZenodoJson {
        assert!(path.is_file());
        let contents = std::fs::read_to_string(&path).unwrap();
        serde_json::from_str(&contents).unwrap()
    }

    fn assert_zenodo_json_matches_metadata(zenodo_json: &ZenodoJson, metadata: &Metadata) {
        assert_eq!(zenodo_json.title, metadata.title);
        assert_eq!(zenodo_json.upload_type, metadata.upload_type);
        assert_eq!(
            zenodo_json.creators,
            vec![JsonCreator {
                name: metadata.creators[0].name.clone(),
                affiliation: metadata.creators[0].affiliation.clone(),
                orcid: metadata.creators[0].orcid.clone(),
            }]
        );
        let mut expected_related_identifiers = metadata
            .related_identifiers
            .iter()
            .map(|related_identifier| JsonRelatedIdentifier {
                identifier: related_identifier.identifier.clone(),
                relation: related_identifier.relation.clone(),
                resource_type: related_identifier.resource_type.clone(),
                scheme: related_identifier.scheme.clone(),
            })
            .collect::<Vec<_>>();

        expected_related_identifiers.push(JsonRelatedIdentifier {
            identifier: metadata.zendo_id.to_urn(),
            relation: RelatedIdentifierRelation::IsIdenticalTo,
            resource_type: metadata.upload_type.clone(),
            scheme: Some("urn".into()),
        });
        assert_eq!(
            zenodo_json.related_identifiers,
            expected_related_identifiers
        );
    }

    fn create_citation_cff(
        temp_dir: &Path,
        extra: Option<BTreeMap<String, serde_yaml::Value>>,
    ) -> (PathBuf, CitationCff) {
        let citation_cff_path = temp_dir.join(CitationCff::FILE_NAME);

        let citation_cff = CitationCff {
            cff_version: CitationCff::CFF_VERSION.into(),
            title: "CFF Test Project".into(),
            authors: vec![CffAuthor {
                given_names: Some("CFF".into()),
                family_names: "Test User".into(),
                affiliation: Some("CFF Test Affiliation".into()),
                orcid: Some("https://orcid.org/0000-0000-0000-0000".into()),
            }],
            cff_abstract: "CFF Test description".into(),
            message: "test message".into(),
            identifiers: vec![CffIdentifier {
                value: "https://example.com".into(),
                identifier_type: CffIdentifierType::Url,
            }],
            work_type: Some(CffWorkType::Software),
            version: None,
            extra: extra.unwrap_or_default(),
        };

        fs::write(
            &citation_cff_path,
            serde_yaml::to_string(&citation_cff).unwrap(),
        )
        .unwrap();

        (citation_cff_path, citation_cff)
    }

    fn read_citation_cff(path: &Path) -> CitationCff {
        assert!(path.is_file());
        let contents = fs::read_to_string(path).unwrap();
        serde_yaml::from_str(&contents).unwrap()
    }

    fn assert_citation_cff_matches_metadata(citation_cff: &CitationCff, metadata: &Metadata) {
        assert_eq!(citation_cff.title, metadata.title);
        assert_eq!(citation_cff.cff_abstract, metadata.description);
        assert_eq!(citation_cff.work_type, Some(CffWorkType::Dataset));

        assert_eq!(
            citation_cff.authors,
            vec![CffAuthor {
                given_names: Some("Test".into()),
                family_names: "User".into(),
                affiliation: Some(metadata.creators[0].affiliation.clone()),
                orcid: Some(format!("https://orcid.org/{}", metadata.creators[0].orcid)),
            }]
        );

        assert_eq!(
            citation_cff.identifiers,
            vec![
                CffIdentifier {
                    value: metadata.related_identifiers[0].identifier.clone(),
                    identifier_type: CffIdentifierType::Other,
                },
                CffIdentifier {
                    value: metadata.related_identifiers[1].identifier.clone(),
                    identifier_type: CffIdentifierType::Doi,
                },
                CffIdentifier {
                    value: metadata.related_identifiers[2].identifier.clone(),
                    identifier_type: CffIdentifierType::Url,
                },
                CffIdentifier {
                    value: metadata.related_identifiers[3].identifier.clone(),
                    identifier_type: CffIdentifierType::Swh,
                },
                CffIdentifier {
                    value: metadata.zendo_id.to_urn(),
                    identifier_type: CffIdentifierType::Other,
                },
            ]
        );
    }
}

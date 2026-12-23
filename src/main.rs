// The `main.rs` file is the binary entry-point, e.g. for CLIs

use clap::{Parser, Subcommand};
use std::process::ExitCode;
use zen_do::cli::discard::{DiscardArgs, discard};
use zen_do::cli::init::{InitArgs, init};
use zen_do::cli::list::ListArgs;
use zen_do::cli::publish::{PublishArgs, publish};
use zen_do::cli::set_version::{SetVersionArgs, set_version};
use zen_do::cli::sync::{SyncArgs, sync};
use zen_do::cli::update::{UpdateArgs, update};
use zen_do::cli::{ConfirmPublishArgs, GetArgs, confirm_publish};
use zen_do::metadata::read_metadata;
use zen_do::session::create_session;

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
    /// files and DOI stay unchanged. Asks for confirmation before making
    /// changes unless `--draft` or `--yes` is set.
    Update(UpdateArgs),
}

fn main() -> ExitCode {
    let mut args = Cli::parse();

    match &mut args.command {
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
            let result = read_metadata(&args.metadata_path.metadata_path)
                .and_then(|metadata| create_session(Some(&metadata), args.sandbox.sandbox))
                .and_then(discard);

            match result {
                Ok(message) => println!("{message}"),
                Err(err) => {
                    eprintln!("Error: {err}");
                    return ExitCode::FAILURE;
                }
            }
        }

        Commands::Publish(args) => {
            let sandbox = args.sandbox.sandbox;
            let metadata = match read_metadata(&args.metadata_path.metadata_path) {
                Ok(metadata) => metadata,
                Err(err) => {
                    eprintln!("Error: {err}");
                    return ExitCode::FAILURE;
                }
            };

            let confirmation = confirm_publish(ConfirmPublishArgs {
                action: "Publish".into(),
                zendo_id: metadata.zendo_id.clone(),
                sandbox,
                draft: args.draft.draft,
                yes: args.yes.yes,
            });

            let result = match confirmation {
                Ok(false) if !args.draft.draft => {
                    Ok("Publishing cancelled. No changes were made.".into())
                }
                Ok(yes) => {
                    args.yes.yes = yes;
                    create_session(Some(&metadata), sandbox)
                        .and_then(|session| publish(session, args, &metadata))
                }
                Err(err) => Err(err),
            };

            match result {
                Ok(message) => println!("{message}"),
                Err(err) => {
                    eprintln!("Error: {err}");
                    return ExitCode::FAILURE;
                }
            }
        }

        Commands::Update(args) => {
            let sandbox = args.sandbox.sandbox;
            let metadata = match read_metadata(&args.metadata_path.metadata_path) {
                Ok(metadata) => metadata,
                Err(err) => {
                    eprintln!("Error: {err}");
                    return ExitCode::FAILURE;
                }
            };

            let confirmation = confirm_publish(ConfirmPublishArgs {
                action: "Update and publish metadata for".into(),
                zendo_id: metadata.zendo_id.clone(),
                sandbox,
                draft: args.draft.draft,
                yes: args.yes.yes,
            });
            let result = match confirmation {
                Ok(false) if !args.draft.draft => {
                    Ok("Update cancelled. No changes were made.".into())
                }
                Ok(yes) => {
                    args.yes.yes = yes;
                    create_session(Some(&metadata), sandbox)
                        .and_then(|session| update(session, args, &metadata))
                }
                Err(err) => Err(err),
            };

            match result {
                Ok(message) => println!("{message}"),
                Err(err) => {
                    eprintln!("Error: {err}");
                    return ExitCode::FAILURE;
                }
            }
        }
    }

    ExitCode::SUCCESS
}

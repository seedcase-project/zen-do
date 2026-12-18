use crate::deposit::Deposit;
use crate::metadata::read_metadata;
use crate::session::zenodo_host;
use clap::Args;
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;

pub mod discard;
pub mod init;
pub mod list;
pub mod publish;
pub mod set_version;
pub mod sync;
pub mod update;

#[derive(Args, Debug)]
pub struct DraftArg {
    /// Whether to save the deposit as a draft without publishing it.
    #[arg(long, short, default_value_t = false)]
    pub draft: bool,
}

#[derive(Args, Debug)]
pub struct YesArg {
    /// Publish without prompting, unless `--draft` is set.
    #[arg(long)]
    pub yes: bool,
}

#[derive(Args, Debug)]
pub struct GetArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    #[command(flatten)]
    pub sandbox: SandboxArg,
}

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

/// Inputs for confirming publication before contacting Zenodo.
pub struct ConfirmPublishArgs {
    /// The start of the prompt, e.g. "Publish" or "Update and publish metadata
    /// for".
    pub action: String,
    pub metadata_path: PathBuf,
    pub sandbox: bool,
    pub draft: bool,
    pub yes: bool,
}

/// Returns whether publication is authorized, prompting if needed.
///
/// `--draft` skips the prompt and returns `false` even if `--yes` is set.
/// Otherwise `--yes` authorizes publication without prompting.
///
/// # Errors
///
/// Returns an error if reading the metadata, flushing stdout, or reading the
/// reply fails.
pub fn confirm_publish(args: ConfirmPublishArgs) -> Result<bool, Box<dyn Error>> {
    let ConfirmPublishArgs {
        action,
        metadata_path,
        sandbox,
        draft,
        yes,
    } = args;
    if draft {
        return Ok(false);
    }
    if yes {
        return Ok(true);
    }

    let zendo_id = read_metadata(&metadata_path)?.zendo_id;
    let environment = if sandbox { "Zenodo sandbox" } else { "Zenodo" };
    print!(
        "{action} {environment} deposit with Zendo ID '{}'? [y/N] ",
        zendo_id.as_str()
    );
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    let answer = answer.trim();
    Ok(answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"))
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
    use crate::deposit::DepositState;
    use crate::test_utils::create_test_deposit;

    #[test]
    fn confirm_publish_skips_prompt_for_draft_and_yes() {
        let dir = tempfile::tempdir().unwrap();
        let metadata_path = dir.path().join(".zenodo.toml");
        let confirm = |draft, yes| {
            confirm_publish(ConfirmPublishArgs {
                action: "Publish".into(),
                metadata_path: metadata_path.clone(),
                sandbox: true,
                draft,
                yes,
            })
            .unwrap()
        };
        assert!(!confirm(true, false));
        assert!(!confirm(true, true));
        assert!(confirm(false, true));
    }

    #[test]
    fn confirm_publish_rejects_both_draft_yes_as_false_before_prompting() {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), "title = [").unwrap();

        let error = confirm_publish(ConfirmPublishArgs {
            action: "Publish".into(),
            metadata_path: file.path().to_path_buf(),
            sandbox: true,
            draft: false,
            yes: false,
        })
        .expect_err("false draft and yes used, should fail before prompting");

        assert!(error.is::<toml::de::Error>());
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
                true,
            ),
            "https://sandbox.zenodo.org/deposit/1"
        );
    }
}

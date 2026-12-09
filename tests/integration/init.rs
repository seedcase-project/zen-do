
use assert_cmd::Command;
use std::fs;
use tempfile::tempdir;

const EXPECTED_CONTENTS: &str = r#"# The title of the deposit.
title = ""

# Optional version label of the deposit. Any string is accepted.
# version = ""

# The type of the deposit.
upload_type = ""

# This is a required ID for zen-do.
zendo_id = "<github-user>:<repo-name>:<output-type>"

# The creators of the deposit.
# The type containing the details of the creator/author of a Zenodo deposit.
[[creators]]
# The full name of the creator/author.
name = "your-name-here"

# The (primary) affiliation of the creator/author.
affiliation = ""

# The ORCID of the creator/author.
orcid = ""

# Identifiers related to the deposit.
# Model representing an identifier related to a Zenodo deposit.
[[related_identifiers]]
# The value of the identifier (meaning, the identifier itself).
identifier = ""

# The relationship between the deposit and the other piece of work
# identified by the identifier.
relation = ""

# The type of the work identified by the identifier.
resource_type = ""

# The scheme followed by the identifier.
# scheme = ""

"#;

#[test]
fn creates_file_in_default_directory() {
    let temp_dir = tempdir().unwrap();

    Command::cargo_bin("zen-do")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("init")
        .assert()
        .success();

    let file_path = temp_dir.path().join(".zenodo.toml");
    assert!(file_path.exists());
    let contents = fs::read_to_string(file_path).unwrap();
    assert_eq!(contents, EXPECTED_CONTENTS);
}

#[test]
fn creates_file_in_custom_directory() {
    let temp_dir = tempdir().unwrap();
    let custom_dir = temp_dir.path().join("custom");
    fs::create_dir(&custom_dir).unwrap();

    Command::cargo_bin("zen-do")
        .unwrap()
        .current_dir(temp_dir.path())
        .args(["init", "custom"])
        .assert()
        .success();

    let file_path = custom_dir.join(".zenodo.toml");
    assert!(file_path.exists());
    let contents = fs::read_to_string(file_path).unwrap();
    assert_eq!(contents, EXPECTED_CONTENTS);
}

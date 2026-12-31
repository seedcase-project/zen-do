use assert_cmd::Command;
use predicates::prelude::*;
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

# Open license for the deposit. Currently only supports MIT, Apache, and CC
# licenses.
license = "cc-by-4.0"

# The description of the deposit.
description = ""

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

# The relationship between the deposit and the other piece of work identified by
# the identifier.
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
        .success()
        .stdout(predicate::str::contains(
            "Created an empty `.zenodo.toml` file.",
        ));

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
        .success()
        .stdout(predicate::str::contains(
            "Created an empty `.zenodo.toml` file.",
        ));

    let file_path = custom_dir.join(".zenodo.toml");
    assert!(file_path.exists());
    let contents = fs::read_to_string(file_path).unwrap();
    assert_eq!(contents, EXPECTED_CONTENTS);
}

#[test]
fn fails_if_path_points_to_file() {
    let temp_dir = tempdir().unwrap();
    let file = temp_dir.path().join("file.toml");
    fs::write(&file, "").unwrap();

    Command::cargo_bin("zen-do")
        .unwrap()
        .current_dir(temp_dir.path())
        .args(["init", "file.toml"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error:"));
}

#[test]
fn fails_if_directory_does_not_exist() {
    let temp_dir = tempdir().unwrap();

    Command::cargo_bin("zen-do")
        .unwrap()
        .current_dir(temp_dir.path())
        .args(["init", "custom"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error:"));
}

#[test]
fn fails_if_metadata_file_exists() {
    let temp_dir = tempdir().unwrap();
    let metadata_file = temp_dir.path().join(".zenodo.toml");
    let original_contents = "original contents";
    fs::write(&metadata_file, original_contents).unwrap();

    Command::cargo_bin("zen-do")
        .unwrap()
        .current_dir(temp_dir.path())
        .args(["init"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error:"));

    assert_eq!(
        fs::read_to_string(metadata_file).unwrap(),
        original_contents
    );
}

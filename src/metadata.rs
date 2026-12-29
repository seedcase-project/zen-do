// TODO: Add module documentation.

use serde::{Deserialize, Serialize};
use std::convert::TryFrom;
use std::error::Error;
use std::fs;
use std::path::Path;
use toml_example::TomlExample;

pub const EXAMPLE_METADATA: &str = r#"
title = "Random"
upload_type = "other"
license = "mit"

# This is a required ID for zen-do
zendo_id = "my-org:project:book"

description = "random"

[[creators]]
name = "Tip Top"
affiliation = "University"
orcid = "12345"

[[related_identifiers]]
identifier = "random"
relation = "isIdenticalTo"
resource_type = "test"
"#;

// TODO: Include a check that the URNs are unique, maybe by making a specific
// type for it?

// Create deserialize check for the zen-do urn:
#[derive(Debug, Deserialize, Serialize, PartialEq, Default, Clone)]
#[serde(try_from = "String")]
pub struct ZendoId(String);

impl TryFrom<String> for ZendoId {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let components: Vec<&str> = value.split(':').collect();

        if components.len() < 2 || components.iter().any(|part| part.is_empty()) {
            return Err(
                "The field `zendo_id` in the Zenodo TOML file must have at least two parts separated by a ´:´ (an example is given when using the `init` command).".into(),
            );
        }

        if components
            .iter()
            .any(|part| matches!(*part, "<github-user>" | "<repo-name>" | "<output-type>"))
        {
            return Err("The field `zendo_id` in the Zenodo TOML file cannot contain placeholder values (e.g., `<github-user>`). Please fill them in with actual values.".into());
        }

        let correct_characters = components.iter().all(|part| {
            part.chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == '.')
        });

        if !correct_characters {
            return Err("The field `zendo_id` in the Zenodo TOML file can only contain alphanumeric characters in addition to `-`, `_`, `.`. It will also contain `:` as a separator.".into());
        }

        Ok(Self(value))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Default, TomlExample)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    /// The title of the deposit.
    pub title: String,

    /// Optional version label of the deposit. Any string is accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    /// The type of the deposit.
    pub upload_type: UploadType,

    /// This is a required ID for zen-do.
    #[toml_example(default = "<github-user>:<repo-name>:<output-type>")]
    pub zendo_id: ZendoId,

    /// Open license for the deposit. Currently only supports MIT, Apache, and CC
    /// licenses.
    #[toml_example(default = "cc-by-4.0")]
    pub license: SupportedOpenLicense,

    // TODO: Don't allow empty vec, NonEmptyVec?
    /// The creators of the deposit.
    #[toml_example(default = creators, nesting)]
    pub creators: Vec<Creator>,

    /// The description of the deposit.
    pub description: String,

    /// Identifiers related to the deposit.
    #[toml_example(default = related_identifiers, nesting)]
    pub related_identifiers: Vec<RelatedIdentifier>,
}

impl ZendoId {
    const PREFIX: &str = "urn:zendo:";

    // Method that returns a reference to the inner string without copying it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn to_urn(&self) -> String {
        format!("{}{}", Self::PREFIX, self.0)
    }
}

/// The type containing the details of the creator/author of a Zenodo deposit.
#[derive(Debug, Deserialize, Serialize, PartialEq, Default, TomlExample)]
#[serde(deny_unknown_fields)]
pub struct Creator {
    /// The full name of the creator/author.
    #[toml_example(default = "your-name-here")]
    pub name: String,

    /// The (primary) affiliation of the creator/author.
    pub affiliation: String,

    /// The ORCID of the creator/author.
    pub orcid: String,
}

/// Model representing an identifier related to a Zenodo deposit.
#[derive(Debug, Deserialize, Serialize, PartialEq, Default, TomlExample)]
#[serde(try_from = "RelatedIdentifierCheck")]
pub struct RelatedIdentifier {
    /// The value of the identifier (meaning, the identifier itself).
    pub identifier: String,

    /// The relationship between the deposit and the other piece of work identified by
    /// the identifier.
    pub relation: RelatedIdentifierRelation,

    // TODO: Create a ResourceType enum.
    /// The type of the work identified by the identifier.
    pub resource_type: String,

    /// The scheme followed by the identifier.
    pub scheme: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub enum RelatedIdentifierRelation {
    IsCitedBy,
    Cites,
    IsSupplementTo,
    IsSupplementedBy,
    IsContinuedBy,
    Continues,
    IsDescribedBy,
    Describes,
    HasMetadata,
    IsMetadataFor,
    HasVersion,
    IsVersionOf,
    IsNewVersionOf,
    IsPreviousVersionOf,
    IsPartOf,
    HasPart,
    IsPublishedIn,
    IsReferencedBy,
    References,
    IsDocumentedBy,
    Documents,
    IsCompiledBy,
    Compiles,
    IsVariantFormOf,
    IsOriginalFormOf,
    IsIdenticalTo,
    IsAlternateIdentifier,
    IsReviewedBy,
    Reviews,
    IsDerivedFrom,
    #[default]
    IsSourceOf,
    Requires,
    IsRequiredBy,
    IsObsoletedBy,
    Obsoletes,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Default, Clone)]
#[serde(rename_all = "lowercase")]
pub enum UploadType {
    #[default]
    Publication,
    Poster,
    Presentation,
    Dataset,
    Image,
    Video,
    Software,
    Lesson,
    Physicalobject,
    Model,
    Workflow,
    Event,
    Other,
}

impl UploadType {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Publication => "publication",
            Self::Poster => "poster",
            Self::Presentation => "presentation",
            Self::Dataset => "dataset",
            Self::Image => "image",
            Self::Video => "video",
            Self::Software => "software",
            Self::Lesson => "lesson",
            Self::Physicalobject => "physicalobject",
            Self::Model => "model",
            Self::Workflow => "workflow",
            Self::Event => "event",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Default, Clone)]
pub enum SupportedOpenLicense {
    #[serde(rename = "cc-zero")]
    CcZero,
    #[default]
    #[serde(rename = "cc-by-4.0")]
    CcBy4_0,
    #[serde(rename = "cc-by-sa-4.0")]
    CcBySa4_0,
    #[serde(rename = "cc-by-nc-4.0")]
    CcByNc4_0,
    #[serde(rename = "cc-by-nc-sa-4.0")]
    CcByNcSa4_0,
    #[serde(rename = "mit")]
    Mit,
    #[serde(rename = "apache-2.0")]
    Apache2_0,
}

// Implements method to convert SupportedOpenLicense type to str
impl SupportedOpenLicense {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CcZero => "cc-zero",
            Self::CcBy4_0 => "cc-by-4.0",
            Self::CcBySa4_0 => "cc-by-sa-4.0",
            Self::CcByNc4_0 => "cc-by-nc-4.0",
            Self::CcByNcSa4_0 => "cc-by-nc-sa-4.0",
            Self::Mit => "mit",
            Self::Apache2_0 => "apache-2.0",
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelatedIdentifierCheck {
    pub identifier: String,
    pub relation: RelatedIdentifierRelation,
    pub resource_type: String,
    pub scheme: Option<String>,
}

// Users cannot manually set an "urn:zendo:..." identifiers
impl TryFrom<RelatedIdentifierCheck> for RelatedIdentifier {
    type Error = String;

    fn try_from(related_identifier: RelatedIdentifierCheck) -> Result<Self, Self::Error> {
        if related_identifier.identifier.starts_with(ZendoId::PREFIX)
            && related_identifier.relation == RelatedIdentifierRelation::IsIdenticalTo
        {
            return Err(
                "Manual setup of zen-do URN is not allowed. Please use the field `zendo_id` (an example is given when using the `init` command)."
                    .into(),
            );
        }

        Ok(Self {
            identifier: related_identifier.identifier,
            relation: related_identifier.relation,
            resource_type: related_identifier.resource_type,
            scheme: related_identifier.scheme,
        })
    }
}

// `Box<>` is a container to hold some unknown type of objects. It allocates on
// the heap, so we don't want to use this often, but reading is a good place for
// it.

// `dyn` is added by Rust analyzer/formatter, which is dynamically dispatched.
// The program can't determine the exact error type until runtime.

// TODO: Should this be `read_toml`? :thinking:

/// Reads the Zenodo TOML metadata file
///
/// # Arguments
///
/// - `path`: This is the path to the TOML file.
///
/// # Errors
///
/// Outputs a `Box` containing an error if the file couldn't be read correctly or if
/// the TOML couldn't be parsed, including if it contains unknown fields.
pub fn read_metadata(path: &Path) -> Result<Metadata, Box<dyn Error>> {
    // `&Path` is a borrowed immutable reference to a file on the system.

    // `?` means to grab any error types and output them as the `Result`.
    let content: String = fs::read_to_string(path)?;
    let metadata: Metadata = toml::from_str(&content)?;
    Ok(metadata)
}

/// Initiates a TOML file with comments and default Zenodo metadata.
///
/// # Arguments
///
/// - `path`: The path to the file to save the `metadata`.
///
/// # Errors
///
/// Errors when writing to file, such as if there is a problem with the file itself
/// or where it will be saved.
#[doc(hidden)]
pub fn write_metadata_example(path: &Path) -> Result<(), Box<dyn Error>> {
    let toml_str = Metadata::toml_example();
    fs::write(path, toml_str)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    // To import all code from above in this file.
    use super::*;

    #[test]
    fn parse_example() {
        let metadata: Result<Metadata, _> = toml::from_str(EXAMPLE_METADATA);
        // Uncomment to debug during testing.
        // println!("{:?}", metadata);
        assert!(metadata.is_ok())
    }

    fn assert_unknown_field_rejected(input: &str, field: &str) {
        let err = toml::from_str::<Metadata>(input).expect_err("unknown field should be rejected");
        assert!(
            err.message().contains(&format!("unknown field `{field}`")),
            "Unexpected error: {err}"
        );
    }

    #[test]
    fn rejects_unknown_top_level_field() {
        let input = format!("versions = \"1.0.0\"\n{EXAMPLE_METADATA}");
        assert_unknown_field_rejected(&input, "versions");
    }

    #[test]
    fn rejects_unknown_creator_field() {
        let input = EXAMPLE_METADATA.replacen(
            "[[creators]]",
            "[[creators]]\naffiliations = \"University\"",
            1,
        );
        assert_unknown_field_rejected(&input, "affiliations");
    }

    #[test]
    fn rejects_unknown_related_identifier_field() {
        let input = format!("{EXAMPLE_METADATA}\nschemes = \"doi\"");
        assert_unknown_field_rejected(&input, "schemes");
    }

    #[test]
    fn reading_metadata() {
        // TODO: Refactor to write to memory representation of writing, not
        // actual writing (less I/O in tests)?
        use std::io::Write;

        // `mut` since the file will be written to.
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(EXAMPLE_METADATA.as_bytes()).unwrap();

        let path = file.path().to_path_buf();
        let metadata = read_metadata(&path).unwrap();
        let expected: Metadata = toml::from_str(EXAMPLE_METADATA).unwrap();

        // Compare all because of `PartialEq`.
        assert_eq!(metadata, expected);
    }

    #[test]
    fn get_zendo_id() {
        let temp_dir = tempfile::tempdir().unwrap();
        let metadata_path = temp_dir.path().join(".zenodo.toml");

        std::fs::write(
            &metadata_path,
            r#"
        title = ""
        upload_type = "poster"
        zendo_id = "my-org:my-project"
        license = "mit"
        creators = []
        description = ""
        related_identifiers = []
        "#,
        )
        .unwrap();

        let metadata = read_metadata(metadata_path.as_path()).unwrap();

        let urn = metadata.zendo_id.as_str();

        assert_eq!(urn, "my-org:my-project");
    }

    #[test]
    fn zendo_id_character_space() {
        let temp_dir = tempfile::tempdir().unwrap();
        let metadata_path = temp_dir.path().join(".zenodo.toml");

        std::fs::write(
            &metadata_path,
            r#"
        title = ""
        upload_type = ""
        zendo_id = "my/org:my project"
        creators = []
        related_identifiers = []
        "#,
        )
        .unwrap();

        assert!(read_metadata(metadata_path.as_path()).is_err());
    }

    #[test]
    fn user_manually_setting_zendo_urn_related_identifier() {
        let temp_dir = tempfile::tempdir().unwrap();
        let metadata_path = temp_dir.path().join(".zenodo.toml");

        std::fs::write(
            &metadata_path,
            r#"
        title = ""
        upload_type = ""
        zendo_id = "my-org:my project"
        creators = []
        related_identifiers = [
            { identifier = "urn:zendo:my-org:my-project", relation = "isIdenticalTo", resource_type = "software", scheme = "urn" }
        ]
        "#,
        )
        .unwrap();

        let err = read_metadata(metadata_path.as_path()).unwrap_err();
        assert!(
            err.to_string().contains(
                "Manual setup of zen-do URN is not allowed. Please use the field `zendo_id`"
            ),
            "Unexpected error: {err}"
        );
    }
}

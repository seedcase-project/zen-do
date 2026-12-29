use crate::cli::MetadataPathArg;
use crate::metadata::read_metadata;
use crate::sync::{CitationCff, ZenodoJson, sync_format};
use clap::Args;
use std::error::Error;
use std::path::Path;

#[derive(clap::ValueEnum, Clone, Debug)]
pub enum ToFormats {
    ZenodoJson,
    CitationCff,
}

#[derive(Args, Debug)]
pub struct SyncArgs {
    #[command(flatten)]
    pub metadata_path: MetadataPathArg,

    /// The format to sync the metadata file to.
    #[arg(short, long, required = true)]
    pub to: ToFormats,
}

/// Syncs the metadata in the TOML file to other formats.
///
/// # Errors
///
/// Errors for reading the TOML file.
pub fn sync(args: &SyncArgs) -> Result<(), Box<dyn Error>> {
    let metadata_path = &args.metadata_path.metadata_path;
    let metadata = read_metadata(metadata_path)?;
    let parent = metadata_path.parent().unwrap_or(Path::new("."));

    match args.to {
        ToFormats::ZenodoJson => sync_format::<ZenodoJson>(&metadata, parent),
        ToFormats::CitationCff => sync_format::<CitationCff>(&metadata, parent),
    }
}

#[cfg(test)]
mod tests {
    // To import all code from above in this file.
    use super::*;
    use crate::metadata::{
        EXAMPLE_METADATA, Metadata, RelatedIdentifierRelation, SupportedOpenLicense, UploadType,
    };
    use crate::sync::{
        CffAuthor, CffIdentifier, CffIdentifierType, CffWorkType, CitationCff, FormatFileName,
        JsonCreator, JsonRelatedIdentifier,
    };
    use crate::test_utils::create_test_zenodo_toml;
    use std::path::PathBuf;
    use std::{collections::BTreeMap, fs};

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
        let (metadata_path, metadata) = create_test_zenodo_toml(temp_dir.path());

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
        let (zenodo_toml_path, metadata) = create_test_zenodo_toml(temp_dir.path());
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
        let (zenodo_toml_path, metadata) = create_test_zenodo_toml(temp_dir.path());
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
        let (zenodo_toml_path, metadata) = create_test_zenodo_toml(temp_dir.path());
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
        let (metadata_path, metadata) = create_test_zenodo_toml(temp_dir.path());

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
        let (metadata_path, metadata) = create_test_zenodo_toml(temp_dir.path());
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
        let (metadata_path, metadata) = create_test_zenodo_toml(temp_dir.path());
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
        let (metadata_path, metadata) = create_test_zenodo_toml(temp_dir.path());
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
        let (metadata_path, _) = create_test_zenodo_toml(temp_dir.path());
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
upload_type = "publication"
description = "Test description"
license = "mit"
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
upload_type = "publication"
license = "cc-by-nc-4.0"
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

    fn create_zenodo_json(
        temp_dir: &Path,
        extra: Option<BTreeMap<String, serde_json::Value>>,
    ) -> (PathBuf, ZenodoJson) {
        let zenodo_json_path = temp_dir.join(ZenodoJson::FILE_NAME);

        let zenodo_json = ZenodoJson {
            title: "Zenodo JSON Test Project".into(),
            version: Some("0.0.1".into()),
            license: SupportedOpenLicense::Mit.as_str().to_string(),
            upload_type: UploadType::Poster.as_str().to_string(),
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
        assert_eq!(zenodo_json.upload_type, metadata.upload_type.as_str());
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
            resource_type: metadata.upload_type.as_str().to_string(),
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

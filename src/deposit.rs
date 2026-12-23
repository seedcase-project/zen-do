use serde::{Deserialize, Serialize};

use crate::metadata::ZendoId;

// TODO: `created` and `modified` might be useful info for list. We could
// include them later.
/// A deposit as returned by the Zenodo API.
///
/// Only holds the fields zen-do uses. Any other fields in the response from
/// Zenodo are ignored when deserialising.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Deposit {
    /// Deposit identifier.
    pub id: u64,

    /// Digital Object Identifier, created by Zenodo.
    pub doi: Option<String>,

    /// State of the deposit.
    pub state: DepositState,

    /// Submission status. True if the deposit has been published. False
    /// otherwise.
    pub submitted: bool,

    /// Vector of deposit files.
    pub files: Vec<DepositFile>,

    /// Deposit metadata.
    pub metadata: DepositMetadata,

    /// Deposit links.
    pub links: DepositLinks,
}

/// A file attached to a deposit on Zenodo.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct DepositFile {
    /// Deposition file identifier.
    pub id: String,

    /// Name of the file.
    pub filename: String,
}

/// The deposit metadata as returned by Zenodo.
///
/// Not the same as `metadata::Metadata`, which holds what the user writes in
/// the `.zenodo.toml`. Fields are optional here because deposits that weren't
/// made by zen-do might not have them (e.g., empty drafts).
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DepositMetadata {
    /// Title of the deposit.
    pub title: Option<String>,

    /// Abstract or description of the deposit (allows HTML).
    pub description: Option<String>,

    /// Persistent identifiers of related publications and datasets.
    #[serde(default)] // If Zenodo leaves this field out, use an empty list instead of failing.
    pub related_identifiers: Vec<DepositRelatedIdentifier>,
}

/// An identifier that links the deposit to another piece of work, e.g., a paper
/// or another deposit.
///
/// Kept separate from `metadata::RelatedIdentifier`, which rejects the
/// `urn:zendo:` identifier that is stored here on Zenodo.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DepositRelatedIdentifier {
    /// Persistent identifier.
    pub identifier: String,

    /// Relationship to the deposit.
    pub relation: String,
}

/// The processing state of a deposit.
#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
#[serde(rename_all = "lowercase")]
pub enum DepositState {
    InProgress,
    Done,
    Error,
    Unsubmitted, // Not in Deposit doc, but shown in the Quickstart example.
}

/// Links Zenodo includes with a deposit. Only keeping the ones zen-do needs.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DepositLinks {
    /// URL of the deposit or record in the Zenodo web interface.
    pub html: Option<String>,

    /// URL to upload files to.
    pub bucket: Option<String>,

    /// URL of the newest draft of the deposit. Used after a new version has
    /// been created, because the Zenodo response returns the old version,
    /// not the new draft.
    pub latest_draft: Option<String>,
}

impl Deposit {
    /// Whether the deposit is identified by the given Zendo ID.
    ///
    /// This is the case if one of the related identifiers has both the Zendo
    /// ID's URN and the relation `isIdenticalTo`.
    pub(crate) fn has_zendo_id(&self, zendo_id: &ZendoId) -> bool {
        let urn = zendo_id.to_urn();

        self.metadata
            .related_identifiers
            .iter()
            .any(|related| related.identifier == urn && related.relation == "isIdenticalTo")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAFT_DEPOSIT: &str = r#"{
    "created": "2001-01-01T10:00:00",
    "files": [],
    "id": 1,
    "links": {
        "bucket": "https://zenodo.org/api/files/568377dd-daf8-4235-85e1-a56011ad454b",
        "latest_draft": "https://zenodo.org/api/deposit/depositions/542201",
        "self": "https://zenodo.org/api/deposit/depositions/542201"
    },
    "metadata": {"upload_type": "software"},
    "modified": "2020-01-01T10:00:00",
    "owner": 1,
    "record_id": 1,
    "state": "inprogress",
    "submitted": false
    }"#;

    const PUBLISHED_DEPOSIT: &str = r#"{
    "created": "2001-01-01T10:00:00",
    "files": [{"id": "abc-123", "filename": "report.pdf", "filesize": 100, "checksum": "x"}],
    "id": 2,
    "links": {
        "latest_draft": "https://zenodo.org/api/deposit/depositions/542201"
    },
    "doi": "10.5072/zenodo.542201",
    "metadata": {
        "title": "The published deposit title",
        "related_identifiers": [{"identifier": "urn:zendo:myorg:myproject:report", "relation": "isIdenticalTo", "scheme": "urn"}]
    },
    "modified": "2020-01-01T10:00:00",
    "owner": 1,
    "record_id": 1,
    "state": "done",
    "submitted": true,
    "title": "Another title that is not kept."
    }"#;

    #[test]
    fn test_parse_draft() {
        let deposit: Deposit =
            serde_json::from_str(DRAFT_DEPOSIT).expect("draft deposit should parse");

        assert!(deposit.files.is_empty());
        assert_eq!(deposit.id, 1);
        assert!(deposit.doi.is_none());
        assert!(deposit.links.bucket.is_some());
        assert!(deposit.metadata.title.is_none());
        assert!(deposit.metadata.related_identifiers.is_empty());
        assert!(matches!(deposit.state, DepositState::InProgress));
        assert!(!deposit.submitted);
    }

    #[test]
    fn test_parse_published() {
        let deposit: Deposit =
            serde_json::from_str(PUBLISHED_DEPOSIT).expect("published deposit should parse");
        let related = &deposit.metadata.related_identifiers[0];

        assert_eq!(deposit.files[0].filename, "report.pdf");
        assert_eq!(deposit.id, 2);
        assert!(deposit.links.bucket.is_none());
        assert!(deposit.links.latest_draft.is_some());
        assert_eq!(deposit.doi, Some("10.5072/zenodo.542201".to_string()));
        assert_eq!(
            deposit.metadata.title,
            Some("The published deposit title".to_string())
        );
        assert_eq!(related.identifier, "urn:zendo:myorg:myproject:report");
        assert_eq!(related.relation, "isIdenticalTo");
        assert!(matches!(deposit.state, DepositState::Done));
        assert!(deposit.submitted);
    }
}

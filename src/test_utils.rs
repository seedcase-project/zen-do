use crate::deposit::{
    Deposit, DepositLinks, DepositMetadata, DepositRelatedIdentifier, DepositState,
};
use crate::metadata::{Creator, Metadata, SupportedOpenLicense, UploadType, ZendoId};
use crate::metadata::{RelatedIdentifier, RelatedIdentifierRelation};
use crate::session::Session;
use crate::sync::ZenodoJson;
use httpmock::{Method, Mock, MockServer};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn create_test_zendo_id() -> ZendoId {
    ZendoId::try_from("test:test-project:test".to_string()).unwrap()
}

pub(crate) fn create_test_session(server: &MockServer, deposit: Option<Deposit>) -> Session {
    let mut session = Session::new(true, "test-token", None).unwrap();
    session.url = server.url(Session::API_PATH).parse().unwrap();
    session.zendo_id = Some(create_test_zendo_id());
    session.deposit = deposit;
    session
}

pub(crate) fn create_test_metadata() -> Metadata {
    Metadata {
        title: "Title".into(),
        version: Some("1.2.0".into()),
        upload_type: UploadType::Poster,
        license: SupportedOpenLicense::Mit,
        zendo_id: create_test_zendo_id(),
        creators: vec![Creator {
            name: "Jane Doe".into(),
            affiliation: "Test University".into(),
            orcid: "0000-0002-1825-0097".into(),
        }],
        description: "Description...".into(),
        related_identifiers: vec![],
    }
}

pub(crate) fn create_test_deposit_metadata() -> DepositMetadata {
    DepositMetadata {
        title: Some("Title".into()),
        description: Some("Description...".into()),
        related_identifiers: vec![DepositRelatedIdentifier {
            identifier: create_test_zendo_id().to_urn(),
            relation: "isIdenticalTo".into(),
        }],
    }
}

pub(crate) fn create_test_deposit(state: DepositState, submitted: bool) -> Deposit {
    Deposit {
        id: 1,
        doi: None,
        state,
        submitted,
        files: vec![],
        metadata: create_test_deposit_metadata(),
        links: DepositLinks {
            html: None,
            bucket: None,
            latest_draft: None,
        },
    }
}

pub(crate) fn mock_any(server: &MockServer) -> Mock<'_> {
    server.mock(|when, then| {
        when.any_request();
        then.status(500);
    })
}

pub(crate) fn mock_discard(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
    server.mock(|when, then| {
        when.method(Method::POST)
            .path(format!("{}/1/actions/discard", Session::API_PATH))
            .header("authorization", "Bearer test-token");
        then.status(error_code.unwrap_or(204));
    })
}

pub(crate) fn mock_create_deposit(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
    let request_body = serde_json::json!({
        "metadata": ZenodoJson::from(&create_test_metadata())
    });
    let deposit = Deposit {
        links: DepositLinks {
            bucket: Some(server.url(TEST_BUCKET_URL)),
            latest_draft: None,
            html: None,
        },
        ..create_test_deposit(DepositState::Unsubmitted, false)
    };
    let response_body = serde_json::to_string(&deposit).unwrap();

    server.mock(|when, then| {
        when.method(Method::POST)
            .path(Session::API_PATH)
            .header("authorization", "Bearer test-token")
            .json_body(request_body);
        then.status(error_code.unwrap_or(201)).body(response_body);
    })
}

pub(crate) const TEST_BUCKET_URL: &str = "/api/files/68fe9087-7799-8734-a8a1-4f9b82baa3b0";

pub(crate) fn mock_upload_file(
    server: &MockServer,
    file_name: String,
    file_contents: String,
    error_code: Option<u16>,
) -> Mock<'_> {
    server.mock(|when, then| {
        when.method(Method::PUT)
            .path(format!("{TEST_BUCKET_URL}/{file_name}"))
            .header("authorization", "Bearer test-token")
            .body(file_contents);
        then.status(error_code.unwrap_or(201));
    })
}

pub(crate) fn mock_delete_file(
    server: &MockServer,
    file_id: String,
    error_code: Option<u16>,
) -> Mock<'_> {
    server.mock(|when, then| {
        when.method(Method::DELETE)
            .path(format!("{}/1/files/{}", Session::API_PATH, file_id))
            .header("authorization", "Bearer test-token");
        then.status(error_code.unwrap_or(204));
    })
}

pub(crate) fn mock_update(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
    let request_body = serde_json::json!({
        "metadata": ZenodoJson::from(&create_test_metadata())
    });
    let response_body =
        serde_json::to_string(&create_test_deposit(DepositState::InProgress, true)).unwrap();

    server.mock(|when, then| {
        when.method(Method::PUT)
            .path(format!("{}/1", Session::API_PATH))
            .header("authorization", "Bearer test-token")
            .json_body(request_body);
        then.status(error_code.unwrap_or(200)).body(response_body);
    })
}

pub(crate) fn mock_publish(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
    let response_body =
        serde_json::to_string(&create_test_deposit(DepositState::Done, true)).unwrap();

    server.mock(|when, then| {
        when.method(Method::POST)
            .path(format!("{}/1/actions/publish", Session::API_PATH))
            .header("authorization", "Bearer test-token")
            .body("");
        then.status(error_code.unwrap_or(202)).body(response_body);
    })
}

pub(crate) fn mock_new_version(
    server: &MockServer,
    deposit_id: u64,
    new_deposit: Deposit,
) -> Mock<'_> {
    server.mock(move |when, then| {
        when.method(Method::POST)
            .path(format!(
                "{}/{deposit_id}/actions/newversion",
                Session::API_PATH
            ))
            .header("authorization", "Bearer test-token")
            .body("");
        then.status(201).json_body_obj(&new_deposit);
    })
}

pub(crate) fn create_test_zenodo_toml(temp_dir: &Path) -> (PathBuf, Metadata) {
    let metadata_path = temp_dir.join(".zenodo.toml");

    let metadata = Metadata {
        title: "Test Project".into(),
        version: None,
        license: SupportedOpenLicense::Mit,
        upload_type: UploadType::Dataset,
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

pub(crate) fn create_test_file(dir: &Path, name: &str, contents: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    fs::write(&path, contents).unwrap();
    path
}

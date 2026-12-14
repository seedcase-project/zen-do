use crate::deposit::{
    Deposit, DepositLinks, DepositMetadata, DepositRelatedIdentifier, DepositState,
};
use crate::metadata::ZendoId;
use crate::session::Session;
use httpmock::{Method, Mock, MockServer};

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

pub(crate) fn create_test_deposit(state: DepositState, submitted: bool) -> Deposit {
    Deposit {
        id: 1,
        doi: None,
        state,
        submitted,
        files: vec![],
        metadata: DepositMetadata {
            title: None,
            description: None,
            related_identifiers: vec![DepositRelatedIdentifier {
                identifier: create_test_zendo_id().to_urn(),
                relation: "isIdenticalTo".into(),
            }],
        },
        links: DepositLinks {
            bucket: None,
            latest_draft: None,
        },
    }
}

pub(crate) fn mock_discard(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
    server.mock(|when, then| {
        when.method(Method::POST)
            .path(format!("{}/1/actions/discard", Session::API_PATH))
            .header("authorization", "Bearer test-token");
        then.status(error_code.unwrap_or(204));
    })
}

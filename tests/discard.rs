use httpmock::{Method, Mock, MockServer};
use zen_do::cli::discard;
use zen_do::deposit::{Deposit, DepositLinks, DepositMetadata, DepositState};
use zen_do::metadata::ZendoId;
use zen_do::session::Session;

fn create_session(server: &MockServer, deposit: Option<Deposit>) -> Session {
    let mut session = Session::new(true, "test-token", None).unwrap();
    session.url = server.url(Session::API_PATH).parse().unwrap();
    session.zendo_id = Some(ZendoId::try_from("test:test-project:test".to_string()).unwrap());
    session.deposit = deposit;
    session
}

fn create_deposit(state: DepositState, submitted: bool) -> Deposit {
    Deposit {
        id: 1,
        doi: None,
        state,
        submitted,
        files: vec![],
        metadata: DepositMetadata {
            title: None,
            description: None,
            related_identifiers: vec![],
        },
        links: DepositLinks {
            bucket: None,
            latest_draft: None,
        },
    }
}

fn mock_discard(server: &MockServer) -> Mock<'_> {
    server.mock(|when, then| {
        when.method(Method::POST)
            .path(format!("{}/1/actions/discard", Session::API_PATH))
            .header("authorization", "Bearer test-token");
        then.status(204);
    })
}

#[test]
fn discards_draft_changes() {
    let server = MockServer::start();
    let session = create_session(
        &server,
        Some(create_deposit(DepositState::InProgress, true)),
    );
    let mock_discard = mock_discard(&server);

    let message = discard(session).unwrap();

    mock_discard.assert();
    assert!(message.contains("Discarded draft changes"));
}

#[test]
fn deletes_unpublished_draft() {
    let server = MockServer::start();
    let session = create_session(
        &server,
        Some(create_deposit(DepositState::Unsubmitted, false)),
    );
    let mock_discard = mock_discard(&server);

    let message = discard(session).unwrap();

    mock_discard.assert();
    assert!(message.contains("Deleted unpublished draft"));
}

#[test]
fn no_action_if_deposit_not_found() {
    let server = MockServer::start();
    let session = create_session(&server, None);
    let mock_discard = mock_discard(&server);

    let message = discard(session).unwrap();

    mock_discard.assert_calls(0);
    assert_eq!(
        message,
        "No deposit found with zen-do ID test:test-project:test, nothing to discard."
    );
}

#[test]
fn no_action_if_deposit_not_draft() {
    let server = MockServer::start();
    let session = create_session(&server, Some(create_deposit(DepositState::Done, true)));
    let mock_discard = mock_discard(&server);

    let message = discard(session).unwrap();

    mock_discard.assert_calls(0);
    assert_eq!(message, "Deposit is not a draft and cannot be discarded.");
}

#[test]
fn error_if_deposit_in_error_state() {
    let server = MockServer::start();
    let session = create_session(&server, Some(create_deposit(DepositState::Error, false)));
    let mock_discard = mock_discard(&server);

    let error = discard(session).unwrap_err();

    mock_discard.assert_calls(0);
    assert_eq!(
        error.to_string(),
        "Deposit is in an error state and cannot be discarded."
    );
}

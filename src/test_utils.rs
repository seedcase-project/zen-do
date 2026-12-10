use crate::deposit::{Deposit, DepositLinks, DepositMetadata, DepositState};
use crate::metadata::ZendoId;
use crate::session::Session;
use httpmock::MockServer;

pub fn create_session(server: &MockServer, deposit: Option<Deposit>) -> Session {
    let mut session = Session::new(true, "test-token", None).unwrap();
    session.url = server.url(Session::API_PATH).parse().unwrap();
    session.zendo_id = Some(ZendoId::try_from("test:test-project:test".to_string()).unwrap());
    session.deposit = deposit;
    session
}

pub fn create_deposit(state: DepositState, submitted: bool) -> Deposit {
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

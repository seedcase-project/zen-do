use crate::deposit::{Deposit, DepositState};
use crate::get_token::get_token;
use crate::metadata::{Metadata, ZendoId, read_metadata};
use crate::sync::ZenodoJson;
use reqwest::header;
use std::error::Error;
use std::path::Path;

/// Zenodo session.
///
/// Holds everything needed to connect to Zenodo, send a request, and keep the
/// details from the response. Used with [`reqwest`](https://docs.rs/reqwest/latest/reqwest/)
/// to build and send requests to the Zenodo API.
///
/// Requests are synchronous because `zen-do` sends few, simple requests,
/// so it doesn't need any `async` structures.
pub struct Session {
    /// Headers sent with each request, including the authorization token.
    pub headers: header::HeaderMap,

    /// Zenodo depositions endpoint, for either production or the sandbox.
    pub url: reqwest::Url,

    /// Blocking client, reused for each request to Zenodo.
    pub connection: reqwest::blocking::Client,

    /// The deposit's Zendo ID. `None` if no ID was given.
    pub zendo_id: Option<ZendoId>,

    /// The deposit from Zenodo. `None` if it hasn't been fetched or
    /// wasn't found. Note that `files` is empty for drafts, because Zenodo's
    /// search doesn't include them.
    pub deposit: Option<Deposit>,
}

impl Session {
    pub const API_PATH: &str = "/api/deposit/depositions";

    /// Creates a new session for sending requests to Zenodo.
    ///
    /// Sets up the authorisation header, the depositions URL, and a reusable
    /// connection/client. If a `zendo_id` is given, it also gets the matching
    /// deposit from Zenodo. Without a `zendo_id`, no request is sent and
    /// `deposit` is `None`.
    ///
    /// # Arguments
    ///
    /// - `sandbox` (`bool`) - Whether to use the Zenodo sandbox or the real
    ///   Zenodo API.
    /// - `token` (`&str`) - The Zenodo personal access token.
    /// - `zendo_id` (`Option<ZendoId>`) - The Zendo ID of the deposit, if any.
    ///
    /// # Errors
    ///
    /// Errors if the token can't be used as a header value. If a `ZendoId` is
    /// given, it also errors if the request to Zenodo fails, if Zenodo responds
    /// with an error status, if the response can't be parsed as a vector of
    /// deposits, or if more than one deposit matches the Zendo ID.
    pub fn new(
        sandbox: bool,
        token: &str,
        zendo_id: Option<ZendoId>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut authorization_value = header::HeaderValue::from_str(&format!("Bearer {token}"))?;
        // Mark that the header represents sensitive information.
        authorization_value.set_sensitive(true);

        let mut headers = header::HeaderMap::new();
        headers.insert(header::AUTHORIZATION, authorization_value);
        headers.insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json"),
        );

        let host = if sandbox { "sandbox.zenodo" } else { "zenodo" };
        let url = reqwest::Url::parse(&format!("https://{host}.org{}", Self::API_PATH))?;

        let mut session = Session {
            headers,
            url,
            connection: reqwest::blocking::Client::new(),
            zendo_id,
            deposit: None,
        };

        session.get_deposit()?;

        Ok(session)
    }

    /// Opens the current deposit for editing, or keeps its existing draft.
    ///
    /// Stores the editable draft returned by Zenodo in `Session.deposit`.
    ///
    /// # Errors
    ///
    /// Returns an error if no deposit is loaded, the edit request fails, or
    /// Zenodo returns an failed status response or a different deposit ID.
    pub fn as_draft(&mut self) -> Result<&mut Self, Box<dyn Error>> {
        if self.is_draft() {
            return Ok(self);
        }

        let id = self
            .deposit
            .as_ref()
            .ok_or("Needs a Zenodo deposit, but none is found. Use `get_deposit()` first.")?
            .id;
        let response = self
            .connection
            .post(format!("{}/{id}/actions/edit", self.url))
            .headers(self.headers.clone())
            .send()?
            .error_for_status()?;

        let draft: Deposit = serde_json::from_str(&response.text()?)?;
        if draft.id != id {
            return Err("Zenodo returned an unexpected deposit ID.".into());
        }
        self.deposit = Some(draft);
        Ok(self)
    }

    /// Updates the metadata, but not the files, of the current draft on Zenodo.
    ///
    /// The contents of the TOML file completely overwrite any changes made
    /// through the Zenodo website/API.
    ///
    /// # Errors
    ///
    /// Returns an error if no draft is loaded, the update request fails, or
    /// Zenodo returns an failed status response or a different deposit ID.
    pub fn update_deposit(&mut self, metadata: &Metadata) -> Result<&mut Self, Box<dyn Error>> {
        if !self.is_draft() {
            return Err("A draft deposit is required to update its metadata.".into());
        }

        let id = self
            .deposit
            .as_ref()
            .ok_or("Needs a Zenodo deposit, but none is found. Use `get_deposit()` first.")?
            .id;
        let body = serde_json::json!({ "metadata": ZenodoJson::from(metadata) });
        let response = self
            .connection
            .put(format!("{}/{id}", self.url))
            .headers(self.headers.clone())
            .body(body.to_string())
            .send()?
            .error_for_status()?;

        let updated: Deposit = serde_json::from_str(&response.text()?)?;
        if updated.id != id {
            return Err("Zenodo returned an unexpected deposit ID.".into());
        }
        self.deposit = Some(updated);
        Ok(self)
    }

    /// Publishes the current draft and stores the resulting record.
    ///
    /// # Errors
    ///
    /// Returns an error if no draft is loaded, the publish request fails, or
    /// Zenodo returns an failed status response or a different deposit ID.
    pub fn publish_deposit(&mut self) -> Result<(), Box<dyn Error>> {
        if !self.is_draft() {
            return Err("A draft deposit is required to publish its changes.".into());
        }

        let id = self
            .deposit
            .as_ref()
            .ok_or("Needs a Zenodo deposit, but none is found. Use `get_deposit()` first.")?
            .id;
        let response = self
            .connection
            .post(format!("{}/{id}/actions/publish", self.url))
            .headers(self.headers.clone())
            .send()?
            .error_for_status()?;

        let published: Deposit = serde_json::from_str(&response.text()?)?;
        if published.id != id {
            return Err("Zenodo returned an unexpected deposit ID.".into());
        }
        self.deposit = Some(published);
        Ok(())
    }

    /// Gets the deposit on Zenodo that matches the `ZendoId`.
    ///
    /// Sends a GET request using [reqwest](https://docs.rs/reqwest/latest/reqwest/)
    /// to search for deposits (including drafts) with the `ZendoId` in their
    /// `related_identifiers`, and keeps those where the relation is
    /// `isIdenticalTo`. Deserialises the Zenodo JSON response to a vector
    /// of [`Deposit`]s. If one deposit is found, it is stored in `deposit`.
    /// If none is found, the `deposit` is `None`.
    ///
    /// If the deposit is a draft, the draft is stored.
    /// If the deposit has been published, the published record is stored.
    /// If the deposit has been published and there's a new draft of it, the new
    /// draft is stored. If the deposit has been published several times,
    /// the newest version is stored.
    ///
    /// # Errors
    ///
    /// Errors if the request to Zenodo fails, if Zenodo responds with an error
    /// status (e.g., because of a wrong token), if the response can't be
    /// parsed as a vector of deposits, or if more than one deposit matches the
    /// `ZendoId`.
    pub fn get_deposit(&mut self) -> Result<&mut Self, Box<dyn Error>> {
        // See https://help.zenodo.org/guides/search/ for a guide to searching.
        let Some(zendo_id) = &self.zendo_id else {
            return Ok(self);
        };

        let query = format!("related.identifier:\"{}\"", zendo_id.to_urn());

        let response = self
            .connection
            .get(self.url.clone())
            .headers(self.headers.clone())
            .query(&[("q", &query)])
            .send()?
            .error_for_status()?;

        let mut deposits: Vec<Deposit> = serde_json::from_str(&response.text()?)?;

        // I couldn't get Zenodo's search to only get deposits with a specific
        // identifier *and* a specific relation, so I check the relation here
        // instead.
        deposits.retain(|deposit| deposit.has_zendo_id(zendo_id));

        self.deposit = match deposits.len() {
            0 => None,
            // remove(0) removes and returns the first element and gives us ownership of it.
            // `self.deposit` needs ownership. If we used `get(0)``, it would return a reference.
            1 => Some(deposits.remove(0)),
            n => {
                return Err(format!(
                    "Found {n} deposits on Zenodo with the Zendo ID '{}'. Expected 0 or 1.",
                    zendo_id.as_str()
                )
                .into());
            }
        };

        Ok(self)
    }

    /// Checks whether the deposit is a draft.
    ///
    /// Returns `true` if the deposit is in the `InProgress` or `Unsubmitted`
    /// state, and `false` otherwise, including if the session has no deposit.
    #[must_use]
    pub fn is_draft(&self) -> bool {
        match &self.deposit {
            Some(deposit) => {
                deposit.state == DepositState::InProgress
                    || deposit.state == DepositState::Unsubmitted
            }
            None => false,
        }
    }

    /// Gets the session's Zendo ID as a string.
    ///
    /// Returns `"N/A"` if the session has no Zendo ID. Useful for
    /// messages shown to the user.
    #[must_use]
    pub fn zendo_id_as_str(&self) -> &str {
        self.zendo_id.as_ref().map_or("N/A", ZendoId::as_str)
    }

    /// Discards the deposit draft.
    ///
    /// Sends a POST request to Zenodo to discard the draft. If the request
    /// succeeds, sets `deposit` on the session to `None`.
    ///
    /// If the deposit has not been published, it will be deleted on Zenodo.
    /// If the deposit has been published, any unpublished changes to it will be
    /// discarded on Zenodo.
    ///
    /// Does nothing if no deposit is stored in the session.
    ///
    /// # Errors
    ///
    /// Errors if the request to Zenodo fails or if Zenodo responds with an
    /// error status.
    pub fn discard_deposit(&mut self) -> Result<&mut Self, Box<dyn Error>> {
        let Some(deposit) = &self.deposit else {
            return Ok(self);
        };

        self.connection
            .post(format!("{}/{}/actions/discard", self.url, deposit.id))
            .headers(self.headers.clone())
            .send()?
            .error_for_status()?;

        self.deposit = None;

        Ok(self)
    }
}

/// Creates a session.
///
/// # Errors
///
/// Errors if reading the metadata file or the token fails, or if the session
/// couldn't be initialised.
pub fn create_session(metadata_path: &Path, sandbox: bool) -> Result<Session, Box<dyn Error>> {
    let zendo_id = read_metadata(metadata_path)?.zendo_id;
    let token = get_token(sandbox)?;
    Session::new(sandbox, &token, Some(zendo_id.clone()))
}

#[cfg(test)]
mod tests {
    use crate::get_token::get_token;

    use super::*;
    use crate::deposit::{DepositLinks, DepositMetadata};
    use httpmock::{
        Method::{GET, POST, PUT},
        MockServer,
    };
    use serde_json::json;

    const PATH: &str = "/api/deposit/depositions";

    // Simplified Zenodo search responses with 0, 1, and 2 deposits.
    const NO_DEPOSITS: &str = "[]";

    const ONE_DEPOSIT: &str = r#"[{
            "id": 1,
            "links": {},
            "files": [],
            "metadata": {"related_identifiers": [
                {"identifier": "urn:zendo:user:test:output", "relation": "isIdenticalTo"},
                {"identifier": "other", "relation": "IsPartOf"}
            ]},
            "state": "inprogress",
            "submitted": false
        }]"#;

    const TWO_DEPOSITS: &str = r#"[{
            "id": 1,
            "links": {},
            "files": [],
            "metadata": {"related_identifiers": [{"identifier": "urn:zendo:user:test:output", "relation": "isIdenticalTo"}]},
            "state": "inprogress",
            "submitted": false
        },
        {
            "id": 2,
            "links": {},
            "files": [],
            "metadata": {"related_identifiers": [{"identifier": "urn:zendo:user:test:output", "relation": "isIdenticalTo"}]},
            "state": "done",
            "submitted": true
        }]"#;

    const DEPOSIT_OTHER_RELATION: &str = r#"[{
            "id": 1,
            "links": {},
            "files": [],
            "metadata": {"related_identifiers": [
                {"identifier": "urn:zendo:user:test:output", "relation": "isReferencedBy"},
                {"identifier": "other", "relation": "isIdenticalTo"}
            ]},
            "state": "inprogress",
            "submitted": false
        }]"#;

    // Mock session with test URL.
    fn mock_session(server: &MockServer) -> Session {
        let mut session = Session::new(true, "my_token", None).expect("Ok session");
        session.url = reqwest::Url::parse(&server.url(PATH)).expect("ok URL");

        session
    }

    // Session with a specific local deposit, without making an API request.
    fn create_session(deposit: Option<Deposit>) -> Session {
        Session {
            headers: header::HeaderMap::new(),
            url: reqwest::Url::parse("https://test").expect("ok URL"),
            connection: reqwest::blocking::Client::new(),
            zendo_id: None,
            deposit,
        }
    }

    fn create_deposit(state: DepositState) -> Deposit {
        Deposit {
            id: 1,
            doi: None,
            state,
            submitted: false,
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

    fn test_zendoid() -> ZendoId {
        ZendoId::try_from("user:test:output".to_string()).expect("ok Zendo ID")
    }

    #[test]
    fn new_session_without_zendo_id() {
        let session = Session::new(false, "my_token", None).expect("Ok session");

        assert!(session.headers[header::AUTHORIZATION].is_sensitive());
        assert_eq!(session.headers[header::AUTHORIZATION], "Bearer my_token");
        assert_eq!(
            session.url.as_str(),
            "https://zenodo.org/api/deposit/depositions"
        );
        assert!(session.zendo_id.is_none());
        assert!(session.deposit.is_none());
    }

    #[test]
    fn new_sandbox_session_without_zendo_id() {
        let session = Session::new(true, "my_token", None).expect("Ok session");

        assert_eq!(
            session.url.as_str(),
            "https://sandbox.zenodo.org/api/deposit/depositions"
        );
    }

    #[test]
    fn new_session_rejects_invalid_token() {
        assert!(Session::new(true, "bad\ntoken", None).is_err());
    }

    #[test]
    fn get_deposit_sends_the_expected_request() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path(PATH)
                .header("authorization", "Bearer my_token")
                .query_param("q", "related.identifier:\"urn:zendo:user:test:output\"");
            then.status(200).body(NO_DEPOSITS);
        });

        let mut session = mock_session(&server);
        session.zendo_id = Some(test_zendoid());
        let result = session.get_deposit();

        // Ensure the mock received exactly one matching request.
        mock.assert();

        // get_deposit returns an "Ok" session, not an error.
        assert!(result.is_ok());
    }

    #[test]
    fn get_deposit_with_no_match() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path(PATH);
            then.status(200).body(NO_DEPOSITS);
        });

        let mut session = mock_session(&server);
        session.zendo_id = Some(test_zendoid());
        let result = session.get_deposit();

        // Ensure the mock received exactly one matching request.
        mock.assert();

        // get_deposit returns an "Ok" session, not an error.
        assert!(result.is_ok());
    }

    #[test]
    fn get_deposit_with_one_match() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path(PATH);
            then.status(200).body(ONE_DEPOSIT);
        });

        let mut session = mock_session(&server);
        session.zendo_id = Some(test_zendoid());
        session.get_deposit().expect("Ok session");

        // Ensure the mock received exactly one matching request.
        mock.assert();

        let deposit = session.deposit.expect("Session has deposit");
        assert_eq!(deposit.id, 1);
    }

    #[test]
    fn get_deposit_fails_with_two_matches() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path(PATH);
            then.status(200).body(TWO_DEPOSITS);
        });

        let mut session = mock_session(&server);
        session.zendo_id = Some(test_zendoid());
        let result = session.get_deposit();

        // Ensure the mock received exactly one matching request.
        mock.assert();

        let error = result.err().expect("two matches should error");

        assert!(error.to_string().contains("Found 2 deposits"));
    }

    #[test]
    fn get_deposit_fails_with_error_status() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path(PATH);
            then.status(403).body(ONE_DEPOSIT);
        });

        let mut session = mock_session(&server);
        session.zendo_id = Some(test_zendoid());
        let result = session.get_deposit();

        // Ensure the mock received exactly one matching request.
        mock.assert();

        let error = result.err().expect("403 should error");
        assert!(error.to_string().contains("403 Forbidden"));
    }

    #[test]
    fn get_deposit_fails_with_non_json_response() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path(PATH);
            then.status(200).body("not a json response");
        });

        let mut session = mock_session(&server);
        session.zendo_id = Some(test_zendoid());
        let result = session.get_deposit();

        // Ensure the mock received exactly one matching request.
        mock.assert();

        let error = result.err().expect("non-json should error");
        assert!(error.is::<serde_json::Error>());
    }

    #[test]
    fn get_deposit_ignores_other_relation() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path(PATH);
            then.status(200).body(DEPOSIT_OTHER_RELATION);
        });

        let mut session = mock_session(&server);
        session.zendo_id = Some(test_zendoid());
        session.get_deposit().expect("Request succeeds");

        // Ensure the mock received exactly one matching request.
        mock.assert();
        assert!(session.deposit.is_none());
    }

    // Checks that the real API accepts our token and query and that the response
    // can be parsed. Needs exactly one deposit in the token's owner's sandbox
    // account with the related identifier "urn:zendo:user:test:output" and
    // relation "is identical to".
    #[test]
    #[ignore = "runs against the actual sandbox with the setup described in comments above."]
    fn get_deposit_against_real_sandbox_with_a_match() {
        let token = get_token(true).expect("Sandbox token is found");
        let session = Session::new(true, &token, Some(test_zendoid())).expect("new() succeeds.");

        // Check that a deposit is found and stored.
        assert!(session.deposit.is_some());
    }

    #[test]
    fn is_draft_false_without_deposit() {
        let session = create_session(None);
        assert!(!session.is_draft());
    }

    #[test]
    fn is_draft_false_deposit_published() {
        let session = create_session(Some(create_deposit(DepositState::Done)));
        assert!(!session.is_draft());
    }

    #[test]
    fn is_draft_false_deposit_error() {
        let session = create_session(Some(create_deposit(DepositState::Error)));
        assert!(!session.is_draft());
    }

    #[test]
    fn is_draft_true_deposit_in_progress() {
        let session = create_session(Some(create_deposit(DepositState::InProgress)));
        assert!(session.is_draft());
    }

    #[test]
    fn is_draft_true_deposit_unsubmitted() {
        let session = create_session(Some(create_deposit(DepositState::Unsubmitted)));
        assert!(session.is_draft());
    }

    #[test]
    fn as_draft_opens_a_record_for_editing_and_reuses_the_draft() {
        let server = MockServer::start();
        let edit = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{PATH}/1/actions/edit"))
                .header("authorization", "Bearer my_token")
                .body("");
            then.status(201).json_body(json!({
                "id": 1,
                "state": "inprogress",
                "submitted": true,
                "files": [],
                "links": {},
                "metadata": {}
            }));
        });
        let mut session = mock_session(&server);
        session.deposit = Some(Deposit {
            submitted: true,
            ..create_deposit(DepositState::Done)
        });

        session.as_draft().expect("open the record for editing");
        session.as_draft().expect("reuse the editable draft");

        edit.assert();
        assert!(session.is_draft());
    }

    #[test]
    fn update_deposit_replaces_metadata_and_sends_the_zendo_id() {
        let server = MockServer::start();
        let metadata: Metadata =
            toml::from_str(crate::metadata::EXAMPLE_METADATA).expect("should be a TOML fixture");
        let draft = json!({
            "id": 1,
            "state": "inprogress",
            "submitted": true,
            "files": [],
            "links": {},
            "metadata": {
                "title": "Original title",
                "description": "Original description",
                "notes": "Original notes",
                "version": "1.0"
            }
        });
        let read = server.mock(|when, then| {
            when.method(GET).path(format!("{PATH}/1"));
            then.status(200).json_body_obj(&draft);
        });
        // Expect only TOML-derived metadata: neither version nor notes is sent.
        let expected_metadata = json!({
            "title": "Random",
            "upload_type": "random",
            "description": "random",
            "creators": [{
                "name": "Tip Top",
                "affiliation": "University",
                "orcid": "12345"
            }],
            "related_identifiers": [
                {
                    "identifier": "random",
                    "relation": "isIdenticalTo",
                    "resource_type": "test"
                },
                {
                    "identifier": "urn:zendo:my-org:project:book",
                    "relation": "isIdenticalTo",
                    "resource_type": "random",
                    "scheme": "urn"
                }
            ]
        });
        let mut updated = draft.clone();
        updated["metadata"] = expected_metadata.clone();
        let put = server.mock(|when, then| {
            when.method(PUT)
                .path(format!("{PATH}/1"))
                .header("authorization", "Bearer my_token")
                .json_body(json!({ "metadata": expected_metadata }));
            then.status(200).json_body_obj(&updated);
        });
        let mut session = mock_session(&server);
        session.deposit = Some(serde_json::from_value(draft).expect("should be a draft fixture"));

        session.update_deposit(&metadata).expect("save the draft");

        read.assert_calls(0);
        put.assert();
        let saved = session.deposit.expect("updated deposit");
        assert_eq!(saved.metadata.title, Some(metadata.title));
        assert_eq!(saved.metadata.description, Some(metadata.description));
        assert!(saved.has_zendo_id(&metadata.zendo_id));
    }

    #[test]
    fn publish_deposit_stores_the_published_record() {
        let server = MockServer::start();
        let publish = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{PATH}/1/actions/publish"))
                .header("authorization", "Bearer my_token")
                .body("");
            then.status(202).json_body(json!({
                "id": 1,
                "state": "done",
                "submitted": true,
                "files": [],
                "links": {},
                "metadata": {}
            }));
        });
        let mut session = mock_session(&server);
        session.deposit = Some(create_deposit(DepositState::Unsubmitted));

        session.publish_deposit().expect("publish the draft");

        publish.assert();
        let record = session.deposit.expect("published record");
        assert_eq!(record.state, DepositState::Done);
        assert!(record.submitted);
    }

    #[test]
    fn publish_deposit_keeps_the_draft_when_the_request_fails() {
        let server = MockServer::start();
        let publish = server.mock(|when, then| {
            when.method(POST).path(format!("{PATH}/1/actions/publish"));
            then.status(500);
        });
        let mut session = mock_session(&server);
        session.deposit = Some(Deposit {
            submitted: true,
            ..create_deposit(DepositState::InProgress)
        });

        let error = session.publish_deposit().expect_err("publish should fail");

        publish.assert();
        assert_eq!(
            error
                .downcast_ref::<reqwest::Error>()
                .and_then(reqwest::Error::status),
            Some(reqwest::StatusCode::INTERNAL_SERVER_ERROR)
        );
        let draft = session
            .deposit
            .expect("failed publish should keep the draft");
        assert_eq!(draft.id, 1);
        assert_eq!(draft.state, DepositState::InProgress);
        assert!(draft.submitted);
    }

    #[test]
    fn discard_no_op_when_no_deposit() {
        let mut session = create_session(None);
        session.discard_deposit().expect("discard should not error");
        assert!(session.deposit.is_none());
    }

    #[test]
    fn discard_succeeds_when_deposit_exists() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{}/{}/actions/discard", PATH, 1));
            then.status(204);
        });
        let mut session = mock_session(&server);
        session.deposit = Some(create_deposit(DepositState::Unsubmitted));

        session.discard_deposit().expect("discard should succeed");

        mock.assert();
        assert!(session.deposit.is_none());
    }

    #[test]
    fn discard_fails_on_server_error() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{}/{}/actions/discard", PATH, 1));
            then.status(500);
        });
        let mut session = mock_session(&server);
        session.deposit = Some(create_deposit(DepositState::Unsubmitted));

        let result = session.discard_deposit();

        mock.assert();
        assert!(result.is_err());
    }
}

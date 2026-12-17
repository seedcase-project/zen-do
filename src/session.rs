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
    /// wasn't found. For drafts returned by Zenodo's search, `files` is empty.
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

    /// Creates an unpublished version of the current published deposit.
    ///
    /// Stores the new draft in `Session.deposit`. If Zenodo returns the
    /// original deposit instead, fetches the draft via `links.latest_draft`.
    /// The session keeps the original deposit until it has a new draft.
    ///
    /// # Errors
    ///
    /// Errors if no published deposit is loaded, either request fails, or
    /// Zenodo returns an unexpected deposit, draft URL, or draft.
    pub fn create_new_version(&mut self) -> Result<&mut Self, Box<dyn Error>> {
        let deposit = self
            .deposit
            .as_ref()
            .ok_or("Needs a Zenodo deposit, but none is found. Use `get_deposit()` first.")?;
        if deposit.state != DepositState::Done || !deposit.submitted {
            return Err("A published deposit is required to create a new version.".into());
        }
        let id = deposit.id;

        let response = self
            .connection
            .post(format!("{}/{id}/actions/newversion", self.url))
            .headers(self.headers.clone())
            .send()?
            .error_for_status()?;
        let version: Deposit = serde_json::from_str(&response.text()?)?;
        let draft = if version.id == id {
            let latest_draft = version
                .links
                .latest_draft
                .ok_or("Zenodo did not return a `latest_draft` link for the new version.")?;
            let draft_url = reqwest::Url::parse(&latest_draft)?;
            // Only send the Zenodo token to the same API environment.
            if draft_url.origin() != self.url.origin() {
                return Err("Zenodo returned a draft URL outside the session's API origin.".into());
            }

            let response = self
                .connection
                .get(draft_url)
                .headers(self.headers.clone())
                .send()?
                .error_for_status()?;
            serde_json::from_str(&response.text()?)?
        } else {
            version
        };
        if draft.id == id
            || draft.submitted
            || !matches!(
                draft.state,
                DepositState::InProgress | DepositState::Unsubmitted
            )
        {
            return Err("Zenodo did not return an unpublished draft for the new version.".into());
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
    use super::*;
    use crate::deposit::{DepositFile, DepositMetadata, DepositRelatedIdentifier};
    use crate::test_utils::{
        create_test_deposit, create_test_deposit_metadata, create_test_metadata,
        create_test_session, create_test_zendo_id, mock_discard,
    };
    use httpmock::{
        Method::{GET, POST, PUT},
        Mock, MockServer,
    };
    use serde_json;

    // Session with a specific local deposit, without making an API request.
    fn create_session_no_server(deposit: Option<Deposit>) -> Session {
        Session {
            headers: header::HeaderMap::new(),
            url: reqwest::Url::parse("https://test").expect("ok URL"),
            connection: reqwest::blocking::Client::new(),
            zendo_id: None,
            deposit,
        }
    }

    fn mock_get_deposits(server: &MockServer, deposits: Vec<Deposit>) -> Mock<'_> {
        server.mock(|when, then| {
            when.method(GET)
                .path(Session::API_PATH)
                .header("authorization", "Bearer test-token")
                .query_param(
                    "q",
                    format!("related.identifier:\"{}\"", create_test_zendo_id().to_urn()),
                );
            then.status(200)
                .body(serde_json::to_string(&deposits).unwrap());
        })
    }

    fn mock_edit(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
        let response_body =
            serde_json::to_string(&create_test_deposit(DepositState::InProgress, true)).unwrap();

        server.mock(|when, then| {
            when.method(POST)
                .path(format!("{}/1/actions/edit", Session::API_PATH))
                .header("authorization", "Bearer test-token")
                .body("");
            then.status(error_code.unwrap_or(201)).body(response_body);
        })
    }

    fn mock_new_version(server: &MockServer, latest_draft: Option<String>) -> Mock<'_> {
        let mut deposit = create_test_deposit(DepositState::Done, true);
        deposit.links.latest_draft = latest_draft;

        server.mock(|when, then| {
            when.method(POST)
                .path(format!("{}/1/actions/newversion", Session::API_PATH))
                .header("authorization", "Bearer test-token")
                .body("");
            then.status(201).json_body_obj(&deposit);
        })
    }

    fn mock_update(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
        let request_body = serde_json::json!({
            "metadata": ZenodoJson::from(&create_test_metadata())
        });
        let response_body =
            serde_json::to_string(&create_test_deposit(DepositState::InProgress, true)).unwrap();

        server.mock(|when, then| {
            when.method(PUT)
                .path(format!("{}/1", Session::API_PATH))
                .header("authorization", "Bearer test-token")
                .json_body(request_body);
            then.status(error_code.unwrap_or(200)).body(response_body);
        })
    }

    fn mock_publish(server: &MockServer, error_code: Option<u16>) -> Mock<'_> {
        let response_body =
            serde_json::to_string(&create_test_deposit(DepositState::Done, true)).unwrap();

        server.mock(|when, then| {
            when.method(POST)
                .path(format!("{}/1/actions/publish", Session::API_PATH))
                .header("authorization", "Bearer test-token")
                .body("");
            then.status(error_code.unwrap_or(202)).body(response_body);
        })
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
        let mut session = create_test_session(&server, None);
        let mock = mock_get_deposits(&server, vec![]);

        let result = session.get_deposit();

        // Ensure the mock received exactly one matching request.
        mock.assert();
        // get_deposit returns an "Ok" session, not an error.
        assert!(result.is_ok());
    }

    #[test]
    fn get_deposit_with_no_match() {
        let server = MockServer::start();
        let mut session = create_test_session(&server, None);
        let mock = mock_get_deposits(&server, vec![]);

        let result = session.get_deposit();

        // Ensure the mock received exactly one matching request.
        mock.assert();
        // get_deposit returns an "Ok" session, not an error.
        assert!(result.is_ok());
    }

    #[test]
    fn get_deposit_with_one_match() {
        let server = MockServer::start();
        let mut session = create_test_session(&server, None);
        let deposits: Vec<Deposit> = vec![create_test_deposit(DepositState::Done, true)];
        let mock = mock_get_deposits(&server, deposits);

        session.get_deposit().expect("Ok session");

        mock.assert();
        let deposit = session.deposit.expect("Session has deposit");
        assert_eq!(deposit.id, 1);
    }

    #[test]
    fn get_deposit_fails_with_two_matches() {
        let server = MockServer::start();
        let mut session = create_test_session(&server, None);
        let deposits: Vec<Deposit> = vec![
            create_test_deposit(DepositState::Done, true),
            create_test_deposit(DepositState::Done, true),
        ];
        let mock = mock_get_deposits(&server, deposits);

        let result = session.get_deposit();

        mock.assert();
        let error = result.err().expect("two matches should error");
        assert!(error.to_string().contains("Found 2 deposits"));
    }

    #[test]
    fn get_deposit_fails_with_error_status() {
        let server = MockServer::start();
        let mut session = create_test_session(&server, None);
        let mock = server.mock(|when, then| {
            when.method(GET).path(Session::API_PATH);
            then.status(403);
        });

        let result = session.get_deposit();

        mock.assert();
        let error = result.err().expect("403 should error");
        assert!(error.to_string().contains("403 Forbidden"));
    }

    #[test]
    fn get_deposit_fails_with_non_json_response() {
        let server = MockServer::start();
        let mut session = create_test_session(&server, None);
        let mock = server.mock(|when, then| {
            when.method(GET).path(Session::API_PATH);
            then.status(200).body("not a json response");
        });

        let result = session.get_deposit();

        mock.assert();
        let error = result.err().expect("non-json should error");
        assert!(error.is::<serde_json::Error>());
    }

    #[test]
    fn get_deposit_ignores_other_relation() {
        let server = MockServer::start();
        let mut session = create_test_session(&server, None);
        let mut deposit = create_test_deposit(DepositState::Done, true);
        deposit.metadata.related_identifiers[0].relation = "isReferencedBy".into();
        deposit
            .metadata
            .related_identifiers
            .push(DepositRelatedIdentifier {
                identifier: "other".into(),
                relation: "isIdenticalTo".into(),
            });
        let mock = mock_get_deposits(&server, vec![deposit]);

        session.get_deposit().expect("Request succeeds");

        // Ensure the mock received exactly one matching request.
        mock.assert();
        assert!(session.deposit.is_none());
    }

    #[test]
    fn is_draft_false_without_deposit() {
        let session = create_session_no_server(None);
        assert!(!session.is_draft());
    }

    #[test]
    fn is_draft_false_deposit_published() {
        let session = create_session_no_server(Some(create_test_deposit(DepositState::Done, true)));
        assert!(!session.is_draft());
    }

    #[test]
    fn is_draft_false_deposit_error() {
        let session =
            create_session_no_server(Some(create_test_deposit(DepositState::Error, false)));
        assert!(!session.is_draft());
    }

    #[test]
    fn is_draft_true_deposit_in_progress() {
        let session =
            create_session_no_server(Some(create_test_deposit(DepositState::InProgress, true)));
        assert!(session.is_draft());
    }

    #[test]
    fn is_draft_true_deposit_unsubmitted() {
        let session =
            create_session_no_server(Some(create_test_deposit(DepositState::Unsubmitted, false)));
        assert!(session.is_draft());
    }

    #[test]
    fn as_draft_opens_a_record_for_editing_and_reuses_the_draft() {
        let server = MockServer::start();
        let mut session =
            create_test_session(&server, Some(create_test_deposit(DepositState::Done, true)));
        let edit = mock_edit(&server, None);

        session.as_draft().expect("open the record for editing");
        session.as_draft().expect("reuse the editable draft");

        edit.assert();
        assert!(session.is_draft());
    }

    #[test]
    fn create_new_version_stores_the_draft_returned_by_the_post() {
        let server = MockServer::start();
        let mut session =
            create_test_session(&server, Some(create_test_deposit(DepositState::Done, true)));
        let mut draft = create_test_deposit(DepositState::Unsubmitted, false);
        draft.id = 2;
        let new_version = server.mock(|when, then| {
            when.method(POST)
                .path(format!("{}/1/actions/newversion", Session::API_PATH))
                .header("authorization", "Bearer test-token")
                .body("");
            then.status(201).json_body_obj(&draft);
        });
        let fetch_draft = server.mock(|when, then| {
            when.method(GET);
            then.status(500);
        });

        session.create_new_version().expect("create the new draft");

        new_version.assert();
        fetch_draft.assert_calls(0);
        assert!(session.is_draft());
        assert_eq!(session.deposit.unwrap().id, 2);
    }

    #[test]
    fn create_new_version_follows_latest_draft_when_the_post_returns_the_record() {
        let server = MockServer::start();
        let mut session =
            create_test_session(&server, Some(create_test_deposit(DepositState::Done, true)));
        let draft_path = format!("{}/2", Session::API_PATH);
        let new_version = mock_new_version(&server, Some(server.url(&draft_path)));
        let mut draft = create_test_deposit(DepositState::Unsubmitted, false);
        draft.id = 2;
        draft.files.push(DepositFile {
            id: "file-id".into(),
            filename: "report.pdf".into(),
        });
        draft.links.bucket = Some(server.url("/api/files/draft-bucket"));
        let fetch_draft = server.mock(|when, then| {
            when.method(GET)
                .path(&draft_path)
                .header("authorization", "Bearer test-token");
            then.status(200).json_body_obj(&draft);
        });

        session.create_new_version().expect("create the new draft");

        new_version.assert();
        fetch_draft.assert();
        let saved_draft = session.deposit.expect("session has the new draft");
        assert_eq!(saved_draft.id, 2);
        assert_eq!(saved_draft.state, DepositState::Unsubmitted);
        assert!(!saved_draft.submitted);
        assert_eq!(saved_draft.files[0].filename, "report.pdf");
        assert_eq!(saved_draft.links.bucket, draft.links.bucket);
    }

    #[test]
    fn create_new_version_requires_a_published_deposit() {
        let server = MockServer::start();
        let new_version = mock_new_version(&server, None);
        let mut session = create_test_session(&server, None);

        let missing = session
            .create_new_version()
            .err()
            .expect("no deposit is loaded");
        assert!(missing.to_string().contains("none is found"));

        for (state, submitted) in [
            (DepositState::InProgress, true),
            (DepositState::Unsubmitted, false),
            (DepositState::Error, true),
        ] {
            session.deposit = Some(create_test_deposit(state, submitted));
            let error = session
                .create_new_version()
                .err()
                .expect("deposit is not a published record");
            assert!(error.to_string().contains("A published deposit is required"));
        }
        new_version.assert_calls(0);
    }

    #[test]
    fn create_new_version_requires_a_latest_draft_link() {
        let server = MockServer::start();
        let mut session =
            create_test_session(&server, Some(create_test_deposit(DepositState::Done, true)));
        let new_version = mock_new_version(&server, None);

        let error = session
            .create_new_version()
            .err()
            .expect("no latest draft link was returned");

        new_version.assert();
        assert!(error.to_string().contains("`latest_draft`"));
        assert_eq!(session.deposit.unwrap().id, 1);
    }

    #[test]
    fn create_new_version_rejects_a_draft_link_on_another_origin() {
        let server = MockServer::start();
        let other_server = MockServer::start();
        let mut session =
            create_test_session(&server, Some(create_test_deposit(DepositState::Done, true)));
        let draft_path = format!("{}/2", Session::API_PATH);
        let new_version = mock_new_version(&server, Some(other_server.url(&draft_path)));
        let fetch_draft = other_server.mock(|when, then| {
            when.method(GET).path(&draft_path);
            then.status(200);
        });

        let error = session
            .create_new_version()
            .err()
            .expect("draft link is outside the API origin");

        new_version.assert();
        fetch_draft.assert_calls(0);
        assert!(error.to_string().contains("API origin"));
        assert_eq!(session.deposit.unwrap().id, 1);
    }

    #[test]
    fn create_new_version_keeps_the_deposit_when_fetching_the_draft_fails() {
        let server = MockServer::start();
        let mut session =
            create_test_session(&server, Some(create_test_deposit(DepositState::Done, true)));
        let draft_path = format!("{}/2", Session::API_PATH);
        let new_version = mock_new_version(&server, Some(server.url(&draft_path)));
        let fetch_draft = server.mock(|when, then| {
            when.method(GET).path(&draft_path);
            then.status(404);
        });

        let error = session
            .create_new_version()
            .err()
            .expect("could not fetch new draft");

        new_version.assert();
        fetch_draft.assert();
        assert_eq!(
            error
                .downcast_ref::<reqwest::Error>()
                .and_then(reqwest::Error::status),
            Some(reqwest::StatusCode::NOT_FOUND)
        );
        assert_eq!(session.deposit.unwrap().id, 1);
    }

    #[test]
    fn update_deposit_replaces_metadata_and_sends_the_zendo_id() {
        let server = MockServer::start();
        let old_deposit_metadata = DepositMetadata {
            title: Some("Old Title".into()),
            description: Some("Old description".into()),
            ..create_test_deposit_metadata()
        };
        let old_deposit = Deposit {
            metadata: old_deposit_metadata,
            ..create_test_deposit(DepositState::InProgress, true)
        };
        let new_metadata = create_test_metadata();
        let mut session = create_test_session(&server, Some(old_deposit));
        let mock_update = mock_update(&server, None);

        session
            .update_deposit(&new_metadata)
            .expect("save the draft");

        mock_update.assert();
        let saved = session.deposit.expect("updated deposit");
        assert_eq!(saved.metadata.title, Some(new_metadata.title));
        assert_eq!(saved.metadata.description, Some(new_metadata.description));
        assert!(saved.has_zendo_id(&new_metadata.zendo_id));
    }

    #[test]
    fn publish_deposit_stores_the_published_record() {
        let server = MockServer::start();
        let mut session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::Unsubmitted, false)),
        );
        let publish = mock_publish(&server, None);

        session.publish_deposit().expect("publish the draft");

        publish.assert();
        let record = session.deposit.expect("published record");
        assert_eq!(record.state, DepositState::Done);
        assert!(record.submitted);
    }

    #[test]
    fn publish_deposit_keeps_the_draft_when_the_request_fails() {
        let server = MockServer::start();
        let mut session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::InProgress, true)),
        );
        let publish = mock_publish(&server, Some(500));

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
        let mut session = create_session_no_server(None);
        session.discard_deposit().expect("discard should not error");
        assert!(session.deposit.is_none());
    }

    #[test]
    fn discard_succeeds_when_deposit_exists() {
        let server = MockServer::start();
        let mut session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::Unsubmitted, false)),
        );
        let mock = mock_discard(&server, None);

        session.discard_deposit().expect("discard should succeed");

        mock.assert();
        assert!(session.deposit.is_none());
    }

    #[test]
    fn discard_fails_on_server_error() {
        let server = MockServer::start();
        let mut session = create_test_session(
            &server,
            Some(create_test_deposit(DepositState::Unsubmitted, false)),
        );
        let mock = mock_discard(&server, Some(500));

        let result = session.discard_deposit();

        mock.assert();
        assert!(result.is_err());
        assert!(session.deposit.is_some());
    }
}

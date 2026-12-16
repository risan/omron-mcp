//! A state file written by the build on mcp-starter 0.1.5 (every field filled, sub-second
//! timestamps, plus keys this build does not know) loads and saves byte for byte the same.

use std::os::unix::fs::PermissionsExt;

use mcp_starter::store::{Change, Store, StoreOptions, TokenKind};
use omron_mcp::store::OmronState;

const FIXTURE: &str = include_str!("fixtures/state-mcp-starter-0.1.5.json");

#[tokio::test]
async fn a_state_file_from_mcp_starter_0_1_loads_and_saves_unchanged() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();

    let path = dir.path().join("state.json");

    std::fs::write(&path, FIXTURE).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();

    let store = Store::<OmronState>::open(dir.path(), StoreOptions::default()).unwrap();
    let state = store.read(|state| state.clone()).await.unwrap();
    let omron = &state.section;

    assert_eq!(omron.login_rev, 3);
    assert_eq!(omron.cursor_ms, 1_796_000_000_000);
    assert!(omron.login_invalid);
    assert_eq!(
        omron.session.as_ref().unwrap().refresh_token,
        "omron-refresh"
    );
    // jiff 0.2 wrote sub-second timestamps with as many digits as needed; a newer jiff must too.
    assert_eq!(
        omron.last_refresh_at.unwrap().subsec_nanosecond(),
        123_456_789
    );
    assert!(omron.extra.contains_key("future_omron_key"));
    assert!(state.owner.password_hash.starts_with("$2b$12$"));
    assert!(state.owner.extra.contains_key("future_owner_key"));
    assert_eq!(state.clients.len(), 2);
    assert!(state.clients["client-used"].last_used_at.is_some());
    assert!(
        state.clients["client-new"]
            .extra
            .contains_key("future_client_key")
    );
    assert!(
        state
            .clients
            .values()
            .all(|client| client.consented_subjects.is_empty())
    );
    assert_eq!(state.tokens.len(), 3);
    assert_eq!(
        state
            .tokens
            .values()
            .filter(|token| token.kind == TokenKind::Refresh && token.rotated)
            .count(),
        1
    );
    assert!(
        state
            .tokens
            .values()
            .all(|token| token.subject.is_empty() && token.subject_name.is_empty())
    );
    assert!(state.extra.contains_key("future_top_key"));

    store.update(|_| Change::Write(())).await.unwrap();

    assert_eq!(std::fs::read_to_string(&path).unwrap(), FIXTURE);
}

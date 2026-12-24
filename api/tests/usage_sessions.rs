//! Usage/accounting domain and application tests.

use std::sync::Arc;

use roamnet_api::application::ports::{Clock, SessionQueryPort};
use roamnet_api::application::use_cases::disconnect_session::DisconnectSession;
use roamnet_api::application::use_cases::list_sessions::{ListSessions, ListSessionsQuery};
use roamnet_api::domain::error::DomainError;
use roamnet_api::domain::usage::{
    AccountingSession, PageRequest, SessionId, SessionStatus, UsageCounters,
};
use roamnet_api::infrastructure::adapters::in_memory::InMemoryRadacctReader;

struct FixedClock(u64);
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

fn session(id: &str, stopped_at: Option<u64>) -> AccountingSession {
    AccountingSession::new(
        SessionId::new(id).unwrap(),
        "person@example.com",
        Some("192.0.2.10".into()),
        Some("10.0.0.10".into()),
        1_700_000_000,
        stopped_at,
        UsageCounters::new(100, 250),
    )
    .unwrap()
}

#[test]
fn validates_pagination_and_session_status() {
    assert!(matches!(
        PageRequest::new(0, 20),
        Err(DomainError::InvalidPagination(_))
    ));
    assert!(matches!(
        PageRequest::new(1, 101),
        Err(DomainError::InvalidPagination(_))
    ));
    assert_eq!(
        SessionStatus::parse("ACTIVE").unwrap(),
        SessionStatus::Active
    );
    assert!(matches!(
        SessionStatus::parse("unknown"),
        Err(DomainError::InvalidSessionStatus(_))
    ));
    assert_eq!(session("session-1", None).counters().total_bytes(), 350);
}

#[tokio::test]
async fn listing_filters_and_paginates_sessions() {
    let reader = Arc::new(InMemoryRadacctReader::default().with_sessions(vec![
        session("active-1", None),
        session("stopped-1", Some(1_700_000_100)),
        session("active-2", None),
    ]));
    let query_port: Arc<dyn SessionQueryPort> = reader;
    let use_case = ListSessions::new(query_port);
    let page = use_case
        .execute(ListSessionsQuery {
            page: Some(2),
            page_size: Some(1),
            status: Some("active".into()),
        })
        .await
        .unwrap();
    assert_eq!(page.total_items(), 2);
    assert_eq!(page.total_pages(), 2);
    assert_eq!(page.items().len(), 1);
    assert_eq!(page.items()[0].status(), SessionStatus::Active);
}

#[tokio::test]
async fn disconnect_only_dispatches_active_sessions() {
    let reader = Arc::new(InMemoryRadacctReader::default().with_sessions(vec![
        session("active-1", None),
        session("stopped-1", Some(1_700_000_100)),
    ]));
    let use_case = DisconnectSession::new(
        reader.clone(),
        reader.clone(),
        Arc::new(FixedClock(1_800_000_000)),
    );
    let receipt = use_case.execute("active-1").await.unwrap();
    assert_eq!(receipt.session_id().as_str(), "active-1");
    assert_eq!(receipt.requested_at(), 1_800_000_000);
    assert_eq!(
        reader.disconnected_ids(),
        vec![SessionId::new("active-1").unwrap()]
    );
    assert!(matches!(
        use_case.execute("stopped-1").await,
        Err(DomainError::SessionNotActive(_))
    ));
    assert!(matches!(
        use_case.execute("missing").await,
        Err(DomainError::SessionNotFound(_))
    ));
    assert!(matches!(
        use_case.execute(" ").await,
        Err(DomainError::InvalidSession(_))
    ));
}

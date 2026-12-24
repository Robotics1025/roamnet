//! Paginated accounting session query use case.

use std::sync::Arc;

use crate::application::ports::SessionQueryPort;
use crate::domain::error::DomainError;
use crate::domain::usage::{AccountingSession, Page, PageRequest, SessionStatus};

#[derive(Debug, Clone, Default)]
pub struct ListSessionsQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub status: Option<String>,
}

pub struct ListSessions {
    sessions: Arc<dyn SessionQueryPort>,
}

impl ListSessions {
    pub fn new(sessions: Arc<dyn SessionQueryPort>) -> Self {
        Self { sessions }
    }

    pub async fn execute(
        &self,
        query: ListSessionsQuery,
    ) -> Result<Page<AccountingSession>, DomainError> {
        let page = PageRequest::new(query.page.unwrap_or(1), query.page_size.unwrap_or(20))?;
        let status = query
            .status
            .as_deref()
            .map(SessionStatus::parse)
            .transpose()?;
        self.sessions.list_sessions(page, status).await
    }
}

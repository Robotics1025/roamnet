//! Orchestrates a session disconnect against the RADIUS control plane.

use std::sync::Arc;

use crate::application::ports::{Clock, SessionDisconnecter, SessionRepository};
use crate::domain::error::DomainError;
use crate::domain::usage::{DisconnectReceipt, SessionId, SessionStatus};

pub struct DisconnectSession {
    sessions: Arc<dyn SessionRepository>,
    disconnecter: Arc<dyn SessionDisconnecter>,
    clock: Arc<dyn Clock>,
}

impl DisconnectSession {
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        disconnecter: Arc<dyn SessionDisconnecter>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            sessions,
            disconnecter,
            clock,
        }
    }

    pub async fn execute(&self, raw_session_id: &str) -> Result<DisconnectReceipt, DomainError> {
        let id = SessionId::new(raw_session_id)?;
        let session = self
            .sessions
            .find_session(&id)
            .await?
            .ok_or_else(|| DomainError::SessionNotFound(id.as_str().to_string()))?;
        if session.status() != SessionStatus::Active {
            return Err(DomainError::SessionNotActive(id.as_str().to_string()));
        }
        self.disconnecter.disconnect(&session).await?;
        Ok(DisconnectReceipt::new(id, self.clock.now()))
    }
}

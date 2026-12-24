//! GenerateRouterBootstrap — produces onboarding configuration for a registered router
//! via the RouterBootstrapGenerator port (no vendor scripting hardcoded in application layer).

use std::sync::Arc;

use crate::application::ports::{
    RouterBootstrapGenerator, RouterBootstrapScript, RouterRepository,
};
use crate::domain::edge::RouterId;
use crate::domain::error::DomainError;

pub struct GenerateRouterBootstrap {
    routers: Arc<dyn RouterRepository>,
    generator: Arc<dyn RouterBootstrapGenerator>,
}

impl GenerateRouterBootstrap {
    pub fn new(
        routers: Arc<dyn RouterRepository>,
        generator: Arc<dyn RouterBootstrapGenerator>,
    ) -> Self {
        Self { routers, generator }
    }

    pub async fn execute(&self, router_id: &str) -> Result<RouterBootstrapScript, DomainError> {
        let id = RouterId::new(router_id)?;
        let router = self
            .routers
            .find_by_id(&id)
            .await?
            .ok_or_else(|| DomainError::RouterNotFound(id.as_str().to_string()))?;
        self.generator.generate(&router)
    }
}

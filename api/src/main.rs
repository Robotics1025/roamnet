//! Composition root. The only place concrete adapters are constructed and injected.

mod application;
mod domain;
mod infrastructure;
mod interfaces;

use std::sync::Arc;

use application::ports::{UseCases, UserRepository};
use application::use_cases::list_users::ListUsers;
use application::use_cases::register_user::RegisterUser;
use infrastructure::adapters::in_memory::{
    InMemoryUserRepository, RecordingEventPublisher, SequentialIdGenerator,
};
use interfaces::http::{build_router, AppState};

#[tokio::main]
async fn main() {
    let config = infrastructure::config::Config::from_env();

    // Inject concrete adapters behind their ports.
    let users: Arc<dyn UserRepository> = Arc::new(InMemoryUserRepository::default());
    let ids = Arc::new(SequentialIdGenerator::default());
    let events = Arc::new(RecordingEventPublisher::default());

    let state = Arc::new(AppState {
        use_cases: UseCases {
            register_user: Arc::new(RegisterUser::new(users.clone(), ids, events)),
            list_users: Arc::new(ListUsers::new(users)),
        },
    });

    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(&config.bind_addr)
        .await
        .expect("failed to bind ROAMNET_BIND_ADDR");
    println!("roamnet-api listening on {}", config.bind_addr);
    axum::serve(listener, app)
        .await
        .expect("server failed");
}

//! Facts that happened in the domain. Application adapters react to these.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainEvent {
    UserRegistered {
        user_id: String,
        email: String,
    },
}

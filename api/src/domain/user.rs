use crate::domain::error::DomainError;

/// Identity of a user. A small newtype so string IDs cannot leak into domain rules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(String);

impl UserId {
    pub fn new(raw: impl Into<String>) -> Self {
        Self(raw.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Value object with its own invariant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn new(raw: &str) -> Result<Self, DomainError> {
        let value = raw.trim().to_lowercase();
        let valid = value.contains('@')
            && !value.starts_with('@')
            && !value.ends_with('@')
            && value.len() <= 254;
        if !valid {
            return Err(DomainError::InvalidEmail(raw.to_string()));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Aggregate root for identity. Invariants are enforced in the constructor,
/// so an invalid User cannot be created anywhere in the system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    id: UserId,
    email: Email,
    display_name: String,
}

/// Administrative authorization role owned by the Identity & Access context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UserRole {
    Customer,
    Support,
    Admin,
}

impl UserRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Support => "support",
            Self::Admin => "admin",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_lowercase().as_str() {
            "customer" => Some(Self::Customer),
            "support" => Some(Self::Support),
            "admin" => Some(Self::Admin),
            _ => None,
        }
    }
}

/// Argon2 password credential belongs to Identity & Access, not the HTTP or SQL layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordCredential {
    user_id: UserId,
    password_hash: String,
    role: UserRole,
}

impl PasswordCredential {
    pub fn new(
        user_id: UserId,
        password_hash: String,
        role: UserRole,
    ) -> Result<Self, DomainError> {
        if password_hash.trim().is_empty() {
            return Err(DomainError::Unauthorized(
                "password credential is invalid".to_string(),
            ));
        }
        Ok(Self {
            user_id,
            password_hash,
            role,
        })
    }

    pub fn user_id(&self) -> &UserId {
        &self.user_id
    }
    pub fn password_hash(&self) -> &str {
        &self.password_hash
    }
    pub fn role(&self) -> UserRole {
        self.role
    }
}

impl User {
    pub fn new(id: UserId, email: Email, display_name: String) -> Result<Self, DomainError> {
        if display_name.trim().is_empty() || display_name.len() > 120 {
            return Err(DomainError::InvalidDisplayName);
        }
        Ok(Self {
            id,
            email,
            display_name: display_name.trim().to_string(),
        })
    }

    pub fn id(&self) -> &UserId {
        &self.id
    }

    pub fn email(&self) -> &Email {
        &self.email
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_rejects_invalid_values() {
        assert!(Email::new("nope").is_err());
        assert!(Email::new("@example.com").is_err());
        assert!(Email::new("a@").is_err());
    }

    #[test]
    fn email_is_normalised() {
        assert_eq!(
            Email::new("  User@Example.COM ").unwrap().as_str(),
            "user@example.com"
        );
    }

    #[test]
    fn user_rejects_empty_display_name() {
        let email = Email::new("a@b.com").unwrap();
        assert_eq!(
            User::new(UserId::new("u1"), email, " ".to_string()),
            Err(DomainError::InvalidDisplayName)
        );
    }
}

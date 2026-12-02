use crate::doctype::{DocField, DocPerm, DocType};

/// The authenticated caller, resolved from the JWT and role table.
#[derive(Clone, Debug, Default)]
pub struct UserContext {
    pub email: String,
    pub roles: Vec<String>,
    /// Direct administrator grant (bootstrap user), independent of roles.
    pub is_admin: bool,
}

impl UserContext {
    pub fn new(email: impl Into<String>, roles: Vec<String>) -> Self {
        Self {
            email: email.into(),
            roles,
            is_admin: false,
        }
    }

    pub fn is_admin(&self) -> bool {
        self.is_admin
            || self.email.eq_ignore_ascii_case("Administrator")
            || self
                .roles
                .iter()
                .any(|role| role.eq_ignore_ascii_case("Administrator"))
    }

    pub fn has_role(&self, role: &str) -> bool {
        role == "All" || self.is_admin() || self.roles.iter().any(|r| r.eq_ignore_ascii_case(role))
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Read,
    Write,
    Create,
    Delete,
    Submit,
    Cancel,
    Amend,
    Share,
}

impl Action {
    fn allowed(self, perm: &DocPerm) -> bool {
        match self {
            Action::Read => perm.read,
            Action::Write => perm.write,
            Action::Create => perm.create,
            Action::Delete => perm.delete,
            Action::Submit => perm.submit,
            Action::Cancel => perm.cancel,
            Action::Amend => perm.amend,
            Action::Share => perm.share,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Action::Read => "read",
            Action::Write => "write",
            Action::Create => "create",
            Action::Delete => "delete",
            Action::Submit => "submit",
            Action::Cancel => "cancel",
            Action::Amend => "amend",
            Action::Share => "share",
        }
    }
}

/// What the caller may do at a given permission level.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Access {
    /// Allowed for any document.
    All,
    /// Allowed only for documents the caller owns.
    Owner,
    /// Not allowed.
    Deny,
}

pub fn access(dt: &DocType, user: &UserContext, action: Action, level: i32) -> Access {
    if user.is_admin() {
        return Access::All;
    }

    let mut result = Access::Deny;
    for perm in &dt.permissions {
        if perm.permlevel != level || !action.allowed(perm) {
            continue;
        }
        if !user.has_role(&perm.role) {
            continue;
        }
        if perm.if_owner {
            if result == Access::Deny {
                result = Access::Owner;
            }
        } else {
            return Access::All;
        }
    }
    result
}

/// Enforces permission for an action. `owner` is the document owner when the
/// document exists, or `None` when it is being created.
pub fn check(
    dt: &DocType,
    user: &UserContext,
    action: Action,
    level: i32,
    owner: Option<&str>,
) -> Result<(), String> {
    match access(dt, user, action, level) {
        Access::All => Ok(()),
        Access::Owner => match owner {
            Some(owner) if owner == user.email => Ok(()),
            Some(_) => Err(format!(
                "Not permitted to {} {} owned by another user",
                action.label(),
                dt.name
            )),
            None if action == Action::Create => Ok(()),
            None => Err(format!(
                "Not permitted to {} {} (owner-only permission)",
                action.label(),
                dt.name
            )),
        },
        Access::Deny => Err(format!("Not permitted to {} {}", action.label(), dt.name)),
    }
}

/// True when a list/read of this doctype must be limited to the caller's rows.
pub fn read_restricted_to_owner(dt: &DocType, user: &UserContext) -> bool {
    access(dt, user, Action::Read, 0) == Access::Owner
}

/// True when the caller can at least read the list of this doctype.
pub fn can_read(dt: &DocType, user: &UserContext) -> bool {
    access(dt, user, Action::Read, 0) != Access::Deny
}

/// A field is visible when the caller can read at its permission level, and,
/// for owner-only grants, when the caller owns the document.
pub fn can_read_field(
    dt: &DocType,
    user: &UserContext,
    owner: Option<&str>,
    field: &DocField,
) -> bool {
    check(dt, user, Action::Read, field.permlevel, owner).is_ok()
}

pub fn can_write_field(
    dt: &DocType,
    user: &UserContext,
    owner: Option<&str>,
    field: &DocField,
) -> bool {
    check(dt, user, Action::Write, field.permlevel, owner).is_ok()
}

/// Does the caller hold any permission that grants `action` at level 0?
pub fn has_action(dt: &DocType, user: &UserContext, action: Action) -> bool {
    access(dt, user, action, 0) != Access::Deny
}

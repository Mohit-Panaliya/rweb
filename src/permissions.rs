use crate::doctype::{DocPerm, DocType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionAction { Read, Write, Create, Delete, Submit, Cancel, Amend, Email, Print, Export, Import, Select, Report, Share, Mask }

impl PermissionAction {
    pub fn as_str(self) -> &'static str {
        match self { Self::Read => "read", Self::Write => "write", Self::Create => "create", Self::Delete => "delete", Self::Submit => "submit", Self::Cancel => "cancel", Self::Amend => "amend", Self::Email => "email", Self::Print => "print", Self::Export => "export", Self::Import => "import", Self::Select => "select", Self::Report => "report", Self::Share => "share", Self::Mask => "mask" }
    }
}

fn perm_flag(perm: &DocPerm, action: PermissionAction) -> bool {
    match action { PermissionAction::Read => perm.read, PermissionAction::Write => perm.write, PermissionAction::Create => perm.create, PermissionAction::Delete => perm.delete, PermissionAction::Submit => perm.submit, PermissionAction::Cancel => perm.cancel, PermissionAction::Amend => perm.amend, PermissionAction::Email => perm.email, PermissionAction::Print => perm.print, PermissionAction::Export => perm.export, PermissionAction::Import => perm.import_doc, PermissionAction::Select => perm.select, PermissionAction::Report => perm.report, PermissionAction::Share => perm.share, PermissionAction::Mask => perm.mask }
}

pub fn has_permission(roles: &[String], doctype: &DocType, action: PermissionAction) -> bool {
    if roles.iter().any(|r| r == "Administrator") { return true; }
    doctype.permissions.iter().any(|perm| (perm.role.is_empty() || roles.iter().any(|r| r == &perm.role)) && perm.permlevel == 0 && perm_flag(perm, action))
}

pub fn mask_document(roles: &[String], doctype: &DocType, doc: &mut crate::doctype::Document) {
    if roles.iter().any(|r| r == "Administrator") { return; }
    let level = read_permlevel(roles, doctype);
    let readable: std::collections::HashSet<&str> = doctype.fields.iter().filter(|f| f.permlevel <= level).map(|f| f.fieldname.as_str()).collect();
    let keys: Vec<String> = doc.keys().cloned().collect();
    for key in keys {
        if key == "id" || key == "name" || key == "created_at" || key == "updated_at" || key == "deleted" { continue; }
        if !readable.contains(key.as_str()) { doc.remove(&key); }
    }
}

fn read_permlevel(roles: &[String], doctype: &DocType) -> i32 {
    if roles.iter().any(|r| r == "Administrator") { return 0; }
    doctype.permissions.iter().filter(|perm| (perm.role.is_empty() || roles.iter().any(|r| r == &perm.role)) && perm.read).map(|p| p.permlevel).max().unwrap_or(i32::MAX)
}
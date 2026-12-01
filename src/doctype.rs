use sea_orm::{ConnectionTrait, DbBackend, Statement, Value};
use sea_orm_turso::TursoConnection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value as Json};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, RwLock};

use crate::error::EngineError;

/// Frappe's standard columns, present on every DocType table.
pub const STANDARD_COLUMNS: &[(&str, &str)] = &[
    ("name", "TEXT PRIMARY KEY"),
    ("creation", "TEXT NOT NULL"),
    ("modified", "TEXT NOT NULL"),
    ("modified_by", "TEXT NOT NULL"),
    ("owner", "TEXT NOT NULL"),
    ("docstatus", "INTEGER NOT NULL DEFAULT 0"),
    ("idx", "INTEGER NOT NULL DEFAULT 0"),
    ("_user_tags", "TEXT"),
    ("_comments", "TEXT"),
    ("_assign", "TEXT"),
    ("_liked_by", "TEXT"),
    ("_seen", "TEXT"),
];

/// Extra columns on child tables (a DocType with `istable = 1`).
pub const CHILD_COLUMNS: &[(&str, &str)] = &[
    ("parent", "TEXT NOT NULL"),
    ("parenttype", "TEXT NOT NULL"),
    ("parentfield", "TEXT NOT NULL"),
];

pub const RESERVED_FIELDS: &[&str] = &[
    "name",
    "creation",
    "modified",
    "modified_by",
    "owner",
    "docstatus",
    "idx",
    "parent",
    "parenttype",
    "parentfield",
    "_user_tags",
    "_comments",
    "_assign",
    "_liked_by",
    "_seen",
];

pub fn table_name(doctype: &str) -> String {
    format!("tab{doctype}")
}

pub fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// A JSON document. Frappe documents are flat dicts whose child tables are
/// arrays of child dicts; a transparent map keeps unknown/extra properties.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Document {
    pub data: Map<String, Json>,
}

impl Document {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_value(value: Json) -> Self {
        match value {
            Json::Object(data) => Self { data },
            _ => Self::default(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        self.data.get(key)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.data.get(key).and_then(Json::as_str)
    }

    pub fn get_i64(&self, key: &str) -> Option<i64> {
        match self.data.get(key) {
            Some(Json::Number(n)) => n.as_i64(),
            Some(Json::String(s)) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn set(&mut self, key: &str, value: impl Into<Json>) {
        self.data.insert(key.to_string(), value.into());
    }

    pub fn remove(&mut self, key: &str) -> Option<Json> {
        self.data.remove(key)
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn name(&self) -> Option<&str> {
        self.get_str("name")
    }

    pub fn docstatus(&self) -> i64 {
        self.get_i64("docstatus").unwrap_or(0)
    }

    pub fn owner(&self) -> Option<&str> {
        self.get_str("owner")
    }

    pub fn as_json(&self) -> Json {
        Json::Object(self.data.clone())
    }
}

impl From<Map<String, Json>> for Document {
    fn from(data: Map<String, Json>) -> Self {
        Self { data }
    }
}

/// Frappe fieldtype name. Stored as a string so third-party/custom fieldtypes
/// survive a round-trip even when we do not know them (they map to TEXT).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FieldType(pub String);

impl Default for FieldType {
    fn default() -> Self {
        Self("Data".to_string())
    }
}

impl FieldType {
    pub fn new(name: &str) -> Self {
        Self(name.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_layout(&self) -> bool {
        matches!(
            self.0.as_str(),
            "Section Break"
                | "Column Break"
                | "Tab Break"
                | "HTML"
                | "Heading"
                | "Button"
                | "Fold"
                | "Read Only"
        )
    }

    pub fn is_table(&self) -> bool {
        matches!(self.0.as_str(), "Table" | "Table MultiSelect")
    }

    pub fn is_link(&self) -> bool {
        matches!(self.0.as_str(), "Link" | "Dynamic Link")
    }

    pub fn is_numeric(&self) -> bool {
        matches!(
            self.0.as_str(),
            "Int" | "Float" | "Currency" | "Percent" | "Rating" | "Duration" | "Check"
        )
    }

    /// SQLite storage class for this field.
    pub fn sql_type(&self) -> &'static str {
        match self.0.as_str() {
            "Int" | "Check" => "INTEGER",
            "Float" | "Currency" | "Percent" | "Rating" | "Duration" => "REAL",
            _ => "TEXT",
        }
    }
}

mod flex_bool {
    use serde::{Deserializer, Serializer};

    pub fn de<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = bool;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a boolean or 0/1")
            }

            fn visit_bool<E>(self, v: bool) -> Result<bool, E> {
                Ok(v)
            }
            fn visit_i64<E>(self, v: i64) -> Result<bool, E> {
                Ok(v != 0)
            }
            fn visit_u64<E>(self, v: u64) -> Result<bool, E> {
                Ok(v != 0)
            }
            fn visit_f64<E>(self, v: f64) -> Result<bool, E> {
                Ok(v != 0.0)
            }
            fn visit_str<E>(self, v: &str) -> Result<bool, E> {
                Ok(matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes"
                ))
            }
            fn visit_none<E>(self) -> Result<bool, E> {
                Ok(false)
            }
            fn visit_unit<E>(self) -> Result<bool, E> {
                Ok(false)
            }
        }
        deserializer.deserialize_any(Visitor)
    }

    pub fn ser<S: Serializer>(value: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(if *value { 1 } else { 0 })
    }
}

/// Frappe defaults `allow_rename` to 1, so a missing key must mean *allowed*.
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocField {
    #[serde(default)]
    pub fieldname: String,
    #[serde(default)]
    pub fieldtype: FieldType,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub options: String,
    #[serde(default)]
    pub default: Option<Json>,
    #[serde(default)]
    pub permlevel: i32,
    #[serde(default)]
    pub length: i64,
    #[serde(default)]
    pub precision: i64,
    #[serde(default)]
    pub columns: i64,
    #[serde(default)]
    pub depends_on: String,
    #[serde(default)]
    pub mandatory_depends_on: String,
    #[serde(default)]
    pub fetch_from: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub placeholder: String,
        #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub reqd: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub unique: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub read_only: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub hidden: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub in_list_view: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub in_standard_filter: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub in_global_search: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_on_submit: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub no_copy: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub set_only_once: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub non_negative: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_in_quick_entry: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub ignore_user_permissions: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub search_index: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub is_virtual: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub bold: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub collapsible: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub in_preview: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub ignore_xss_filter: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Json>,
}

impl Default for DocField {
    fn default() -> Self {
        Self {
            fieldname: String::new(),
            fieldtype: FieldType::default(),
            label: String::new(),
            options: String::new(),
            default: None,
            permlevel: 0,
            length: 0,
            precision: 0,
            columns: 0,
            depends_on: String::new(),
            mandatory_depends_on: String::new(),
            fetch_from: String::new(),
            description: String::new(),
            placeholder: String::new(),
            reqd: false,
            unique: false,
            read_only: false,
            hidden: false,
            in_list_view: false,
            in_standard_filter: false,
            in_global_search: false,
            allow_on_submit: false,
            no_copy: false,
            set_only_once: false,
            non_negative: false,
            allow_in_quick_entry: false,
            ignore_user_permissions: false,
            search_index: false,
            is_virtual: false,
            bold: false,
            collapsible: false,
            in_preview: false,
            ignore_xss_filter: false,
            extra: BTreeMap::new(),
        }
    }
}

impl DocField {
    pub fn is_layout(&self) -> bool {
        self.fieldtype.is_layout()
    }

    pub fn is_table(&self) -> bool {
        self.fieldtype.is_table()
    }

    /// Whether the field is stored in its DocType's own table.
    pub fn is_data(&self) -> bool {
        !self.is_layout() && !self.is_table() && !self.fieldname.is_empty()
    }

    pub fn label_or_name(&self) -> &str {
        if self.label.is_empty() {
            &self.fieldname
        } else {
            &self.label
        }
    }

    pub fn is_check(&self) -> bool {
        self.fieldtype.0 == "Check"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocPerm {
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub permlevel: i32,
        #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub read: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub write: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub create: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub delete: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub submit: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub cancel: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub amend: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub report: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub export: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub import: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub print: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub email: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub share: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub select: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub if_owner: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Json>,
}

impl Default for DocPerm {
    fn default() -> Self {
        Self {
            role: String::new(),
            permlevel: 0,
            read: false,
            write: false,
            create: false,
            delete: false,
            submit: false,
            cancel: false,
            amend: false,
            report: false,
            export: false,
            import: false,
            print: false,
            email: false,
            share: false,
            select: false,
            if_owner: false,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DocType {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub module: String,
    #[serde(default)]
    pub autoname: String,
    #[serde(default)]
    pub naming_series: String,
    #[serde(default)]
    pub title_field: String,
    #[serde(default)]
    pub search_fields: String,
    #[serde(default)]
    pub sort_field: String,
    #[serde(default)]
    pub sort_order: String,
    #[serde(default)]
    pub image_field: String,
    #[serde(default)]
    pub default_print_format: String,
    #[serde(default)]
    pub max_attachments: i64,
    #[serde(default)]
    pub fields: Vec<DocField>,
    #[serde(default)]
    pub permissions: Vec<DocPerm>,
    #[serde(default)]
    pub field_order: Vec<String>,
        #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub custom: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub istable: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub issingle: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub is_submittable: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub is_tree: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub is_virtual: bool,
    #[serde(default = "default_true", deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_rename: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_import: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_copy: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub track_changes: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub track_seen: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub track_views: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub editable_grid: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub quick_entry: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub show_title_field_in_link: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub show_name_in_global_search: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub is_calendar_and_gantt: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub read_only_onload: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_auto_repeat: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_events_in_timeline: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub allow_guest_to_view: bool,
    #[serde(default, deserialize_with = "flex_bool::de", serialize_with = "flex_bool::ser")]
    pub in_create: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Json>,
}

impl DocType {
    pub fn new(name: &str, module: &str) -> Self {
        Self {
            name: name.to_string(),
            module: module.to_string(),
            allow_rename: true,
            ..Default::default()
        }
    }

    pub fn table(&self) -> String {
        table_name(&self.name)
    }

    pub fn as_json(&self) -> Json {
        serde_json::to_value(self).unwrap_or(Json::Null)
    }

    pub fn field(&self, fieldname: &str) -> Option<&DocField> {
        self.fields
            .iter()
            .find(|f| f.fieldname == fieldname && !f.fieldname.is_empty())
    }

    /// Fields stored in the DocType's own table.
    pub fn data_fields(&self) -> impl Iterator<Item = &DocField> {
        self.fields.iter().filter(|f| f.is_data())
    }

    pub fn table_fields(&self) -> impl Iterator<Item = &DocField> {
        self.fields.iter().filter(|f| f.is_table())
    }

    pub fn title_field(&self) -> &str {
        if self.title_field.is_empty() {
            "name"
        } else {
            &self.title_field
        }
    }

    /// Default columns for list views (Frappe: in_list_view fields).
    pub fn list_fields(&self) -> Vec<String> {
        let mut out = vec!["name".to_string()];
        for field in self.data_fields() {
            if field.in_list_view {
                out.push(field.fieldname.clone());
            }
        }
        if out.len() == 1 {
            for field in self.data_fields().take(4) {
                if field.fieldtype.0 != "Text" && field.fieldtype.0 != "Long Text" {
                    out.push(field.fieldname.clone());
                }
            }
        }
        if !out.contains(&"modified".to_string()) {
            out.push("modified".to_string());
        }
        out
    }

    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("DocType name is required".into());
        }
        if name.len() > 100 {
            return Err("DocType name is too long".into());
        }
        if name
            .chars()
            .any(|c| c.is_control() || matches!(c, '"' | '\'' | ';' | '`'))
        {
            return Err("DocType name contains invalid characters".into());
        }
        if self.issingle && self.istable {
            return Err("A DocType cannot be both a Single and a Child Table".into());
        }
        if self.issingle && self.is_submittable {
            return Err("A Single DocType cannot be submittable".into());
        }
        if !matches!(self.sort_order.as_str(), "" | "asc" | "desc") {
            return Err("sort_order must be 'asc' or 'desc'".into());
        }

        let mut seen = HashMap::new();
        for field in &self.fields {
            if field.is_layout() {
                continue;
            }
            let fname = field.fieldname.trim();
            if fname.is_empty() {
                return Err("Every field needs a fieldname".into());
            }
            if fname.len() > 64 {
                return Err(format!("Fieldname '{fname}' is too long"));
            }
            if !fname
                .chars()
                .enumerate()
                .all(|(i, c)| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || (i == 0 && c.is_ascii_lowercase()))
            {
                return Err(format!(
                    "Fieldname '{fname}' must be lowercase letters, digits and underscores"
                ));
            }
            if RESERVED_FIELDS.contains(&fname) {
                return Err(format!("'{fname}' is a reserved column name"));
            }
            if seen.insert(fname.to_string(), true).is_some() {
                return Err(format!("Duplicate fieldname '{fname}'"));
            }
            if field.is_table() && field.options.trim().is_empty() {
                return Err(format!(
                    "Table field '{fname}' must point to a child DocType in options"
                ));
            }
            if field.permlevel < 0 || field.permlevel > 9 {
                return Err(format!("Field '{fname}' permlevel must be between 0 and 9"));
            }
        }

        for perm in &self.permissions {
            if perm.role.trim().is_empty() {
                return Err("Every permission row needs a role".into());
            }
            if perm.permlevel < 0 || perm.permlevel > 9 {
                return Err(format!("Role '{}' permlevel must be 0 and 9", perm.role));
            }
        }
        Ok(())
    }

    /// Validates references to child DocTypes against the registry.
    pub fn validate_refs(&self, registry: &DocTypeRegistry) -> Result<(), String> {
        for field in self.table_fields() {
            if field.options.trim() == self.name {
                return Err(format!(
                    "Table field '{}' cannot point at its own DocType",
                    field.fieldname
                ));
            }
            match registry.get(field.options.trim()) {
                Some(child) if child.istable => {}
                Some(_) => {
                    return Err(format!(
                        "Table field '{}' must reference a child DocType (istable)",
                        field.fieldname
                    ))
                }
                None => {
                    return Err(format!(
                        "Table field '{}' references unknown DocType '{}'",
                        field.fieldname, field.options
                    ))
                }
            }
        }
        Ok(())
    }

    pub fn column_pairs(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = STANDARD_COLUMNS
            .iter()
            .map(|(n, t)| (n.to_string(), t.to_string()))
            .collect();
        if self.istable {
            out.extend(
                CHILD_COLUMNS
                    .iter()
                    .map(|(n, t)| (n.to_string(), t.to_string())),
            );
        }
        for field in self.data_fields() {
            out.push((field.fieldname.clone(), field.fieldtype.sql_type().to_string()));
        }
        if self.is_submittable && self.field("amended_from").is_none() {
            out.push(("amended_from".to_string(), "TEXT".to_string()));
        }
        out
    }

    pub fn create_table_sql(&self) -> String {
        let cols: Vec<String> = self
            .column_pairs()
            .into_iter()
            .map(|(name, ty)| format!("{} {}", quote_ident(&name), ty))
            .collect();
        format!(
            "CREATE TABLE IF NOT EXISTS {} ({})",
            quote_ident(&self.table()),
            cols.join(", ")
        )
    }

    pub fn index_statements(&self) -> Vec<String> {
        let table = quote_ident(&self.table());
        let mut out = Vec::new();

        for field in self.data_fields() {
            let index = quote_ident(&format!("{}__{}", self.table(), field.fieldname));
            if field.unique {
                out.push(format!(
                    "CREATE UNIQUE INDEX IF NOT EXISTS {} ON {} ({} )",
                    index,
                    table,
                    quote_ident(&field.fieldname)
                ));
            } else if field.fieldtype.is_link()
                || field.search_index
                || field.in_standard_filter
            {
                out.push(format!(
                    "CREATE INDEX IF NOT EXISTS {} ON {} ({})",
                    index,
                    table,
                    quote_ident(&field.fieldname)
                ));
            }
        }

        if self.istable {
            out.push(format!(
                "CREATE INDEX IF NOT EXISTS {} ON {} ({}, {})",
                quote_ident(&format!("{}__parent", self.table())),
                table,
                quote_ident("parent"),
                quote_ident("parentfield")
            ));
        }

        if !self.sort_field.is_empty() {
            out.push(format!(
                "CREATE INDEX IF NOT EXISTS {} ON {} ({})",
                quote_ident(&format!("{}__sort", self.table())),
                table,
                quote_ident(&self.sort_field)
            ));
        }

        out
    }

    /// Create the table if needed, add missing columns, and create indexes.
    /// Existing columns are never dropped, matching Frappe's additive sync.
    pub async fn ensure_table(&self, db: &TursoConnection) -> Result<(), EngineError> {
        if self.issingle {
            return Ok(());
        }

        db.execute_unprepared(&self.create_table_sql())
            .await
            .map_err(EngineError::from)?;

        let mut existing: Vec<String> = Vec::new();
        let rows = db
            .query_all_raw(Statement::from_string(
                DbBackend::Sqlite,
                format!(
                    "PRAGMA table_info({})",
                    quote_ident(&self.table())
                ),
            ))
            .await
            .map_err(EngineError::from)?;
        for row in rows {
            if let Ok(name) = row.try_get::<String>("", "name") {
                existing.push(name);
            }
        }

        for (name, ty) in self.column_pairs() {
            if existing.iter().any(|c| c == &name) {
                continue;
            }
            db.execute_unprepared(&format!(
                "ALTER TABLE {} ADD COLUMN {} {}",
                quote_ident(&self.table()),
                quote_ident(&name),
                ty
            ))
            .await
            .map_err(EngineError::from)?;
        }

        for statement in self.index_statements() {
            db.execute_unprepared(&statement)
                .await
                .map_err(EngineError::from)?;
        }

        Ok(())
    }

    /// Persist metadata (the physical table is created by `ensure_table`).
    pub async fn save_meta(&self, db: &TursoConnection) -> Result<(), EngineError> {
        let definition = serde_json::to_string(self)
            .map_err(|e| EngineError::Validation(format!("serialize doctype: {e}")))?;
        let now = crate::naming::now_str();
        db.execute_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "INSERT INTO \"__rweb_doctype\" (\"name\", \"definition\", \"modified\") VALUES (?, ?, ?) \
             ON CONFLICT(\"name\") DO UPDATE SET \"definition\" = excluded.\"definition\", \"modified\" = excluded.\"modified\"",
            [
                Value::String(Some(self.name.clone())),
                Value::String(Some(definition)),
                Value::String(Some(now)),
            ],
        ))
        .await
        .map_err(EngineError::from)?;
        Ok(())
    }

    pub async fn load_all(db: &TursoConnection) -> Result<Vec<Self>, EngineError> {
        let rows = db
            .query_all_raw(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT \"definition\" FROM \"__rweb_doctype\" ORDER BY \"name\"",
            ))
            .await
            .map_err(EngineError::from)?;
        let mut out = Vec::new();
        for row in rows {
            let def = row.try_get::<String>("", "definition")?;
            match serde_json::from_str::<Self>(&def) {
                Ok(dt) => out.push(dt),
                Err(err) => tracing::warn!("Skipping invalid DocType metadata: {err}"),
            }
        }
        Ok(out)
    }

    pub async fn delete_meta(db: &TursoConnection, name: &str) -> Result<(), EngineError> {
        db.execute_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "DELETE FROM \"__rweb_doctype\" WHERE \"name\" = ?",
            [Value::String(Some(name.to_string()))],
        ))
        .await
        .map_err(EngineError::from)?;
        Ok(())
    }
}

#[derive(Default)]
pub struct DocTypeRegistry {
    types: RwLock<HashMap<String, DocType>>,
}

impl DocTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, dt: DocType) {
        self.types
            .write()
            .unwrap()
            .insert(dt.name.clone(), dt);
    }

    pub fn get(&self, name: &str) -> Option<DocType> {
        self.types.read().unwrap().get(name).cloned()
    }

    pub fn remove(&self, name: &str) -> Option<DocType> {
        self.types.write().unwrap().remove(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.types.read().unwrap().contains_key(name)
    }

    pub fn list(&self) -> Vec<DocType> {
        let mut out: Vec<DocType> = self.types.read().unwrap().values().cloned().collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    pub fn len(&self) -> usize {
        self.types.read().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub type SharedRegistry = Arc<DocTypeRegistry>;

// ---------------------------------------------------------------------------
// Seed DocTypes: enough surface to exercise links, child tables, submits and
// permissions on a fresh install.
// ---------------------------------------------------------------------------

fn field(fieldname: &str, fieldtype: &str, label: &str) -> DocField {
    DocField {
        fieldname: fieldname.to_string(),
        fieldtype: FieldType::new(fieldtype),
        label: label.to_string(),
        ..Default::default()
    }
}

fn full_perm(role: &str) -> DocPerm {
    DocPerm {
        role: role.to_string(),
        read: true,
        write: true,
        create: true,
        delete: true,
        submit: true,
        cancel: true,
        amend: true,
        report: true,
        export: true,
        print: true,
        email: true,
        share: true,
        select: true,
        ..Default::default()
    }
}

fn read_perm(role: &str) -> DocPerm {
    DocPerm {
        role: role.to_string(),
        read: true,
        report: true,
        export: true,
        print: true,
        select: true,
        ..Default::default()
    }
}

pub fn seed_doctypes() -> Vec<DocType> {
    let mut customer = DocType::new("Customer", "CRM");
    customer.allow_rename = true;
    customer.track_changes = true;
    customer.title_field = "customer_name".into();
    customer.fields = vec![
        field("customer_name", "Data", "Customer Name"),
        field("customer_type", "Select", "Customer Type"),
        field("territory", "Data", "Territory"),
        field("email_id", "Data", "Email"),
        field("mobile_no", "Data", "Mobile No"),
        field("disabled", "Check", "Disabled"),
    ];
    customer.fields[0].reqd = true;
    customer.fields[0].in_list_view = true;
    customer.fields[1].options = "Company\nIndividual".into();
    customer.fields[1].default = Some(json!("Individual"));
    customer.fields[1].in_list_view = true;
    customer.fields[2].in_list_view = true;
    customer.fields[5].default = Some(json!(0));
    let mut all_customer = full_perm("All");
    all_customer.if_owner = true;
    customer.permissions = vec![full_perm("System Manager"), all_customer];

    let mut item = DocType::new("Item", "Stock");
    item.allow_rename = true;
    item.title_field = "item_name".into();
    item.fields = vec![
        field("item_code", "Data", "Item Code"),
        field("item_name", "Data", "Item Name"),
        field("item_group", "Data", "Item Group"),
        field("stock_uom", "Data", "UOM"),
        field("standard_rate", "Currency", "Rate"),
        field("is_stock_item", "Check", "Maintain Stock"),
        field("disabled", "Check", "Disabled"),
    ];
    item.fields[0].reqd = true;
    item.fields[0].unique = true;
    item.fields[0].in_list_view = true;
    item.fields[1].reqd = true;
    item.fields[1].in_list_view = true;
    item.fields[2].in_list_view = true;
    item.fields[3].default = Some(json!("Nos"));
    item.fields[5].default = Some(json!(1));
    item.permissions = vec![full_perm("System Manager"), read_perm("All")];

    let mut todo = DocType::new("ToDo", "Core");
    todo.fields = vec![
        field("description", "Text", "Description"),
        field("status", "Select", "Status"),
        field("priority", "Select", "Priority"),
        field("date", "Date", "Date"),
        field("allocated_to", "Data", "Allocated To"),
        field("reference_type", "Data", "Reference Type"),
        field("reference_name", "Data", "Reference Name"),
    ];
    todo.fields[0].reqd = true;
    todo.fields[0].in_list_view = true;
    todo.fields[1].options = "Open\nClosed\nCancelled".into();
    todo.fields[1].default = Some(json!("Open"));
    todo.fields[1].in_list_view = true;
    todo.fields[2].options = "High\nMedium\nLow".into();
    todo.fields[2].default = Some(json!("Medium"));
    todo.fields[2].in_list_view = true;
    todo.fields[3].in_list_view = true;
    let mut all_todo = full_perm("All");
    all_todo.if_owner = true;
    todo.permissions = vec![full_perm("System Manager"), all_todo];

    let mut invoice_item = DocType::new("Sales Invoice Item", "Accounts");
    invoice_item.istable = true;
    invoice_item.fields = vec![
        field("item_code", "Data", "Item Code"),
        field("item_name", "Data", "Item Name"),
        field("description", "Data", "Description"),
        field("qty", "Float", "Qty"),
        field("rate", "Currency", "Rate"),
        field("amount", "Currency", "Amount"),
    ];
    invoice_item.fields[0].reqd = true;
    invoice_item.fields[0].in_list_view = true;
    invoice_item.fields[1].in_list_view = true;
    invoice_item.fields[3].default = Some(json!(1));
    invoice_item.fields[3].in_list_view = true;
    invoice_item.fields[4].in_list_view = true;
    invoice_item.fields[5].in_list_view = true;
    invoice_item.permissions = vec![full_perm("System Manager"), read_perm("All")];

    let mut invoice = DocType::new("Sales Invoice", "Accounts");
    invoice.is_submittable = true;
    invoice.allow_rename = true;
    invoice.track_changes = true;
    invoice.naming_series = "SINV-.YYYY.-.####".into();
    invoice.title_field = "customer".into();
    invoice.fields = vec![
        field("customer", "Data", "Customer"),
        field("posting_date", "Date", "Posting Date"),
        field("due_date", "Date", "Due Date"),
        field("grand_total", "Currency", "Grand Total"),
        field("status", "Select", "Status"),
        field("items", "Table", "Items"),
    ];
    invoice.fields[0].reqd = true;
    invoice.fields[0].in_list_view = true;
    invoice.fields[1].reqd = true;
    invoice.fields[1].in_list_view = true;
    invoice.fields[3].read_only = true;
    invoice.fields[3].in_list_view = true;
    invoice.fields[4].options = "Draft\nUnpaid\nPaid\nCancelled".into();
    invoice.fields[4].default = Some(json!("Draft"));
    invoice.fields[4].in_list_view = true;
    invoice.fields[5].options = "Sales Invoice Item".into();
    invoice.permissions = vec![full_perm("System Manager"), full_perm("All")];

    vec![customer, item, todo, invoice_item, invoice]
}

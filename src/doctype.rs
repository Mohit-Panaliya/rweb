use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocType {
    pub name: String,
    pub label: Option<String>,
    pub module: Option<String>,
    pub description: Option<String>,
    pub istable: bool,
    pub is_submittable: bool,
    pub autoname: Option<String>,
    pub fields: Vec<Field>,
    pub permissions: Vec<DocPerm>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Field {
    pub fieldname: String,
    pub label: Option<String>,
    pub fieldtype: FieldType,
    #[serde(default)]
    pub reqd: bool,
    #[serde(default)]
    pub unique: bool,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub in_list_view: bool,
    #[serde(default)]
    pub not_nullable: bool,
    pub default: Option<Value>,
    pub options: Option<String>,
    pub precision: Option<u8>,
    pub permlevel: i32,
    #[serde(default)]
    pub is_virtual: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum FieldType {
    #[serde(rename = "Data", alias = "data")]
    #[default]
    Data,
    #[serde(rename = "Text", alias = "text")]
    Text,
    #[serde(rename = "Int", alias = "int")]
    Int,
    #[serde(rename = "Float", alias = "float")]
    Float,
    #[serde(rename = "Decimal", alias = "decimal")]
    Decimal,
    #[serde(rename = "Check", alias = "checkbox", alias = "check")]
    Checkbox,
    #[serde(rename = "Date", alias = "date")]
    Date,
    #[serde(rename = "Select", alias = "select")]
    Select,
    #[serde(rename = "Link", alias = "link")]
    Link,
    #[serde(rename = "Table", alias = "table")]
    Table,
    #[serde(rename = "Small Text", alias = "small text")]
    SmallText,
    #[serde(rename = "Long Text", alias = "long text")]
    LongText,
    #[serde(rename = "Password", alias = "password")]
    Password,
    #[serde(rename = "Color", alias = "color")]
    Color,
    #[serde(rename = "JSON", alias = "json")]
    Json,
}

impl FieldType {
    pub fn is_layout(&self) -> bool { false }
    pub fn sql_type(&self) -> &'static str {
        match self {
            FieldType::Int | FieldType::Checkbox => "INTEGER",
            _ => "TEXT",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocPerm {
    pub role: String,
    #[serde(default)]
    pub permlevel: i32,
    #[serde(default)]
    pub read: bool,
    #[serde(default)]
    pub write: bool,
    #[serde(default)]
    pub create: bool,
    #[serde(default)]
    pub delete: bool,
    #[serde(default)]
    pub submit: bool,
    #[serde(default)]
    pub cancel: bool,
    #[serde(default)]
    pub amend: bool,
    #[serde(default)]
    pub email: bool,
    #[serde(default)]
    pub print: bool,
    #[serde(default)]
    pub export: bool,
    #[serde(default)]
    pub import_doc: bool,
    #[serde(default)]
    pub select: bool,
    #[serde(default)]
    pub report: bool,
    #[serde(default)]
    pub share: bool,
    #[serde(default)]
    pub mask: bool,
    #[serde(default)]
    pub if_owner: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Document {
    #[serde(flatten)]
    pub fields: BTreeMap<String, Value>,
}

impl Document {
    pub fn new() -> Self { Self { fields: Default::default() } }
    pub fn get(&self, key: &str) -> Option<&Value> { self.fields.get(key) }
    pub fn insert(&mut self, key: String, value: Value) { self.fields.insert(key, value); }
    pub fn contains_key(&self, key: &str) -> bool { self.fields.contains_key(key) }
    pub fn keys(&self) -> impl Iterator<Item = &String> { self.fields.keys() }
    pub fn remove(&mut self, key: &str) { self.fields.remove(key); }
}

impl std::ops::Deref for Document {
    type Target = BTreeMap<String, Value>;
    fn deref(&self) -> &Self::Target { &self.fields }
}

impl std::ops::DerefMut for Document {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.fields }
}

pub type SharedRegistry = std::sync::Arc<DocTypeRegistry>;

#[derive(Debug, Default)]
pub struct DocTypeRegistry {
    pub types: std::sync::RwLock<std::collections::HashMap<String, DocType>>,
}

impl DocTypeRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn get(&self, name: &str) -> Option<DocType> { self.types.read().unwrap().get(name).cloned() }
    pub fn insert(&self, dt: DocType) { self.types.write().unwrap().insert(dt.name.clone(), dt); }
    pub fn list(&self) -> Vec<DocType> {
        let mut all: Vec<_> = self.types.read().unwrap().values().cloned().collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }
}

pub fn table_name(doctype: &str) -> String {
    let slug: String = doctype.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!("dt_{slug}")
}

pub fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', ""))
}

pub fn field(name: &str, label: &str, fieldtype: FieldType, reqd: bool, unique: bool, default: Option<Value>, options: Option<&str>, precision: Option<u8>, in_list_view: bool) -> Field {
    Field { fieldname: name.into(), label: Some(label.into()), fieldtype, reqd, unique, default, options: options.map(str::to_string), precision, in_list_view, ..Default::default() }
}

impl DocType {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() { return Err("DocType name is required".into()); }
        for f in &self.fields { if f.fieldname.is_empty() { return Err("Field name is required".into()); } }
        Ok(())
    }
    pub fn data_fields(&self) -> Vec<&Field> {
        self.fields.iter().filter(|f| !f.fieldtype.is_layout() && !f.is_virtual).collect()
    }
    pub fn create_table_sql(&self) -> String {
        let mut cols = vec!["\"id\" INTEGER PRIMARY KEY AUTOINCREMENT".to_string(), "\"name\" TEXT UNIQUE".to_string(), "\"deleted\" INTEGER NOT NULL DEFAULT 0".to_string(), "\"created_at\" TEXT".to_string(), "\"updated_at\" TEXT".to_string()];
        for field in self.data_fields() {
            let mut col = format!("{} {}", quote_ident(&field.fieldname), field.fieldtype.sql_type());
            if field.reqd || field.not_nullable { col.push_str(" NOT NULL"); }
            if let Some(default) = field.default_sql() { col.push_str(" DEFAULT "); col.push_str(&default); }
            cols.push(col);
            if field.unique { cols.push(format!("UNIQUE({})", quote_ident(&field.fieldname))); }
        }
        format!("CREATE TABLE IF NOT EXISTS {} ({})", quote_ident(&table_name(&self.name)), cols.join(", "))
    }
    pub fn index_sqls(&self) -> Vec<String> { vec![] }
    pub fn as_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| json!({"name": self.name}))
    }
    pub fn json_default(&self, field: &Field) -> Option<Value> {
        match field.default.clone() { None | Some(Value::Null) => None, Some(v) => Some(v) }
    }
    pub async fn load_all(db: &crate::turso_db::TursoDb) -> Result<Vec<DocType>, String> {
        let rows = db.query("SELECT \"name\", \"definition\" FROM \"_doctypes\"", vec![]).await.map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            let name = crate::turso_db::get_text(&row, 0).unwrap_or_default();
            let def = crate::turso_db::get_text(&row, 1).unwrap_or_default();
            if let Ok(dt) = serde_json::from_str::<DocType>(&def) { out.push(dt); }
            else { out.push(DocType { name, ..Default::default() }); }
        }
        Ok(out)
    }
    pub async fn save(&self, db: &crate::turso_db::TursoDb) -> Result<(), String> {
        let now = chrono::Utc::now().to_rfc3339();
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        db.execute(r#"INSERT INTO "_doctypes" ("name", "definition", "updated_at") VALUES (?, ?, ?) ON CONFLICT("name") DO UPDATE SET "definition" = excluded."definition", "updated_at" = excluded."updated_at""#, vec![turso::Value::Text(self.name.clone()), turso::Value::Text(json), turso::Value::Text(now.clone())]).await.map_err(|e| e.to_string())?;
        db.execute(&self.create_table_sql(), vec![]).await.map_err(|e| e.to_string())?;
        // Migrate columns
        let cols = db.query(&format!("PRAGMA table_info({})", quote_ident(&table_name(&self.name))), vec![]).await.unwrap_or_default();
        let existing: std::collections::HashSet<String> = cols.iter().filter_map(|r| crate::turso_db::get_text(r, 1)).collect();
        for field in self.data_fields() {
            if !existing.contains(&field.fieldname) {
                let mut col = format!("{} {}", quote_ident(&field.fieldname), field.fieldtype.sql_type());
                if let Some(default) = field.default_sql() { col.push_str(" DEFAULT "); col.push_str(&default); }
                let _ = db.execute(&format!("ALTER TABLE {} ADD COLUMN {}", quote_ident(&table_name(&self.name)), col), vec![]).await;
            }
        }
        if !existing.contains("name") { let _ = db.execute(&format!("ALTER TABLE {} ADD COLUMN \"name\" TEXT", quote_ident(&table_name(&self.name))), vec![]).await; }
        if !existing.contains("deleted") { let _ = db.execute(&format!("ALTER TABLE {} ADD COLUMN \"deleted\" INTEGER NOT NULL DEFAULT 0", quote_ident(&table_name(&self.name))), vec![]).await; }
        Ok(())
    }
}

impl Field {
    pub fn default_sql(&self) -> Option<String> {
        self.default.as_ref().and_then(|v| match v {
            Value::Bool(b) => Some(if *b { "1".into() } else { "0".into() }),
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) => Some(format!("'{}'", s.replace('\'', "''"))),
            _ => None,
        })
    }
}

pub fn seed_doctypes() -> Vec<DocType> {
    vec![
        DocType { name: "Customer".into(), label: Some("Customer".into()), module: Some("Core".into()),
            fields: vec![
                field("customer_name", "Customer Name", FieldType::Data, true, false, None, None, None, true),
                field("mobile_no", "Mobile No", FieldType::Data, false, false, None, None, None, false),
                field("credit_limit", "Credit Limit", FieldType::Decimal, false, false, Some(json!("0")), None, Some(2), true),
                field("active", "Active", FieldType::Checkbox, false, false, Some(json!(true)), None, None, true),
            ],
            permissions: vec![DocPerm { role: String::new(), permlevel: 0, read: true, write: true, create: true, delete: true, submit: false, cancel: false, amend: false, email: true, print: true, export: true, import_doc: true, select: true, report: true, share: true, mask: false, ..Default::default() }],
            ..Default::default()
        },
        DocType { name: "Product".into(), label: Some("Product".into()), module: Some("Core".into()),
            fields: vec![
                field("item_name", "Item Name", FieldType::Data, true, true, None, None, None, true),
                field("rate", "Rate", FieldType::Decimal, false, false, None, None, Some(2), true),
                field("unit", "Unit", FieldType::Select, false, false, None, Some("Nos,Box,Litre,Kg"), None, true),
            ],
            permissions: vec![DocPerm { role: String::new(), permlevel: 0, read: true, write: true, create: true, delete: true, submit: false, cancel: false, amend: false, email: true, print: true, export: true, import_doc: true, select: true, report: true, share: true, mask: false, ..Default::default() }],
            ..Default::default()
        },
    ]
}
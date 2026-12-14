use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{Map, Number, Value};

use crate::error::AppError;

#[derive(Clone, Debug)]
pub struct FirestoreClient {
    http: reqwest::Client,
    project_id: String,
}

impl FirestoreClient {
    pub fn new(http: reqwest::Client, project_id: impl Into<String>) -> Self {
        Self {
            http,
            project_id: project_id.into(),
        }
    }

    fn docs_base_url(&self) -> String {
        format!(
            "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents",
            self.project_id
        )
    }

    pub async fn get_document<T: DeserializeOwned>(
        &self,
        collection: &str,
        doc_id: &str,
        id_token: &str,
    ) -> Result<Option<T>, AppError> {
        let url = format!("{}/{}/{}", self.docs_base_url(), collection, doc_id);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(id_token)
            .send()
            .await
            .map_err(|e| AppError::Upstream(format!("Firestore GET failed: {e}")))?;

        let status = resp.status();
        if status.as_u16() == 404 {
            return Ok(None);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(map_firestore_error(status.as_u16(), &body));
        }

        let doc: FirestoreDocument = resp
            .json()
            .await
            .map_err(|e| AppError::Upstream(format!("Invalid Firestore document JSON: {e}")))?;

        let json_val = firestore_fields_to_json(doc.fields.unwrap_or_default())?;
        let parsed = serde_json::from_value(json_val)
            .map_err(|e| AppError::Internal(format!("Firestore deserialization error: {e}")))?;
        Ok(Some(parsed))
    }

    pub async fn set_document<T: Serialize>(
        &self,
        collection: &str,
        doc_id: &str,
        data: &T,
        id_token: &str,
    ) -> Result<(), AppError> {
        let url = format!("{}/{}/{}", self.docs_base_url(), collection, doc_id);
        let json_val = serde_json::to_value(data)
            .map_err(|e| AppError::Internal(format!("Firestore serialization error: {e}")))?;

        let fields = json_to_firestore_fields(&json_val)?;
        let payload = serde_json::json!({ "fields": fields });

        let resp = self
            .http
            .patch(&url)
            .bearer_auth(id_token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::Upstream(format!("Firestore PATCH failed: {e}")))?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(map_firestore_error(status.as_u16(), &body));
        }
        Ok(())
    }

    pub async fn delete_document(
        &self,
        collection: &str,
        doc_id: &str,
        id_token: &str,
    ) -> Result<(), AppError> {
        let url = format!("{}/{}/{}", self.docs_base_url(), collection, doc_id);
        let resp = self
            .http
            .delete(&url)
            .bearer_auth(id_token)
            .send()
            .await
            .map_err(|e| AppError::Upstream(format!("Firestore DELETE failed: {e}")))?;

        let status = resp.status();
        if status.as_u16() == 404 || status.is_success() {
            return Ok(());
        }
        let body = resp.text().await.unwrap_or_default();
        Err(map_firestore_error(status.as_u16(), &body))
    }

    pub async fn run_query<T: DeserializeOwned>(
        &self,
        query: StructuredQuery,
        id_token: &str,
    ) -> Result<Vec<T>, AppError> {
        let url = format!("{}:runQuery", self.docs_base_url());
        let body = serde_json::json!({ "structuredQuery": query });

        let resp = self
            .http
            .post(&url)
            .bearer_auth(id_token)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::Upstream(format!("Firestore runQuery failed: {e}")))?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(map_firestore_error(status.as_u16(), &text));
        }

        let rows: Vec<RunQueryRow> = resp
            .json()
            .await
            .map_err(|e| AppError::Upstream(format!("Invalid Firestore runQuery JSON: {e}")))?;

        let mut results = Vec::new();
        for row in rows {
            if let Some(doc) = row.document {
                let json_val = firestore_fields_to_json(doc.fields.unwrap_or_default())?;
                let item = serde_json::from_value(json_val).map_err(|e| {
                    AppError::Internal(format!("Firestore query item decode error: {e}"))
                })?;
                results.push(item);
            }
        }
        Ok(results)
    }
}

#[derive(Deserialize)]
struct FirestoreDocument {
    fields: Option<Map<String, Value>>,
}

#[derive(Deserialize)]
struct RunQueryRow {
    document: Option<FirestoreDocument>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuredQuery {
    pub from: Vec<CollectionSelector>,
    #[serde(rename = "where", skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<Vec<Order>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionSelector {
    pub collection_id: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum Filter {
    Field {
        #[serde(rename = "fieldFilter")]
        field_filter: FieldFilter,
    },
    Composite {
        #[serde(rename = "compositeFilter")]
        composite_filter: CompositeFilter,
    },
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldFilter {
    pub field: FieldReference,
    pub op: String,
    pub value: Value,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompositeFilter {
    pub op: String,
    pub filters: Vec<Filter>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldReference {
    pub field_path: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    pub field: FieldReference,
    pub direction: String,
}

impl StructuredQuery {
    pub fn collection(name: &str) -> Self {
        Self {
            from: vec![CollectionSelector {
                collection_id: name.to_string(),
            }],
            filter: None,
            order_by: None,
            limit: None,
        }
    }

    pub fn with_filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }

    pub fn order_by_desc(mut self, field: &str) -> Self {
        self.order_by = Some(vec![Order {
            field: FieldReference {
                field_path: field.to_string(),
            },
            direction: "DESCENDING".to_string(),
        }]);
        self
    }

    pub fn with_limit(mut self, limit: i32) -> Self {
        self.limit = Some(limit);
        self
    }
}

impl Filter {
    pub fn eq(field: &str, value: Value) -> Self {
        Filter::Field {
            field_filter: FieldFilter {
                field: FieldReference {
                    field_path: field.to_string(),
                },
                op: "EQUAL".to_string(),
                value: json_to_firestore_value(&value),
            },
        }
    }

    pub fn gte(field: &str, value: Value) -> Self {
        Filter::Field {
            field_filter: FieldFilter {
                field: FieldReference {
                    field_path: field.to_string(),
                },
                op: "GREATER_THAN_OR_EQUAL".to_string(),
                value: json_to_firestore_value(&value),
            },
        }
    }

    pub fn and(filters: Vec<Filter>) -> Self {
        Filter::Composite {
            composite_filter: CompositeFilter {
                op: "AND".to_string(),
                filters,
            },
        }
    }
}

fn map_firestore_error(status: u16, body: &str) -> AppError {
    match status {
        400 => AppError::BadRequest(format!("Firestore bad request: {body}")),
        401 => AppError::Unauthorized(format!("Firestore unauthorized: {body}")),
        403 => AppError::Forbidden(format!("Firestore permission denied: {body}")),
        404 => AppError::NotFound(format!("Firestore document not found: {body}")),
        _ => AppError::Upstream(format!("Firestore error ({status}): {body}")),
    }
}

pub fn json_to_firestore_fields(val: &Value) -> Result<Map<String, Value>, AppError> {
    let obj = val
        .as_object()
        .ok_or_else(|| AppError::Internal("Expected JSON object for Firestore document".into()))?;
    let mut fields = Map::new();
    for (k, v) in obj {
        fields.insert(k.clone(), json_to_firestore_value(v));
    }
    Ok(fields)
}

pub fn json_to_firestore_value(val: &Value) -> Value {
    match val {
        Value::Null => serde_json::json!({ "nullValue": Value::Null }),
        Value::Bool(b) => serde_json::json!({ "booleanValue": b }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                serde_json::json!({ "integerValue": i.to_string() })
            } else if let Some(u) = n.as_u64() {
                serde_json::json!({ "integerValue": u.to_string() })
            } else if let Some(f) = n.as_f64() {
                serde_json::json!({ "doubleValue": f })
            } else {
                serde_json::json!({ "nullValue": Value::Null })
            }
        }
        Value::String(s) => serde_json::json!({ "stringValue": s }),
        Value::Array(arr) => {
            let values: Vec<Value> = arr.iter().map(json_to_firestore_value).collect();
            serde_json::json!({ "arrayValue": { "values": values } })
        }
        Value::Object(map) => {
            let mut fields = Map::new();
            for (k, v) in map {
                fields.insert(k.clone(), json_to_firestore_value(v));
            }
            serde_json::json!({ "mapValue": { "fields": fields } })
        }
    }
}

pub fn firestore_fields_to_json(fields: Map<String, Value>) -> Result<Value, AppError> {
    let mut out = Map::new();
    for (k, v) in fields {
        out.insert(k, firestore_value_to_json(&v)?);
    }
    Ok(Value::Object(out))
}

pub fn firestore_value_to_json(val: &Value) -> Result<Value, AppError> {
    let obj = val
        .as_object()
        .ok_or_else(|| AppError::Internal("Firestore Value must be an object".into()))?;

    if obj.contains_key("nullValue") {
        return Ok(Value::Null);
    }
    if let Some(v) = obj.get("booleanValue") {
        return Ok(v.clone());
    }
    if let Some(v) = obj.get("stringValue") {
        return Ok(v.clone());
    }
    if let Some(v) = obj.get("timestampValue") {
        return Ok(v.clone());
    }
    if let Some(v) = obj.get("integerValue") {
        if let Some(s) = v.as_str() {
            let parsed = s
                .parse::<i64>()
                .map_err(|e| AppError::Internal(format!("Invalid integerValue '{s}': {e}")))?;
            return Ok(Value::Number(Number::from(parsed)));
        }
        if let Some(n) = v.as_i64() {
            return Ok(Value::Number(Number::from(n)));
        }
        return Err(AppError::Internal("Unexpected integerValue format".into()));
    }
    if let Some(v) = obj.get("doubleValue") {
        if let Some(f) = v.as_f64() {
            let num = Number::from_f64(f)
                .ok_or_else(|| AppError::Internal("Non-finite doubleValue".into()))?;
            return Ok(Value::Number(num));
        }
        if let Some(s) = v.as_str() {
            let f = s
                .parse::<f64>()
                .map_err(|e| AppError::Internal(format!("Invalid doubleValue '{s}': {e}")))?;
            let num = Number::from_f64(f)
                .ok_or_else(|| AppError::Internal("Non-finite doubleValue".into()))?;
            return Ok(Value::Number(num));
        }
        return Err(AppError::Internal("Unexpected doubleValue format".into()));
    }
    if let Some(arr_obj) = obj.get("arrayValue").and_then(|v| v.as_object()) {
        let mut items = Vec::new();
        if let Some(values) = arr_obj.get("values").and_then(|v| v.as_array()) {
            for item in values {
                items.push(firestore_value_to_json(item)?);
            }
        }
        return Ok(Value::Array(items));
    }
    if let Some(map_obj) = obj.get("mapValue").and_then(|v| v.as_object()) {
        if let Some(fields) = map_obj.get("fields").and_then(|v| v.as_object()) {
            return firestore_fields_to_json(fields.clone());
        }
        return Ok(Value::Object(Map::new()));
    }

    Ok(Value::Null)
}

//! Notion Channel Adapter (T11.8.3)
//!
//! Implements `ChannelAdapter` for Notion via Integration Token + API v1.
//! Supports: send_message (as page comment), list_users, list_chats (databases),
//! list_calendar_events (query of a configured calendar database), health_check.
//! Departments are not applicable to Notion (return empty).

use async_trait::async_trait;
use reqwest::Client;
use std::collections::HashMap;

use crate::channel::{
    CalendarEvent, ChannelAdapter, ChatInfo, DepartmentInfo, MessageId, OutboundMessage,
    SendResult, UserInfo,
};
use crate::error::{IntegrationError, Result};

const NOTION_API_VERSION: &str = "2022-06-28";

/// Notion adapter using Internal Integration Token.
pub struct NotionAdapter {
    token: String,
    client: Client,
    base_url: String,
    calendar_database_id: Option<String>,
    calendar_date_property: String,
}

/// Default name of the date property used by calendar queries.
pub const DEFAULT_CALENDAR_DATE_PROPERTY: &str = "Date";

impl NotionAdapter {
    /// Create a new Notion adapter with an Internal Integration Token.
    ///
    /// Token should start with `ntn_` or `secret_`.
    /// Integration must be connected to relevant pages/databases.
    pub fn new(token: String) -> Self {
        Self {
            token,
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("failed to build reqwest client"),
            base_url: "https://api.notion.com/v1".to_string(),
            calendar_database_id: None,
            calendar_date_property: DEFAULT_CALENDAR_DATE_PROPERTY.to_string(),
        }
    }

    /// Configure the database queried by [`ChannelAdapter::list_calendar_events`]
    /// and the name of its date property (`None` = [`DEFAULT_CALENDAR_DATE_PROPERTY`]).
    pub fn with_calendar_database(
        mut self,
        database_id: impl Into<String>,
        date_property: Option<&str>,
    ) -> Self {
        self.calendar_database_id = Some(database_id.into());
        if let Some(p) = date_property {
            self.calendar_date_property = p.to_string();
        }
        self
    }

    /// Create adapter with custom API URL (for testing/proxy/sandbox).
    pub fn with_base_url(token: String, base_url: String) -> Self {
        Self {
            token,
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("failed to build reqwest client"),
            base_url,
            calendar_database_id: None,
            calendar_date_property: DEFAULT_CALENDAR_DATE_PROPERTY.to_string(),
        }
    }

    /// Registra o recibo de saída antes de enviar dados da pessoa.
    fn recibo_saida(url: &str, corpo: &[u8], chave: &str) -> std::result::Result<(), String> {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let destino = Destino::de_url(TipoDestino::Conector, url);
        let consentimento = Consentimento::Configuracao {
            chave: chave.into(),
        };
        recibo::registrar(&destino, corpo, consentimento)
            .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
        Ok(())
    }

    async fn api_get(&self, path: &str) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.base_url, path);
        // GET sem dados da pessoa (leitura/listagem pública), não precisa de recibo.
        let resp = self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Notion-Version", NOTION_API_VERSION)
            .send()
            .await
            .map_err(|e| IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail: format!("HTTP request failed: {}", e),
            })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail: format!("HTTP {}: {}", status, body),
            });
        }

        resp.json()
            .await
            .map_err(|e| IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail: format!("JSON parse failed: {}", e),
            })
    }

    async fn api_post(&self, path: &str, payload: &serde_json::Value) -> Result<serde_json::Value> {
        let url = format!("{}{}", self.base_url, path);
        // Serializa antes para gravar o recibo com os bytes exatos que vão sair.
        let body_bytes =
            serde_json::to_vec(payload).map_err(|e| IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail: format!("JSON serialize failed: {}", e),
            })?;
        Self::recibo_saida(&url, &body_bytes, "integracao:notion").map_err(|detail| {
            IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail,
            }
        })?;
        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Notion-Version", NOTION_API_VERSION)
            .header("Content-Type", "application/json")
            .body(body_bytes)
            .send()
            .await
            .map_err(|e| IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail: format!("HTTP request failed: {}", e),
            })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail: format!("HTTP {}: {}", status, body),
            });
        }

        resp.json()
            .await
            .map_err(|e| IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: path.to_string(),
                detail: format!("JSON parse failed: {}", e),
            })
    }
}

#[async_trait]
impl ChannelAdapter for NotionAdapter {
    fn platform_id(&self) -> &'static str {
        "notion"
    }

    async fn send_message(&self, msg: &OutboundMessage) -> Result<SendResult> {
        // In Notion, "sending a message" = appending a paragraph block to a page
        // recipient = page ID
        let payload = serde_json::json!({
            "parent": { "page_id": msg.recipient },
            "children": [{
                "object": "block",
                "type": "paragraph",
                "paragraph": {
                    "rich_text": [{
                        "type": "text",
                        "text": { "content": msg.content }
                    }]
                }
            }]
        });

        let body = self.api_post("/blocks", &payload).await?;

        let block_id = body
            .pointer("/results/0/id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        Ok(SendResult {
            message_id: MessageId(block_id),
            success: true,
            error: None,
            raw_response: Some(body),
        })
    }

    async fn list_users(
        &self,
        _page: Option<u32>,
        _page_size: Option<u32>,
    ) -> Result<Vec<UserInfo>> {
        let body = self.api_get("/users").await?;

        let results = body
            .get("results")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let users: Vec<UserInfo> = results
            .iter()
            .filter(|u| u.get("type").and_then(|v| v.as_str()) == Some("person"))
            .map(|u| {
                let person = u.get("person").cloned().unwrap_or_default();
                UserInfo {
                    user_id: u
                        .get("id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    name: u
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    email: person
                        .get("email")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    avatar_url: u
                        .get("avatar_url")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    department_ids: vec![],
                    extra: HashMap::new(),
                }
            })
            .collect();

        Ok(users)
    }

    async fn get_user_info(&self, user_id: &str) -> Result<UserInfo> {
        let body = self.api_get(&format!("/users/{}", user_id)).await?;

        let person = body.get("person").cloned().unwrap_or_default();

        Ok(UserInfo {
            user_id: body
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or(user_id)
                .to_string(),
            name: body
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            email: person
                .get("email")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            avatar_url: body
                .get("avatar_url")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            department_ids: vec![],
            extra: HashMap::new(),
        })
    }

    async fn list_chats(
        &self,
        _page: Option<u32>,
        _page_size: Option<u32>,
    ) -> Result<Vec<ChatInfo>> {
        // Search for databases the integration has access to
        let payload = serde_json::json!({
            "filter": { "value": "database", "property": "object" },
            "page_size": 100
        });

        let body = self.api_post("/search", &payload).await?;

        let results = body
            .get("results")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let chats: Vec<ChatInfo> = results
            .iter()
            .map(|db| {
                // Extract title from database properties
                let title = db
                    .get("title")
                    .and_then(|v| v.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|t| t.get("plain_text"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Untitled")
                    .to_string();

                ChatInfo {
                    chat_id: db
                        .get("id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    name: title,
                    member_count: None,
                    owner_id: db
                        .get("created_by")
                        .and_then(|v| v.get("id"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    extra: HashMap::new(),
                }
            })
            .collect();

        Ok(chats)
    }

    async fn list_departments(&self, _parent_id: Option<&str>) -> Result<Vec<DepartmentInfo>> {
        // Notion doesn't have departments — return empty
        Ok(vec![])
    }

    async fn list_calendar_events(
        &self,
        start_time: &str,
        end_time: &str,
    ) -> Result<Vec<CalendarEvent>> {
        let db = self.calendar_database_id.as_deref().ok_or_else(|| {
            IntegrationError::ProviderExecution {
                provider: "notion".to_string(),
                action: "list_calendar_events".to_string(),
                detail: "calendar database not configured (use with_calendar_database)".to_string(),
            }
        })?;
        let prop = self.calendar_date_property.as_str();
        let path = format!("/databases/{}/query", db);
        let mut events = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut payload = serde_json::json!({
                "filter": {"and": [
                    {"property": prop, "date": {"on_or_after": start_time}},
                    {"property": prop, "date": {"on_or_before": end_time}}
                ]},
                "sorts": [{"property": prop, "direction": "ascending"}],
                "page_size": 100
            });
            if let Some(c) = &cursor {
                payload["start_cursor"] = serde_json::Value::String(c.clone());
            }
            let resp = self.api_post(&path, &payload).await?;
            if let Some(results) = resp.get("results").and_then(|v| v.as_array()) {
                events.extend(results.iter().filter_map(|p| page_to_event(p, prop)));
            }
            let has_more = resp
                .get("has_more")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            cursor = resp
                .get("next_cursor")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            if !has_more || cursor.is_none() {
                break;
            }
        }
        Ok(events)
    }

    async fn health_check(&self) -> Result<bool> {
        match self.api_get("/users/me").await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }
}

fn plain_text(items: Option<&serde_json::Value>) -> String {
    items
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|t| t.get("plain_text").and_then(|v| v.as_str()))
                .collect::<String>()
        })
        .unwrap_or_default()
}

/// Map a Notion database page into a [`CalendarEvent`].
///
/// Pages without a value in `date_prop` are skipped. Title comes from the
/// `title`-typed property; location from a `Location`/`Local` property
/// (rich_text, select or place name); attendees from all `people` properties.
fn page_to_event(page: &serde_json::Value, date_prop: &str) -> Option<CalendarEvent> {
    let props = page.get("properties")?.as_object()?;
    let date = props.get(date_prop)?.get("date")?;
    let start = date.get("start")?.as_str()?.to_string();
    let end = date
        .get("end")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| start.clone());
    let mut title = String::new();
    let mut location = None;
    let mut attendees = Vec::new();
    for (name, value) in props {
        match value.get("type").and_then(|v| v.as_str()) {
            Some("title") => title = plain_text(value.get("title")),
            Some("people") => {
                if let Some(people) = value.get("people").and_then(|v| v.as_array()) {
                    attendees.extend(people.iter().filter_map(|p| {
                        p.get("person")
                            .and_then(|x| x.get("email"))
                            .or_else(|| p.get("name"))
                            .or_else(|| p.get("id"))
                            .and_then(|v| v.as_str())
                            .map(str::to_string)
                    }));
                }
            }
            Some(kind)
                if name.eq_ignore_ascii_case("location") || name.eq_ignore_ascii_case("local") =>
            {
                let text = match kind {
                    "rich_text" => plain_text(value.get("rich_text")),
                    "select" => value
                        .get("select")
                        .and_then(|s| s.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string(),
                    "place" => value
                        .get("place")
                        .and_then(|s| s.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string(),
                    _ => String::new(),
                };
                if !text.is_empty() {
                    location = Some(text);
                }
            }
            _ => {}
        }
    }
    let mut extra = HashMap::new();
    if let Some(url) = page.get("url") {
        extra.insert("url".to_string(), url.clone());
    }
    if let Some(tz) = date.get("time_zone").filter(|v| !v.is_null()) {
        extra.insert("time_zone".to_string(), tz.clone());
    }
    Some(CalendarEvent {
        event_id: page.get("id")?.as_str()?.to_string(),
        title,
        start_time: start,
        end_time: end,
        location,
        attendees,
        extra,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notion_adapter_creation() {
        let adapter = NotionAdapter::new("ntn_test_token".to_string());
        assert_eq!(adapter.platform_id(), "notion");
    }

    #[tokio::test]
    async fn test_health_check_without_valid_token() {
        let adapter = NotionAdapter::new("ntn_invalid".to_string());
        let result = adapter.health_check().await;
        assert!(!result.unwrap());
    }
}

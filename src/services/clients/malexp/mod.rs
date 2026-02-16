pub mod catalog;
pub mod events;
pub mod run;
pub mod results;

use std::time::Duration;

use rocket::serde::json::serde_json;
use rocket::response::stream::{Event, EventStream};
use rocket::futures::StreamExt;
use anyhow::Context;

use crate::api::error::APIErrorBody;
use crate::domain::sse::SSEParser;
use crate::consts::client::malexp;

pub struct MalexpClient {
    base_url: String,
    http: reqwest::Client,
    es_http: reqwest::Client,
}

// TODO: change Result<..., APIErrorBody> to anyhow::Result<...>

impl MalexpClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(crate::consts::client::TIMEOUT_SECS))
                .build()
                .expect("client should be built"),
            es_http: reqwest::Client::builder()
                .build()
                .expect("client should be built"),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn get_event_stream(&self, path: &str, event_id: &str) -> Result<EventStream![], APIErrorBody> {
        let response = self.es_http.get(self.url(path))
            .header("Accept", "text/event-stream")
            .header("Cache-Control", "no-cache")
            .header(malexp::events::LAST_EVENT_ID, event_id) // 0-0 / $ / event id
            .send()
            .await
            .map_err(|e| APIErrorBody { title: "Network Error".to_string(), detail: Some(e.to_string()) })?;

        Self::parse_event_response(response)
            .await
            .map_err(|e| APIErrorBody { title: "Internal Server Error".to_string(), detail: Some(e.to_string()) })
    }

    async fn get_json<T: for<'de> serde::Deserialize<'de>>(
        &self,
        path: &str
    ) -> anyhow::Result<T> {
        let response = self.http.get(self.url(path))
            .send()
            .await
            .context("Failed to get from malexp api")?;
        Self::parse_json_response::<T>(response).await
    }

    async fn post_json<B, T>(&self, path: &str, body: &B) -> anyhow::Result<T>
    where
        B: serde::Serialize,
        T: for<'de> serde::Deserialize<'de>,
    {
        let response = self.http.post(self.url(path))
            .json(body)
            .send()
            .await
            .context("Failed to post to malexp api")?;
        Self::parse_json_response::<T>(response).await
    }

    async fn parse_json_response<T>(response: reqwest::Response) -> anyhow::Result<T>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        let status = response.status();
        let bytes = response
            .bytes()
            .await
            .context("Failed to read response body")?;

        if !status.is_success() {
            let detail = serde_json::from_slice::<APIErrorBody>(&bytes)
                .ok()
                .and_then(|b| b.detail)
                .or_else(|| String::from_utf8(bytes.to_vec()).ok())
                .unwrap_or_else(|| "<non-utf8 response body>".to_string());

            anyhow::bail!("HTTP {status} error from upstream {detail}");
        }

        let value = serde_json::from_slice::<T>(&bytes)
            .with_context(|| format!("Failed to deserialize JSON response: {:?}", bytes))?;

        Ok(value)
    }
    async fn parse_event_response(response: reqwest::Response) -> anyhow::Result<EventStream![]> {
        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("HTTP {status} error from upstream {text}");
        }

        let mut byte_stream = response.bytes_stream();
        let mut parser = SSEParser::new();

        Ok(EventStream! {
            // yield Event::data("rocket connected").event(malexp::events::HELLO);
            while let Some(item) = byte_stream.next().await {
                // timeout
                // println!("{:?}", item);
                match item {
                    Ok(bytes) => {
                        let text = String::from_utf8_lossy(&bytes);
                        let frames = parser.push(&text);

                        for frame in frames {
                            let mut ev = Event::data(frame.data);

                            // event - hello / heartbeat / error / message
                            if let Some(ev_name) = frame.event {
                                ev = ev.event(ev_name)
                            } else {
                                ev = ev.event(malexp::events::MSG)
                            };

                            if let Some(id) = &frame.id {
                                ev = ev.id(id.clone());
                            }
                            yield ev;
                        }
                    }
                    Err(e) => {
                        yield Event::data(format!("Failed to read from upstream: {e}")).event(malexp::events::ERROR);
                        break;
                    }
                }
            }
            yield Event::data("closed").event(malexp::events::GOODBYE);
        })
        //.heartbeat(None))
    }
}

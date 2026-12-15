// SPDX-License-Identifier: MPL-2.0

use std::convert::Infallible;
use std::time::Duration;

use base64::Engine;
use chrono::{DateTime, Utc};
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::{Bytes, Incoming};
use hyper::header::{CACHE_CONTROL, CONTENT_TYPE, HOST, REFERRER_POLICY};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use serde::Deserialize;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};

use super::{Message, Task};
use crate::config::UsageAmountFormat;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);
const LAUNCH_PAGE: &str = r#"<!doctype html><html lang="en"><meta charset="utf-8">
<title>Refresh Arizona usage in YapCap</title>
<main id="yapcap-arizona-refresh">
<h1>Refresh Arizona usage in YapCap</h1>
<p>The YapCap Arizona Dashboard extension opens your dashboard from this page.
If this page stays open, check that the extension is enabled in this browser profile
and has access to 127.0.0.1 and the Arizona AI Assistant site.
Open Browser setup in YapCap for installation steps, then reload this tab
or cancel the refresh in YapCap and start a new one.</p></main></html>"#;

#[derive(Debug, Default)]
pub(super) struct DashboardState {
    pub waiting: bool,
    pub cancel: Option<oneshot::Sender<()>>,
    pub setup_error: bool,
    pub error: Option<RefreshError>,
    pub snapshot: Option<(Usage, DateTime<Utc>)>,
}

impl DashboardState {
    pub(super) fn panel_percent(&self, format: UsageAmountFormat) -> Option<f32> {
        let (usage, _) = self.snapshot?;
        if usage.allowance_cents == 0 {
            return None;
        }
        let used = crate::usage_display::portion_percent(
            usage.used_cents as f64,
            usage.allowance_cents as f64,
        );
        Some(match format {
            UsageAmountFormat::Used => used,
            UsageAmountFormat::Left => 100.0 - used,
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub enum RefreshError {
    Cancelled,
    Launch,
    Timeout,
    Unreadable,
    MultipleWorkspaces,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub used_cents: u64,
    pub allowance_cents: u64,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
enum BrowserReport {
    Usage { usage: Usage },
    Unreadable,
    MultipleWorkspaces,
}

pub(super) fn refresh_task(cancel: oneshot::Receiver<()>) -> Task<Message> {
    let refresh_or_cancel = async move {
        tokio::select! {
            biased;
            _ = cancel => Err(RefreshError::Cancelled),
            result = refresh() => result,
        }
    };
    Task::perform(refresh_or_cancel, |result| {
        cosmic::Action::App(Message::ArizonaRefreshFinished(result))
    })
}

async fn refresh() -> Result<Usage, RefreshError> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|_| RefreshError::Launch)?;
    let address = listener.local_addr().map_err(|_| RefreshError::Launch)?;
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| RefreshError::Launch)?;
    let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let path = format!("/yapcap/arizona/{token}");
    let host = address.to_string();
    std::process::Command::new("xdg-open")
        .arg(format!("http://{host}{path}"))
        .spawn()
        .map_err(|_| RefreshError::Launch)?;

    match tokio::time::timeout(REQUEST_TIMEOUT, listen(listener, &host, &path)).await {
        Ok(Ok(BrowserReport::Usage { usage })) => Ok(usage),
        Ok(Ok(BrowserReport::Unreadable)) => Err(RefreshError::Unreadable),
        Ok(Ok(BrowserReport::MultipleWorkspaces)) => Err(RefreshError::MultipleWorkspaces),
        Ok(Err(error)) => Err(error),
        Err(_) => Err(RefreshError::Timeout),
    }
}

async fn listen(
    listener: TcpListener,
    host: &str,
    path: &str,
) -> Result<BrowserReport, RefreshError> {
    let (sender, mut receiver) = mpsc::channel(1);
    let mut connections = tokio::task::JoinSet::new();
    loop {
        tokio::select! {
            report = receiver.recv() => {
                while connections.join_next().await.is_some() {}
                return report.ok_or(RefreshError::Launch);
            }
            _ = connections.join_next(), if !connections.is_empty() => {}
            accepted = listener.accept(), if connections.len() < 8 => {
                let (stream, _) = accepted.map_err(|_| RefreshError::Launch)?;
                let (host, path, sender) = (host.to_owned(), path.to_owned(), sender.clone());
                connections.spawn(async move {
                    let service = service_fn(move |request| {
                        respond(request, host.clone(), path.clone(), sender.clone())
                    });
                    let connection = http1::Builder::new()
                        .keep_alive(false)
                        .serve_connection(TokioIo::new(stream), service);
                    let _ = tokio::time::timeout(CONNECTION_TIMEOUT, connection).await;
                });
            }
        }
    }
}

async fn respond(
    request: Request<Incoming>,
    host: String,
    path: String,
    sender: mpsc::Sender<BrowserReport>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    if request
        .headers()
        .get(HOST)
        .and_then(|value| value.to_str().ok())
        != Some(&host)
        || request.uri().path_and_query().map(|value| value.as_str()) != Some(&path)
    {
        return Ok(response(StatusCode::NOT_FOUND, ""));
    }
    let result = match *request.method() {
        Method::GET => response(StatusCode::OK, LAUNCH_PAGE),
        Method::POST
            if request
                .headers()
                .get(CONTENT_TYPE)
                .is_some_and(|value| value == "application/json") =>
        {
            match Limited::new(request.into_body(), 256).collect().await {
                Ok(body) => match serde_json::from_slice(&body.to_bytes()) {
                    Ok(report) => {
                        let status = if sender.try_send(report).is_ok() {
                            StatusCode::NO_CONTENT
                        } else {
                            StatusCode::CONFLICT
                        };
                        response(status, "")
                    }
                    Err(_) => response(StatusCode::BAD_REQUEST, ""),
                },
                Err(_) => response(StatusCode::PAYLOAD_TOO_LARGE, ""),
            }
        }
        _ => response(StatusCode::METHOD_NOT_ALLOWED, ""),
    };
    Ok(result)
}

fn response(status: StatusCode, body: &'static str) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::new(Bytes::from_static(body.as_bytes())));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        hyper::header::HeaderValue::from_static("text/html; charset=utf-8"),
    );
    headers.insert(
        CACHE_CONTROL,
        hyper::header::HeaderValue::from_static("no-store"),
    );
    headers.insert(
        REFERRER_POLICY,
        hyper::header::HeaderValue::from_static("no-referrer"),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn receives_only_a_valid_report_for_the_active_refresh() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let host = listener.local_addr().unwrap().to_string();
        let endpoint = format!("http://{host}/yapcap/arizona/active");
        let server =
            tokio::spawn(async move { listen(listener, &host, "/yapcap/arizona/active").await });
        let client = reqwest::Client::new();
        let page = client.get(&endpoint).send().await.unwrap();
        assert!(
            page.text()
                .await
                .unwrap()
                .contains("yapcap-arizona-refresh")
        );

        let report = serde_json::json!({
            "status": "usage",
            "usage": {"used_cents": 1234, "allowance_cents": 20000}
        });
        let wrong_token = client.post(format!("{endpoint}-wrong")).json(&report);
        assert_eq!(
            wrong_token.send().await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
        let wrong_host = client
            .post(&endpoint)
            .header(HOST, "localhost")
            .json(&report);
        assert_eq!(
            wrong_host.send().await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
        let oversized = client.post(&endpoint).json(&"0".repeat(256));
        assert_eq!(
            oversized.send().await.unwrap().status(),
            StatusCode::PAYLOAD_TOO_LARGE
        );
        let malformed = client
            .post(&endpoint)
            .json(&serde_json::json!({"status": "other"}));
        assert_eq!(
            malformed.send().await.unwrap().status(),
            StatusCode::BAD_REQUEST
        );

        let valid = client.post(&endpoint).json(&report).send().await.unwrap();
        assert_eq!(valid.status(), StatusCode::NO_CONTENT);
        let BrowserReport::Usage { usage } = server.await.unwrap().unwrap() else {
            panic!("expected dashboard usage");
        };
        assert_eq!((usage.used_cents, usage.allowance_cents), (1234, 20000));
    }
}

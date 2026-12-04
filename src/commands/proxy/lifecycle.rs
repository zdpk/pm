//! `POST /api/lifecycle` — start or stop a service from the dashboard.
//!
//! The dashboard is read-only by design; this is its one write, and it is
//! gated twice. `dev.dashboard_lifecycle_controls` must be on, because a
//! published dashboard is reachable by every device on the mesh and
//! controlling services is a wider grant than reading their state. And the
//! request must look like one the embedded client makes — a JSON body, a
//! custom header, an `Origin` that is the dashboard's own — so that a page
//! from any other origin in the same browser cannot issue it: `*.localhost`
//! resolves to loopback for every site the browser visits, and a custom
//! header forces a CORS preflight the daemon never answers.
//!
//! An accepted request is handed to the same lifecycle socket `pm run` and
//! `pm stop` use, so admission, supersession and execution are identical
//! whatever the surface. The answer is 202: the outcome is read back through
//! the snapshot, whose statuses already come from the operation ledger.

use super::dashboard::plain_response;
use crate::config::load_config;
use crate::supervisor::{Action, Request as LifecycleRequest};
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, HeaderMap, ORIGIN};
use hyper::{Method, Request, Response, StatusCode};
use serde::Deserialize;

const MAX_BODY_BYTES: usize = 4096;
/// The client sends this on every lifecycle request. Its only job is to be a
/// header browsers never add on their own.
const REQUEST_HEADER: &str = "x-pm-dashboard";
const REQUEST_HEADER_VALUE: &str = "lifecycle";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
struct Body {
    workspace: String,
    project: String,
    #[serde(default)]
    service: Option<String>,
    action: Action,
}

pub(super) async fn response(req: Request<Incoming>, host: &str) -> Response<Full<Bytes>> {
    let method = req.method().clone();
    if method != Method::POST {
        return plain_response(
            &method,
            StatusCode::METHOD_NOT_ALLOWED,
            "Lifecycle requests are POST",
            Some("POST"),
        );
    }
    if let Err(reason) = guard(req.headers(), host) {
        return plain_response(&method, StatusCode::FORBIDDEN, reason, None);
    }

    let enabled = tokio::task::spawn_blocking(|| {
        load_config()
            .map(|config| config.dev.dashboard_lifecycle_controls)
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false);
    if !enabled {
        return plain_response(
            &method,
            StatusCode::NOT_FOUND,
            "Dashboard lifecycle controls are off; set dev.dashboard_lifecycle_controls to true",
            None,
        );
    }

    let body = match read_body(req).await {
        Ok(body) => body,
        Err(reason) => return plain_response(&method, StatusCode::BAD_REQUEST, reason, None),
    };
    let body = match parse(&body) {
        Ok(body) => body,
        Err(reason) => return plain_response(&method, StatusCode::BAD_REQUEST, &reason, None),
    };

    // Admission would reject an unknown target too, but only after the answer
    // has gone out. Checking here turns that into a 404 the client can show.
    let checked = body.clone();
    match tokio::task::spawn_blocking(move || validate_target(&checked)).await {
        Ok(Ok(())) => {}
        Ok(Err(reason)) => return plain_response(&method, StatusCode::NOT_FOUND, &reason, None),
        Err(error) => {
            eprintln!("pm-daemon: lifecycle validation task failed: {error}");
            return plain_response(
                &method,
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not validate the lifecycle request",
                None,
            );
        }
    }

    let identity = format!(
        "{}/{}/{}",
        body.workspace,
        body.project,
        body.service.as_deref().unwrap_or("*")
    );
    let action = action_name(body.action);
    let request = LifecycleRequest {
        workspace: body.workspace.clone(),
        project: body.project.clone(),
        service: body.service.clone(),
        action: body.action,
        command: vec![],
        // A dashboard click has no shell of its own. The daemon's environment
        // is the shell that started it, which is the closest thing to the one
        // `pm run` would have forwarded.
        environment: std::env::vars().collect(),
    };
    // Detached on purpose: a start waits for readiness, which can take a
    // minute, and the client reads progress from the snapshot instead.
    tokio::task::spawn_blocking(move || match crate::supervisor::submit_to_socket(request) {
        Ok(messages) => {
            for message in messages {
                eprintln!("pm-daemon: lifecycle {message}");
            }
        }
        Err(error) => eprintln!("pm-daemon: lifecycle {action} {identity}: {error:#}"),
    });

    json_response(
        StatusCode::ACCEPTED,
        serde_json::json!({
            "accepted": true,
            "workspace": body.workspace,
            "project": body.project,
            "service": body.service,
            "action": action,
        }),
    )
}

/// Everything a cross-site page cannot forge from a browser: a JSON content
/// type, the client's custom header, and an `Origin` (or fetch metadata)
/// naming the dashboard itself.
fn guard(headers: &HeaderMap, host: &str) -> Result<(), &'static str> {
    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().to_ascii_lowercase());
    if !content_type.is_some_and(|value| value.starts_with("application/json")) {
        return Err("Lifecycle requests must be application/json");
    }
    if headers
        .get(REQUEST_HEADER)
        .and_then(|value| value.to_str().ok())
        != Some(REQUEST_HEADER_VALUE)
    {
        return Err("Lifecycle requests must carry the dashboard request header");
    }
    if let Some(origin) = headers.get(ORIGIN).and_then(|value| value.to_str().ok())
        && !origin_matches(origin, host)
    {
        return Err("Lifecycle requests must come from the dashboard's own origin");
    }
    if let Some(site) = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        && !matches!(site, "same-origin" | "none")
    {
        return Err("Lifecycle requests must be same-origin");
    }
    Ok(())
}

fn origin_matches(origin: &str, host: &str) -> bool {
    let Some(authority) = origin.split_once("://").map(|(_, rest)| rest) else {
        return false;
    };
    let authority = authority.split('/').next().unwrap_or(authority);
    let origin_host = match authority.rsplit_once(':') {
        Some((name, port)) if port.parse::<u16>().is_ok() => name,
        _ => authority,
    };
    !origin_host.is_empty() && origin_host.eq_ignore_ascii_case(host)
}

async fn read_body(req: Request<Incoming>) -> Result<Bytes, &'static str> {
    Limited::new(req.into_body(), MAX_BODY_BYTES)
        .collect()
        .await
        .map(|collected| collected.to_bytes())
        .map_err(|_| "Lifecycle request body is missing, unreadable, or over 4 KiB")
}

fn parse(bytes: &[u8]) -> Result<Body, String> {
    let body: Body = serde_json::from_slice(bytes)
        .map_err(|error| format!("Invalid lifecycle request: {error}"))?;
    for (field, value) in [
        ("workspace", Some(&body.workspace)),
        ("project", Some(&body.project)),
        ("service", body.service.as_ref()),
    ] {
        if let Some(value) = value
            && !valid_identifier(value)
        {
            return Err(format!(
                "Invalid lifecycle request: {field} is not a valid identifier"
            ));
        }
    }
    Ok(body)
}

/// The identifiers reach a shell-free path (manifest lookup, JSON journal),
/// but a bounded, printable set keeps log lines and error messages honest.
fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn validate_target(body: &Body) -> Result<(), String> {
    let target = format!("@{}/{}", body.workspace, body.project);
    let (_, _, directory) = crate::commands::run::resolve_project(Some(target))
        .map_err(|error| format!("{error:#}"))?;
    if let Some(service) = &body.service {
        let declared = crate::project::load_proj_config(&directory)
            .map(|config| config.services.contains_key(service))
            .unwrap_or(false);
        // A record without a declaration can still be stopped; that is how a
        // renamed service gets cleaned up.
        let recorded = body.action == Action::Stop
            && crate::services::get(&body.workspace, &body.project, service)
                .ok()
                .flatten()
                .is_some();
        if !declared && !recorded {
            return Err(format!(
                "service '{service}' is not defined for {}/{}",
                body.workspace, body.project
            ));
        }
    }
    Ok(())
}

fn action_name(action: Action) -> &'static str {
    match action {
        Action::Run => "run",
        Action::Stop => "stop",
    }
}

fn json_response(status: StatusCode, value: serde_json::Value) -> Response<Full<Bytes>> {
    let body = serde_json::to_vec(&value).expect("lifecycle response is serializable");
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "application/json; charset=utf-8")
        .header(CACHE_CONTROL, "no-store")
        .header(CONTENT_LENGTH, body.len().to_string())
        .header("x-content-type-options", "nosniff")
        .body(Full::new(Bytes::from(body)))
        .expect("lifecycle response builds")
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyper::header::HeaderValue;

    fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(
                hyper::header::HeaderName::from_bytes(name.as_bytes()).unwrap(),
                HeaderValue::from_str(value).unwrap(),
            );
        }
        map
    }

    const HOST: &str = "m5-air.nord";

    #[test]
    fn a_client_request_passes_the_guard() {
        let map = headers(&[
            ("content-type", "application/json"),
            ("x-pm-dashboard", "lifecycle"),
            ("origin", "https://m5-air.nord"),
            ("sec-fetch-site", "same-origin"),
        ]);
        assert_eq!(guard(&map, HOST), Ok(()));
        // Same host on a non-default port, as Serve on :9443 presents it.
        let map = headers(&[
            ("content-type", "application/json; charset=utf-8"),
            ("x-pm-dashboard", "lifecycle"),
            ("origin", "https://M5-AIR.nord:9443"),
        ]);
        assert_eq!(guard(&map, HOST), Ok(()));
    }

    #[test]
    fn a_form_post_or_a_bare_fetch_is_refused() {
        // What an HTML form from another site can send: no custom header,
        // not JSON.
        let map = headers(&[
            ("content-type", "text/plain"),
            ("origin", "https://evil.example"),
        ]);
        assert!(guard(&map, HOST).is_err());
        // JSON without the custom header.
        let map = headers(&[("content-type", "application/json")]);
        assert!(guard(&map, HOST).is_err());
    }

    #[test]
    fn a_foreign_origin_is_refused_even_with_the_header() {
        let map = headers(&[
            ("content-type", "application/json"),
            ("x-pm-dashboard", "lifecycle"),
            ("origin", "http://evil.example"),
        ]);
        assert!(guard(&map, HOST).is_err());
        let map = headers(&[
            ("content-type", "application/json"),
            ("x-pm-dashboard", "lifecycle"),
            ("origin", "null"),
        ]);
        assert!(guard(&map, HOST).is_err());
        let map = headers(&[
            ("content-type", "application/json"),
            ("x-pm-dashboard", "lifecycle"),
            ("sec-fetch-site", "cross-site"),
        ]);
        assert!(guard(&map, HOST).is_err());
    }

    #[test]
    fn body_is_parsed_and_identifiers_are_bounded() {
        let body = parse(
            br#"{"workspace":"personal","project":"databank","service":"learn","action":"stop"}"#,
        )
        .unwrap();
        assert_eq!(body.service.as_deref(), Some("learn"));
        assert_eq!(body.action, Action::Stop);
        let body =
            parse(br#"{"workspace":"personal","project":"databank","action":"run"}"#).unwrap();
        assert_eq!(body.service, None);
        assert!(
            parse(br#"{"workspace":"personal","project":"data/bank","action":"run"}"#).is_err()
        );
        assert!(parse(br#"{"workspace":"","project":"databank","action":"run"}"#).is_err());
        assert!(
            parse(br#"{"workspace":"personal","project":"databank","action":"restart"}"#).is_err()
        );
    }

    #[test]
    fn origin_host_comparison_ignores_scheme_port_and_case() {
        assert!(origin_matches("https://box.nord", "box.nord"));
        assert!(origin_matches("https://box.nord:9443", "box.nord"));
        assert!(origin_matches("http://PM.localhost:7100", "pm.localhost"));
        assert!(!origin_matches("https://box.nord.evil.example", "box.nord"));
        assert!(!origin_matches("null", "box.nord"));
    }
}

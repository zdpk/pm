use super::dashboard;
use crate::planning::cache::PortfolioCache;
use bytes::Bytes;
use http_body_util::Full;
use hyper::header::CACHE_CONTROL;
use hyper::{HeaderMap, Method, Response, StatusCode};
use std::sync::Arc;

pub(super) async fn response(
    method: &Method,
    headers: &HeaderMap,
    cache: Arc<PortfolioCache>,
) -> Response<Full<Bytes>> {
    if !dashboard::is_read_method(method) {
        return dashboard::method_not_allowed(method);
    }

    let revalidate = requests_revalidation(headers);
    let snapshot = match tokio::task::spawn_blocking(move || {
        if revalidate {
            cache.revalidate()
        } else {
            cache.get_or_refresh()
        }
    })
    .await
    {
        Ok(Ok(snapshot)) => snapshot,
        Ok(Err(_)) => {
            eprintln!(
                "pm-daemon: project portfolio request failed code=portfolio.refresh_unavailable"
            );
            return dashboard::plain_response(
                method,
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not load the PM project portfolio",
                None,
            );
        }
        Err(_) => {
            eprintln!("pm-daemon: project portfolio request failed code=portfolio.task_failed");
            return dashboard::plain_response(
                method,
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not load the PM project portfolio",
                None,
            );
        }
    };

    dashboard::dashboard_api_response(method, &snapshot)
}

fn requests_revalidation(headers: &HeaderMap) -> bool {
    headers
        .get_all(CACHE_CONTROL)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .filter_map(|directive| directive.split('=').next())
        .any(|name| name.trim().eq_ignore_ascii_case("no-cache"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{load_manifest, save_manifest};
    use crate::models::Project;
    use crate::planning::scanner::ScanOptions;
    use crate::test_support::TestEnv;
    use http_body_util::{BodyExt, Empty};
    use hyper::header::{ALLOW, CONTENT_LENGTH, CONTENT_TYPE, HeaderValue};
    use hyper::service::service_fn;
    use hyper::{Request, body::Incoming};
    use hyper_util::rt::TokioIo;
    use std::convert::Infallible;

    #[tokio::test(flavor = "current_thread")]
    async fn projects_http_contract_supports_get_and_head() {
        let env = TestEnv::new();
        let project_root = env.project_dir("default", "sample");
        std::fs::create_dir_all(&project_root).unwrap();
        std::fs::write(
            project_root.join(".project.yaml"),
            r#"
language: rust
framework: axum
config_version: local
services:
  back:
    dir: .
    dev_cmd: "echo api-command-secret"
    port_kind: backend
"#,
        )
        .unwrap();
        let mut manifest = load_manifest().unwrap();
        let mut project = Project::new(
            "sample".into(),
            "default".into(),
            "sample".into(),
            "sample".into(),
        );
        project.remote = Some("https://credential-like-remote.invalid/repo".into());
        project.note = Some("private-manifest-note".into());
        project.tags = vec!["private-manifest-tag".into()];
        manifest.projects.push(project);
        save_manifest(&manifest).unwrap();
        let config_entries_before = directory_entries(&env.config_dir);
        let project_entries_before = directory_entries(&project_root);
        let cache = Arc::new(PortfolioCache::new(ScanOptions::default()));

        let headers = HeaderMap::new();
        let get = response(&Method::GET, &headers, Arc::clone(&cache)).await;
        assert_eq!(get.status(), StatusCode::OK);
        assert_eq!(
            get.headers().get(CONTENT_TYPE).unwrap(),
            "application/json; charset=utf-8"
        );
        assert_eq!(get.headers().get(CACHE_CONTROL).unwrap(), "no-store");
        assert_eq!(
            get.headers().get("x-content-type-options").unwrap(),
            "nosniff"
        );
        assert_eq!(get.headers().get("referrer-policy").unwrap(), "no-referrer");
        assert!(
            get.headers()
                .get("content-security-policy")
                .unwrap()
                .to_str()
                .unwrap()
                .contains("connect-src 'self'")
        );
        assert!(get.headers().get("access-control-allow-origin").is_none());

        let content_length = get.headers().get(CONTENT_LENGTH).unwrap().clone();
        let body = get.into_body().collect().await.unwrap().to_bytes();
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let body_text = std::str::from_utf8(&body).unwrap();
        for private_value in [
            "credential-like-remote",
            "private-manifest-note",
            "private-manifest-tag",
            "api-command-secret",
        ] {
            assert!(!body_text.contains(private_value));
        }
        let root_fields = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            root_fields,
            [
                "schema_version",
                "generated_at",
                "stale",
                "summary",
                "projects",
                "diagnostics",
            ]
            .into_iter()
            .collect()
        );
        assert_eq!(value["schema_version"], 1);
        assert_eq!(value["stale"], false);
        assert_eq!(value["summary"]["project_count"], 1);
        assert_eq!(value["projects"][0]["id"], "default/sample");

        let head = response(&Method::HEAD, &headers, Arc::clone(&cache)).await;
        assert_eq!(head.status(), StatusCode::OK);
        assert_eq!(
            head.headers().get(CONTENT_TYPE).unwrap(),
            "application/json; charset=utf-8"
        );
        assert_eq!(head.headers().get(CONTENT_LENGTH).unwrap(), content_length);
        assert!(
            head.into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .is_empty()
        );
        assert_eq!(directory_entries(&env.config_dir), config_entries_before);
        assert_eq!(directory_entries(&project_root), project_entries_before);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn isolated_scan_works_through_an_os_selected_loopback_listener() {
        let env = TestEnv::new();
        let project_root = env.project_dir("default", "sample");
        std::fs::create_dir_all(&project_root).unwrap();
        let mut manifest = load_manifest().unwrap();
        manifest.projects.push(Project::new(
            "sample".into(),
            "default".into(),
            "sample".into(),
            "sample".into(),
        ));
        save_manifest(&manifest).unwrap();
        let config_entries_before = directory_entries(&env.config_dir);
        let project_entries_before = directory_entries(&project_root);
        let cache = Arc::new(PortfolioCache::new(ScanOptions::default()));

        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let address = listener.local_addr().unwrap();
        assert_ne!(address.port(), 0);
        let server_cache = Arc::clone(&cache);
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            hyper::server::conn::http1::Builder::new()
                .serve_connection(
                    TokioIo::new(stream),
                    service_fn(move |request: Request<Incoming>| {
                        let cache = Arc::clone(&server_cache);
                        async move {
                            Ok::<_, Infallible>(
                                response(request.method(), request.headers(), cache).await,
                            )
                        }
                    }),
                )
                .await
                .unwrap();
        });

        let stream = tokio::net::TcpStream::connect(address).await.unwrap();
        let (mut sender, connection) =
            hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(TokioIo::new(stream))
                .await
                .unwrap();
        let client = tokio::spawn(async move {
            connection.await.unwrap();
        });
        let request = Request::builder()
            .method(Method::GET)
            .uri("/api/projects")
            .header("host", "pm.local")
            .body(Empty::new())
            .unwrap();
        let api_response = sender.send_request(request).await.unwrap();
        assert_eq!(api_response.status(), StatusCode::OK);
        let body = api_response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).unwrap()["summary"]["project_count"],
            1
        );
        drop(sender);
        server.await.unwrap();
        client.await.unwrap();

        assert_eq!(directory_entries(&env.config_dir), config_entries_before);
        assert_eq!(directory_entries(&project_root), project_entries_before);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn projects_rejects_mutation_before_touching_pm_state() {
        let env = TestEnv::new();
        let manifest_path = env.config_dir.join("manifest.json");
        std::fs::remove_file(&manifest_path).unwrap();
        let cache = Arc::new(PortfolioCache::new(ScanOptions::default()));

        for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            let rejected = response(&method, &HeaderMap::new(), Arc::clone(&cache)).await;
            assert_eq!(rejected.status(), StatusCode::METHOD_NOT_ALLOWED);
            assert_eq!(rejected.headers().get(ALLOW).unwrap(), "GET, HEAD");
            assert_eq!(
                rejected.headers().get("referrer-policy").unwrap(),
                "no-referrer"
            );
            assert!(rejected.headers().get("content-security-policy").is_some());
        }

        assert!(
            !manifest_path.exists(),
            "mutation rejection must not initialize the manifest"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn projects_global_failure_is_sanitized_and_does_not_create_manifest() {
        let env = TestEnv::new();
        let manifest_path = env.config_dir.join("manifest.json");
        std::fs::remove_file(&manifest_path).unwrap();
        let cache = Arc::new(PortfolioCache::new(ScanOptions::default()));

        let response = response(&Method::GET, &HeaderMap::new(), cache).await;

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let text = std::str::from_utf8(&body).unwrap();
        assert_eq!(text, "Could not load the PM project portfolio\n");
        assert!(!text.contains(env.config_dir.to_string_lossy().as_ref()));
        assert!(!manifest_path.exists());
    }

    #[test]
    fn cache_control_no_cache_detection_is_case_insensitive_and_exact() {
        let mut headers = HeaderMap::new();
        headers.append(
            CACHE_CONTROL,
            HeaderValue::from_static("max-age=0, No-Cache"),
        );
        assert!(requests_revalidation(&headers));

        headers.insert(CACHE_CONTROL, HeaderValue::from_static("x-no-cache"));
        assert!(!requests_revalidation(&headers));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn no_cache_request_bypasses_a_fresh_portfolio_ttl() {
        let env = TestEnv::new();
        let first_root = env.project_dir("default", "first");
        std::fs::create_dir_all(&first_root).unwrap();
        let mut manifest = load_manifest().unwrap();
        manifest.projects.push(Project::new(
            "first".into(),
            "default".into(),
            "first".into(),
            "first".into(),
        ));
        save_manifest(&manifest).unwrap();
        let cache = Arc::new(PortfolioCache::new(ScanOptions::default()));
        let normal_headers = HeaderMap::new();

        let first = response(&Method::GET, &normal_headers, Arc::clone(&cache)).await;
        assert_eq!(project_count(first).await, 1);

        let second_root = env.project_dir("default", "second");
        std::fs::create_dir_all(&second_root).unwrap();
        manifest.projects.push(Project::new(
            "second".into(),
            "default".into(),
            "second".into(),
            "second".into(),
        ));
        save_manifest(&manifest).unwrap();

        let cached = response(&Method::GET, &normal_headers, Arc::clone(&cache)).await;
        assert_eq!(project_count(cached).await, 1);

        let mut revalidate_headers = HeaderMap::new();
        revalidate_headers.insert(
            CACHE_CONTROL,
            HeaderValue::from_static("max-age=0, no-cache"),
        );
        let refreshed = response(&Method::GET, &revalidate_headers, cache).await;
        assert_eq!(project_count(refreshed).await, 2);
    }

    async fn project_count(response: Response<Full<Bytes>>) -> u64 {
        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice::<serde_json::Value>(&body).unwrap()["summary"]["project_count"]
            .as_u64()
            .unwrap()
    }

    fn directory_entries(path: &std::path::Path) -> Vec<std::ffi::OsString> {
        let mut entries = std::fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        entries.sort();
        entries
    }
}

//! Reverse-proxy HTTP server.
//!
//! Reads `routes.json` (lazily, mtime-cached) and forwards incoming requests
//! to the upstream port matching the `Host` header. The reserved
//! `pm.localhost` host serves the PM applications dashboard; other unknown
//! hostnames return 404.

use super::dashboard;
use super::dashboard_projects;
use super::lifecycle;
use crate::config::routes_path;
use crate::planning::cache::PortfolioCache;
use crate::planning::scanner::ScanOptions;
use crate::routes::{RoutesData, load_routes};
use anyhow::Result;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::SystemTime;
use tokio::net::TcpListener;
use tokio::sync::{Notify, RwLock};

pub async fn serve(port: u16, dashboard_hosts: Vec<String>, shutdown: Arc<Notify>) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).await?;
    let cache = Arc::new(RwLock::new(RoutesCache::new()));
    let projects_cache = Arc::new(PortfolioCache::new(ScanOptions::default()));
    eprintln!("pm-daemon: proxy listening on http://{addr}");
    eprintln!(
        "pm-daemon: apps dashboard on {}",
        super::dashboard_url(port)
    );

    loop {
        let (stream, _peer) = tokio::select! {
            accept = listener.accept() => match accept {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("pm-daemon: accept error: {e}");
                    continue;
                }
            },
            _ = shutdown.notified() => {
                eprintln!("pm-daemon: proxy shutting down");
                break;
            }
        };

        let cache = cache.clone();
        let projects_cache = projects_cache.clone();
        let dashboard_hosts = dashboard_hosts.clone();
        let io = TokioIo::new(stream);
        tokio::spawn(async move {
            let svc = service_fn(move |req: Request<Incoming>| {
                let cache = cache.clone();
                let projects_cache = projects_cache.clone();
                let dashboard_hosts = dashboard_hosts.clone();
                async move {
                    Ok::<_, Infallible>(
                        handle(req, cache, projects_cache, port, &dashboard_hosts).await,
                    )
                }
            });
            if let Err(e) = http1::Builder::new()
                .serve_connection(io, svc)
                .with_upgrades()
                .await
            {
                // Connection errors are common (client disconnects); log only.
                let msg = e.to_string();
                if !msg.contains("incomplete message") {
                    eprintln!("pm-daemon: connection error: {msg}");
                }
            }
        });
    }
    Ok(())
}

type ProxyBody = http_body_util::combinators::UnsyncBoxBody<Bytes, hyper::Error>;

fn full_body(body: Full<Bytes>) -> ProxyBody {
    body.map_err(|never| match never {}).boxed_unsync()
}

async fn handle(
    req: Request<Incoming>,
    cache: Arc<RwLock<RoutesCache>>,
    projects_cache: Arc<PortfolioCache>,
    proxy_port: u16,
    dashboard_hosts: &[String],
) -> Response<ProxyBody> {
    let host_header = req
        .headers()
        .get(hyper::header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(|h| h.to_string());

    let host = match host_header {
        Some(h) => strip_port(&h),
        None => {
            return error(StatusCode::BAD_REQUEST, "Missing Host header");
        }
    };

    if dashboard::is_dashboard_host(&host, dashboard_hosts) {
        if is_projects_api_path(req.uri().path()) {
            return dashboard_projects::response(req.method(), req.headers(), projects_cache)
                .await
                .map(full_body);
        }
        if req.uri().path() == "/api/lifecycle" {
            return lifecycle::response(req, &host).await.map(full_body);
        }

        let routes = {
            let mut guard = cache.write().await;
            guard.refresh_if_changed();
            guard.snapshot()
        };
        return dashboard::response(req.method(), req.uri().path(), &routes, proxy_port)
            .await
            .map(full_body);
    }

    let upstream_port = {
        let mut guard = cache.write().await;
        guard.refresh_if_changed();
        guard.lookup(&host)
    };

    let upstream_port = match upstream_port {
        Some(p) => p,
        None => {
            return error(
                StatusCode::NOT_FOUND,
                &format!("No pm route for hostname '{host}'"),
            );
        }
    };

    match forward(req, upstream_port).await {
        Ok(resp) => resp,
        Err(e) => error(
            StatusCode::BAD_GATEWAY,
            &format!("upstream error on port {upstream_port}: {e}"),
        ),
    }
}

pub(super) async fn forward(
    mut req: Request<Incoming>,
    upstream_port: u16,
) -> Result<Response<ProxyBody>> {
    use hyper::client::conn::http1::handshake;

    let downstream_upgrade = is_upgrade_request(&req).then(|| hyper::upgrade::on(&mut req));
    let stream = tokio::net::TcpStream::connect(("127.0.0.1", upstream_port)).await?;
    let io = TokioIo::new(stream);
    let (mut sender, conn) = handshake(io).await?;
    tokio::spawn(async move {
        if let Err(e) = conn.with_upgrades().await {
            // Upstream HTTP framing errors are usually transient.
            let _ = e;
        }
    });

    // Strip hop-by-hop headers per RFC 7230 §6.1
    let (mut parts, body) = req.into_parts();
    parts.headers.remove("proxy-connection");
    parts.headers.remove(hyper::header::TRANSFER_ENCODING);
    parts.headers.remove("keep-alive");
    if downstream_upgrade.is_some() {
        // Upgrade and Connection are hop-by-hop too, but a WebSocket proxy
        // must forward them to establish the upstream upgraded connection.
        parts.headers.insert(
            hyper::header::CONNECTION,
            hyper::header::HeaderValue::from_static("upgrade"),
        );
    } else {
        parts.headers.remove(hyper::header::CONNECTION);
        parts.headers.remove(hyper::header::UPGRADE);
    }
    let outgoing = Request::from_parts(parts, body);

    let mut resp = sender.send_request(outgoing).await?;
    if resp.status() == StatusCode::SWITCHING_PROTOCOLS
        && let Some(downstream_upgrade) = downstream_upgrade
    {
        let upstream_upgrade = hyper::upgrade::on(&mut resp);
        let (parts, _body) = resp.into_parts();
        tokio::spawn(async move {
            match tokio::try_join!(downstream_upgrade, upstream_upgrade) {
                Ok((downstream, upstream)) => {
                    let mut downstream = TokioIo::new(downstream);
                    let mut upstream = TokioIo::new(upstream);
                    if let Err(error) =
                        tokio::io::copy_bidirectional(&mut downstream, &mut upstream).await
                    {
                        eprintln!("pm-daemon: upgrade tunnel error: {error}");
                    }
                }
                Err(error) => eprintln!("pm-daemon: upgrade handshake error: {error}"),
            }
        });
        return Ok(Response::from_parts(
            parts,
            full_body(Full::new(Bytes::new())),
        ));
    }

    Ok(resp.map(BodyExt::boxed_unsync))
}

fn is_upgrade_request<B>(req: &Request<B>) -> bool {
    req.version() == hyper::Version::HTTP_11
        && req.headers().contains_key(hyper::header::UPGRADE)
        && req
            .headers()
            .get_all(hyper::header::CONNECTION)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(','))
            .any(|token| token.trim().eq_ignore_ascii_case("upgrade"))
}

fn strip_port(host: &str) -> String {
    match host.rsplit_once(':') {
        Some((h, _port)) => h.to_string(),
        None => host.to_string(),
    }
}

fn is_projects_api_path(path: &str) -> bool {
    path == "/api/projects"
}

pub(super) fn error(status: StatusCode, msg: &str) -> Response<ProxyBody> {
    Response::builder()
        .status(status)
        .header("content-type", "text/plain; charset=utf-8")
        .body(full_body(Full::new(Bytes::from(format!("{}\n", msg)))))
        .unwrap()
}

// ── routes.json mtime-cached lookup ──

struct RoutesCache {
    data: RoutesData,
    mtime: Option<SystemTime>,
}

impl RoutesCache {
    fn new() -> Self {
        Self {
            data: RoutesData::default(),
            mtime: None,
        }
    }

    fn refresh_if_changed(&mut self) {
        let path = routes_path();
        let cur_mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        if cur_mtime != self.mtime {
            match load_routes() {
                Ok(d) => {
                    self.data = d;
                    self.mtime = cur_mtime;
                }
                Err(e) => {
                    // Tolerate mid-write states; keep previous cache.
                    eprintln!("pm-daemon: routes reload error (ignored): {e}");
                }
            }
        }
    }

    fn lookup(&self, hostname: &str) -> Option<u16> {
        self.data
            .entries
            .iter()
            .find(|e| e.hostname.eq_ignore_ascii_case(hostname))
            .map(|e| e.upstream_port)
    }

    fn snapshot(&self) -> RoutesData {
        self.data.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_port_with_port() {
        assert_eq!(strip_port("api.work.localhost:7100"), "api.work.localhost");
    }

    #[test]
    fn strip_port_without_port() {
        assert_eq!(strip_port("api.work.localhost"), "api.work.localhost");
    }

    #[test]
    fn dashboard_url_uses_configured_proxy_port() {
        assert_eq!(
            super::super::dashboard_url(7100),
            "http://pm.localhost:7100/"
        );
        assert_eq!(super::super::dashboard_url(80), "http://pm.localhost/");
    }

    #[test]
    fn projects_api_path_is_exact_and_process_path_remains_separate() {
        assert!(is_projects_api_path("/api/projects"));
        assert!(!is_projects_api_path("/api/projects/"));
        assert!(!is_projects_api_path("/api/dashboard"));
    }

    #[test]
    fn websocket_upgrade_requires_connection_token_and_upgrade_header() {
        let websocket = Request::builder()
            .header(hyper::header::CONNECTION, "keep-alive, Upgrade")
            .header(hyper::header::UPGRADE, "websocket")
            .body(())
            .unwrap();
        assert!(is_upgrade_request(&websocket));

        let missing_connection = Request::builder()
            .header(hyper::header::UPGRADE, "websocket")
            .body(())
            .unwrap();
        assert!(!is_upgrade_request(&missing_connection));

        let missing_upgrade = Request::builder()
            .header(hyper::header::CONNECTION, "upgrade")
            .body(())
            .unwrap();
        assert!(!is_upgrade_request(&missing_upgrade));

        let http_10 = Request::builder()
            .version(hyper::Version::HTTP_10)
            .header(hyper::header::CONNECTION, "upgrade")
            .header(hyper::header::UPGRADE, "websocket")
            .body(())
            .unwrap();
        assert!(!is_upgrade_request(&http_10));
    }

    #[tokio::test]
    async fn websocket_upgrade_tunnels_bytes_in_both_directions() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let upstream_listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let upstream_port = upstream_listener.local_addr().unwrap().port();
        let upstream_task = tokio::spawn(async move {
            let (stream, _) = upstream_listener.accept().await.unwrap();
            let service = service_fn(|mut req: Request<Incoming>| async move {
                assert!(is_upgrade_request(&req));
                let upgrade = hyper::upgrade::on(&mut req);
                tokio::spawn(async move {
                    let upgraded = upgrade.await.unwrap();
                    let mut io = TokioIo::new(upgraded);
                    let mut received = [0_u8; 18];
                    io.read_exact(&mut received).await.unwrap();
                    assert_eq!(&received, b"downstream-to-up!!");
                    io.write_all(b"upstream-to-down!!").await.unwrap();
                });

                Ok::<_, Infallible>(
                    Response::builder()
                        .status(StatusCode::SWITCHING_PROTOCOLS)
                        .header(hyper::header::CONNECTION, "Upgrade")
                        .header(hyper::header::UPGRADE, "websocket")
                        .body(Full::new(Bytes::new()))
                        .unwrap(),
                )
            });
            http1::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .with_upgrades()
                .await
                .unwrap();
        });

        let proxy_listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let proxy_addr = proxy_listener.local_addr().unwrap();
        let proxy_task = tokio::spawn(async move {
            let (stream, _) = proxy_listener.accept().await.unwrap();
            let service = service_fn(move |req: Request<Incoming>| async move {
                Ok::<_, Infallible>(forward(req, upstream_port).await.unwrap())
            });
            http1::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .with_upgrades()
                .await
                .unwrap();
        });

        let exchange = tokio::time::timeout(std::time::Duration::from_secs(3), async move {
            let mut client = tokio::net::TcpStream::connect(proxy_addr).await.unwrap();
            client
                .write_all(
                    b"GET /_next/webpack-hmr HTTP/1.1\r\nHost: studio.example\r\nConnection: keep-alive, Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
                )
                .await
                .unwrap();

            let mut head = Vec::new();
            while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                let mut byte = [0_u8; 1];
                client.read_exact(&mut byte).await.unwrap();
                head.push(byte[0]);
            }
            let head = String::from_utf8(head).unwrap().to_ascii_lowercase();
            assert!(head.starts_with("http/1.1 101 "));
            assert!(head.contains("connection: upgrade\r\n"));
            assert!(head.contains("upgrade: websocket\r\n"));

            client.write_all(b"downstream-to-up!!").await.unwrap();
            let mut received = [0_u8; 18];
            client.read_exact(&mut received).await.unwrap();
            assert_eq!(&received, b"upstream-to-down!!");
        })
        .await;

        proxy_task.abort();
        upstream_task.abort();
        exchange.expect("WebSocket proxy exchange timed out");
    }
}

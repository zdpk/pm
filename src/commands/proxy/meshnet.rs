//! Additional HTTP listeners on the local machine's Meshnet address. The
//! daemon owns the sockets; the on-disk registries remain the service authority.

use super::{dashboard, reverse};
use crate::config::load_manifest_read_only;
use crate::models::{DevConfig, PortKind};
use crate::{routes, services};
use anyhow::{Context, Result, ensure};
use hyper::header::{HOST, HeaderValue};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::{Ipv4Addr, SocketAddrV4, ToSocketAddrs};
use std::sync::{LazyLock, OnceLock, RwLock, mpsc};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::task::{JoinHandle, JoinSet};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Status {
    pub dashboard: Option<String>,
    pub services: HashMap<String, String>,
    pub errors: Vec<String>,
}

static STATUS: LazyLock<RwLock<Status>> = LazyLock::new(Default::default);
type Refresh = mpsc::SyncSender<()>;
static REFRESH: OnceLock<tokio::sync::mpsc::UnboundedSender<Refresh>> = OnceLock::new();

pub(crate) fn status() -> Status {
    STATUS.read().unwrap().clone()
}

/// Called by the blocking service supervisor after committing a registry change.
pub(crate) fn refresh() {
    if let Some(sender) = REFRESH.get() {
        let (done, wait) = mpsc::sync_channel(1);
        if sender.send(done).is_ok() {
            let _ = wait.recv_timeout(Duration::from_secs(3));
        }
    }
}

pub(crate) fn publication_note(workspace: &str, project: &str, service: &str) -> Option<String> {
    REFRESH.get()?;
    refresh();
    let status = status();
    let key = format!("{workspace}/{project}/{service}");
    Some(match status.services.get(&key) {
        Some(url) => format!("→ {url}"),
        None => "(Meshnet unavailable; see pm proxy status)".into(),
    })
}

pub(super) fn valid_host(host: &str) -> bool {
    let Some((label, suffix)) = host.split_once('.') else {
        return false;
    };
    suffix.eq_ignore_ascii_case("nord")
        && !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn resolve(host: &str) -> Result<Ipv4Addr> {
    ensure!(
        valid_host(host),
        "expected the machine's exact .nord hostname"
    );
    let interfaces: Vec<_> = nix::ifaddrs::getifaddrs()?
        .filter(|iface| iface.flags.contains(nix::net::if_::InterfaceFlags::IFF_UP))
        .filter_map(|iface| Some(iface.address?.as_sockaddr_in()?.ip()))
        .collect();
    (host, 0)
        .to_socket_addrs()?
        .find_map(|addr| match addr.ip() {
            std::net::IpAddr::V4(ip)
                if ip.octets()[0] == 100
                    && (64..128).contains(&ip.octets()[1])
                    && interfaces.contains(&ip) =>
            {
                Some(ip)
            }
            _ => None,
        })
        .context("hostname has no local Meshnet IPv4 address")
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    Dashboard,
    Frontend {
        project: String,
        service: String,
        pid: u32,
        generation: u64,
    },
}

impl Target {
    fn current(&self, port: u16) -> bool {
        let Self::Frontend {
            project,
            service,
            pid,
            generation,
        } = self
        else {
            return true;
        };
        services::load()
            .ok()
            .and_then(|mut data| data.projects.get_mut(project)?.remove(service))
            .is_some_and(|state| {
                state.phase == services::ServicePhase::Running
                    && state.pid == *pid
                    && state.generation == *generation
                    && state.port == port
                    && (services::pid_alive(*pid)
                        || state.group_members.iter().any(|(member, token)| {
                            crate::process::process_group(*member) == Some(*pid)
                                && crate::foreground_processes::process_start_token(*member)
                                    .as_ref()
                                    == Some(token)
                        }))
            })
    }
}

fn frontends(config: &DevConfig) -> Result<HashMap<u16, Target>> {
    let mut targets = HashMap::new();
    let services = services::load()?;
    let routes = routes::load_routes()?;
    let ports = dashboard::load_ports_read_only()?;
    let manifest = load_manifest_read_only()?;
    let reserved = [
        0,
        config.proxy_port,
        config.control_port,
        ports.shared.postgres_port,
        ports.shared.redis_port,
    ];
    let live = crate::process::LiveProcesses::read()?;
    for project in manifest.projects {
        let key = format!("{}/{}", project.workspace, project.name);
        let Some(states) = services.projects.get(&key) else {
            continue;
        };
        for (name, state) in states {
            let port = state.port;
            if state.phase != services::ServicePhase::Running
                || state.pid <= 1
                || reserved.contains(&port)
                || dashboard::service_kind(&ports, &key, name, port) != Some(PortKind::Frontend)
                || !routes.entries.iter().any(|r| {
                    r.project_key == key && r.service_key == *name && r.upstream_port == port
                })
                || !live.owns_group(state)
            {
                continue;
            }
            targets.insert(
                port,
                Target::Frontend {
                    project: key.clone(),
                    service: name.clone(),
                    pid: state.pid,
                    generation: state.generation,
                },
            );
        }
    }
    Ok(targets)
}

struct Listener {
    addr: SocketAddrV4,
    target: Target,
    task: JoinHandle<()>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub(super) fn start(config: DevConfig) -> Option<JoinHandle<()>> {
    let host = config.meshnet_host.clone()?;
    let (send, mut requests) = tokio::sync::mpsc::unbounded_channel();
    REFRESH.set(send).expect("one meshnet manager per daemon");
    Some(tokio::spawn(async move {
        let mut listeners = HashMap::new();
        let mut interval = tokio::time::interval(Duration::from_secs(10));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            let reply = tokio::select! {
                _ = interval.tick() => None,
                message = requests.recv() => match message { Some(reply) => Some(reply), None => return },
            };
            let host_copy = host.clone();
            let cfg = config.clone();
            let discovery = tokio::task::spawn_blocking(move || -> Result<_> {
                Ok((resolve(&host_copy)?, frontends(&cfg)))
            })
            .await;
            let mut snapshot = Status::default();
            match discovery.unwrap_or_else(|e| Err(e.into())) {
                Ok((ip, targets)) => {
                    let mut targets = targets.unwrap_or_else(|e| {
                        snapshot.errors.push(format!("service discovery: {e}"));
                        HashMap::new()
                    });
                    targets.insert(config.proxy_port, Target::Dashboard);
                    reconcile(&host, ip, targets, &mut listeners, &mut snapshot).await;
                }
                Err(e) => {
                    snapshot.errors.push(format!("{host}: {e}"));
                    listeners.clear();
                }
            }
            *STATUS.write().unwrap() = snapshot;
            if let Some(reply) = reply {
                let _ = reply.send(());
            }
        }
    }))
}

async fn reconcile(
    host: &str,
    ip: Ipv4Addr,
    targets: HashMap<u16, Target>,
    listeners: &mut HashMap<u16, Listener>,
    status: &mut Status,
) {
    let obsolete: Vec<_> = listeners
        .iter()
        .filter_map(|(port, listener)| {
            (*listener.addr.ip() != ip
                || targets.get(port) != Some(&listener.target)
                || listener.task.is_finished())
            .then_some(*port)
        })
        .collect();
    for port in obsolete {
        if let Some(mut listener) = listeners.remove(&port) {
            listener.task.abort();
            // Release the socket before a new generation binds the same port.
            let _ = (&mut listener.task).await;
        }
    }
    for (port, target) in targets {
        let addr = SocketAddrV4::new(ip, port);
        if let std::collections::hash_map::Entry::Vacant(entry) = listeners.entry(port) {
            match TcpListener::bind(addr).await {
                Ok(socket) => {
                    let task = tokio::spawn(serve(socket, host.to_owned(), port, target.clone()));
                    entry.insert(Listener {
                        addr,
                        target: target.clone(),
                        task,
                    });
                }
                Err(e) => {
                    status.errors.push(format!("{addr}: {e}"));
                    continue;
                }
            }
        }
        let url = format!("http://{host}:{port}/");
        match target {
            Target::Dashboard => status.dashboard = Some(url),
            Target::Frontend {
                project, service, ..
            } => {
                status.services.insert(format!("{project}/{service}"), url);
            }
        }
    }
    status.errors.sort();
}

/// The outer listener accepts only its exact host and port. Dashboard writes
/// also need the dashboard origin, since applications share the DNS hostname.
fn ingress_status<B>(
    req: &Request<B>,
    host: &str,
    port: u16,
    dashboard: bool,
) -> Result<(), StatusCode> {
    let authority = if port == 80 {
        host.to_owned()
    } else {
        format!("{host}:{port}")
    };
    let valid = req
        .headers()
        .get(HOST)
        .and_then(|h| h.to_str().ok())
        .is_some_and(|h| {
            h.eq_ignore_ascii_case(&authority)
                || (port == 80 && h.eq_ignore_ascii_case(&format!("{host}:80")))
        });
    if !valid {
        return Err(StatusCode::MISDIRECTED_REQUEST);
    }
    if dashboard && req.method() == hyper::Method::POST && req.uri().path() == "/api/lifecycle" {
        let origin = req
            .headers()
            .get(hyper::header::ORIGIN)
            .and_then(|h| h.to_str().ok());
        if !origin.is_some_and(|o| o.eq_ignore_ascii_case(&format!("http://{authority}"))) {
            return Err(StatusCode::FORBIDDEN);
        }
    }
    Ok(())
}

async fn serve(listener: TcpListener, host: String, port: u16, target: Target) {
    let mut connections = JoinSet::new();
    loop {
        let accepted = tokio::select! {
            _ = connections.join_next(), if !connections.is_empty() => continue,
            result = listener.accept() => result,
        };
        let Ok((stream, _)) = accepted else { return };
        let host = host.clone();
        let target = target.clone();
        connections.spawn(async move {
            let service = service_fn(move |mut req: Request<hyper::body::Incoming>| {
                let authority = format!("{host}:{port}");
                let allowed = ingress_status(&req, &host, port, target == Target::Dashboard);
                let target = target.clone();
                async move {
                    let response = if let Err(status) = allowed {
                        reverse::error(status, "Unrecognized Meshnet authority or origin")
                    } else if !tokio::task::spawn_blocking({
                        let t = target.clone();
                        move || t.current(port)
                    })
                    .await
                    .unwrap_or(false)
                    {
                        reverse::error(StatusCode::SERVICE_UNAVAILABLE, "Service stopped")
                    } else {
                        if target != Target::Dashboard {
                            // Dev servers accept loopback Host. Preserve the external
                            // authority for redirects and Origin-aware frameworks.
                            req.headers_mut().insert(
                                HOST,
                                HeaderValue::from_str(&format!("127.0.0.1:{port}")).unwrap(),
                            );
                            req.headers_mut().insert(
                                "x-forwarded-host",
                                HeaderValue::from_str(&authority).unwrap(),
                            );
                            req.headers_mut()
                                .insert("x-forwarded-proto", HeaderValue::from_static("http"));
                        }
                        reverse::forward(req, port).await.unwrap_or_else(|e| {
                            reverse::error(StatusCode::BAD_GATEWAY, &e.to_string())
                        })
                    };
                    Ok::<_, Infallible>(response)
                }
            });
            let _ = http1::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .with_upgrades()
                .await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_exact_meshnet_names() {
        for valid in ["m5-air.nord", "X.NORD"] {
            assert!(valid_host(valid));
        }
        for invalid in [
            "x",
            "100.102.60.204",
            "*.nord",
            ".nord",
            "x.nord:7100",
            "a.b.nord",
            "-x.nord",
            "x-.nord",
            " x.nord",
        ] {
            assert!(!valid_host(invalid));
        }
    }

    #[test]
    fn restricts_meshnet_authority_and_lifecycle_origin() {
        let request = |host: &str, origin: &str| {
            Request::post("/api/lifecycle")
                .header(HOST, host)
                .header("origin", origin)
                .body(())
                .unwrap()
        };
        let check =
            |host, origin| ingress_status(&request(host, origin), "m5-air.nord", 7100, true);
        assert_eq!(check("M5-AIR.nord:7100", "http://m5-air.nord:7100"), Ok(()));
        assert_eq!(
            check("m5-air.nord:7101", "http://m5-air.nord:7100"),
            Err(StatusCode::MISDIRECTED_REQUEST)
        );
        assert_eq!(
            check("pm.localhost:7100", "http://m5-air.nord:7100"),
            Err(StatusCode::MISDIRECTED_REQUEST)
        );
        assert_eq!(
            check("m5-air.nord:7100", "http://m5-air.nord:17790"),
            Err(StatusCode::FORBIDDEN)
        );
    }

    #[tokio::test]
    async fn listener_is_advertised_only_after_binding_and_closes_on_withdrawal() {
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let port = occupied.local_addr().unwrap().port();
        let desired = HashMap::from([(port, Target::Dashboard)]);
        let mut listeners = HashMap::new();
        let mut snapshot = Status::default();
        reconcile(
            "box.nord",
            Ipv4Addr::LOCALHOST,
            desired.clone(),
            &mut listeners,
            &mut snapshot,
        )
        .await;
        assert!(snapshot.dashboard.is_none());
        assert_eq!(snapshot.errors.len(), 1);
        drop(occupied);
        let mut snapshot = Status::default();
        reconcile(
            "box.nord",
            Ipv4Addr::LOCALHOST,
            desired,
            &mut listeners,
            &mut snapshot,
        )
        .await;
        assert_eq!(snapshot.dashboard, Some(format!("http://box.nord:{port}/")));
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut stream = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 421"));
        reconcile(
            "box.nord",
            Ipv4Addr::LOCALHOST,
            HashMap::new(),
            &mut listeners,
            &mut Status::default(),
        )
        .await;
        tokio::task::yield_now().await;
        assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await.is_ok());
    }
}

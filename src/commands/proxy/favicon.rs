//! Same-origin site icons from registered service source trees. Works offline
//! and for stopped services, without fetching arbitrary URLs or starting apps.
use super::dashboard;
use bytes::Bytes;
use http_body_util::Full;
use hyper::{Method, Response, StatusCode};
use regex::Regex;
use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;

const MAX_FILE_BYTES: u64 = 512 * 1024;

pub(super) async fn response(method: &Method, path: &str) -> Response<Full<Bytes>> {
    if !dashboard::is_read_method(method) {
        return dashboard::method_not_allowed(method);
    }
    let path = path.to_owned();
    let icon = tokio::task::spawn_blocking(move || registered_icon(&path))
        .await
        .ok()
        .flatten();
    let (status, content_type, bytes) = match icon {
        Some((content_type, bytes)) => (StatusCode::OK, content_type, bytes),
        // An absent favicon is normal; the UI renders initials on decode failure.
        None => (StatusCode::NO_CONTENT, "image/png", Vec::new()),
    };
    let mut builder = Response::builder()
        .status(status)
        .header("content-type", content_type)
        .header("cache-control", "private, max-age=60")
        .header("x-content-type-options", "nosniff")
        .header(
            "content-security-policy",
            "default-src 'none'; style-src 'unsafe-inline'; sandbox",
        );
    if status == StatusCode::OK {
        builder = builder.header("content-length", bytes.len());
    }
    builder
        .body(Full::new(if *method == Method::HEAD {
            Bytes::new()
        } else {
            Bytes::from(bytes)
        }))
        .expect("valid favicon response")
}

fn registered_icon(path: &str) -> Option<(&'static str, Vec<u8>)> {
    let parts: Vec<_> = path.strip_prefix("/api/favicon/")?.split('/').collect();
    if parts.len() != 3 {
        return None;
    }
    let workspace = decode_segment(parts[0])?;
    let project = decode_segment(parts[1])?;
    let service = decode_segment(parts[2])?;
    let manifest = crate::config::load_manifest_read_only().ok()?;
    let project = manifest
        .projects
        .iter()
        .find(|p| p.workspace == workspace && p.name == project)?;
    let pm_config = crate::config::load_config().ok()?;
    let root = crate::state::project_path(&pm_config, &manifest, project)
        .ok()?
        .canonicalize()
        .ok()?;
    let config = crate::project::load_proj_config(&root).ok();
    let dir = if let Some(config) = &config {
        config.services.get(&service)?.dir.as_deref().unwrap_or(".")
    } else if matches!(service.as_str(), "front" | "web" | "frontend") {
        "."
    } else {
        return None;
    };
    let service_root = root.join(dir).canonicalize().ok()?;
    if !service_root.starts_with(&root) {
        return None;
    }
    if let Some(icon) = find_icon(&service_root) {
        return Some(icon);
    }
    // Root-level launch adapters often run a web package in a monorepo.
    // Only inspect the matching service package and conventional frontend
    // packages, never another service's arbitrary directory.
    if service_root == root {
        let mut packages = vec![service.clone(), format!("apps/{service}")];
        if matches!(service.as_str(), "front" | "web" | "frontend") {
            packages.extend(["web", "frontend", "apps/web", "apps/frontend"].map(str::to_owned));
        }
        for package in packages {
            let Some(package_root) = root.join(package).canonicalize().ok() else {
                continue;
            };
            if package_root.starts_with(&root)
                && let Some(icon) = find_icon(&package_root)
            {
                return Some(icon);
            }
        }
    }
    None
}

fn decode_segment(segment: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut chars = segment.bytes();
    while let Some(byte) = chars.next() {
        bytes.push(if byte == b'%' {
            let hi = char::from(chars.next()?).to_digit(16)?;
            let lo = char::from(chars.next()?).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            byte
        });
    }
    let decoded = String::from_utf8(bytes).ok()?;
    if decoded.is_empty()
        || decoded == "."
        || decoded == ".."
        || decoded.contains(['/', '\\', '\0'])
    {
        return None;
    }
    Some(decoded)
}

fn bounded_file(root: &Path, path: &Path) -> Option<Vec<u8>> {
    let path = path.canonicalize().ok()?;
    if !path.starts_with(root) {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MAX_FILE_BYTES).then_some(bytes)
}

fn read_icon(root: &Path, path: &Path) -> Option<(&'static str, Vec<u8>)> {
    let bytes = bounded_file(root, path)?;
    let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if bytes.starts_with(&[0, 0, 1, 0]) {
        "image/x-icon"
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "image/gif"
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        "image/jpeg"
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        "image/webp"
    } else if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
        && std::str::from_utf8(&bytes)
            .ok()?
            .trim_start()
            .starts_with(['<', '\u{feff}'])
        && std::str::from_utf8(&bytes).ok()?.contains("<svg")
    {
        "image/svg+xml"
    } else {
        return None;
    };
    Some((mime, bytes))
}

fn find_icon(root: &Path) -> Option<(&'static str, Vec<u8>)> {
    // Prefer the homepage's explicit icon, including a custom asset filename.
    static LINK: OnceLock<Regex> = OnceLock::new();
    static ATTR: OnceLock<Regex> = OnceLock::new();
    let link = LINK.get_or_init(|| Regex::new(r"(?is)<link\b[^>]*>").unwrap());
    let attr = ATTR.get_or_init(|| {
        Regex::new(r#"(?is)\b(rel|href)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).unwrap()
    });
    for index in ["index.html", "public/index.html", "static/index.html"] {
        let html_path = root.join(index);
        let Some(html) = bounded_file(root, &html_path).and_then(|b| String::from_utf8(b).ok())
        else {
            continue;
        };
        for tag in link.find_iter(&html) {
            let mut rel = "";
            let mut href = "";
            for captures in attr.captures_iter(tag.as_str()) {
                let value = (2..=4).find_map(|i| captures.get(i)).unwrap().as_str();
                if captures[1].eq_ignore_ascii_case("rel") {
                    rel = value;
                } else {
                    href = value;
                }
            }
            if !rel
                .split_ascii_whitespace()
                .any(|v| v.eq_ignore_ascii_case("icon"))
                || href.starts_with("//")
                || href.contains(':')
            {
                continue;
            }
            let href = href
                .split(['?', '#'])
                .next()
                .unwrap_or("")
                .trim_start_matches('/');
            if href.is_empty() {
                continue;
            }
            for base in [
                html_path.parent().unwrap().to_path_buf(),
                root.join("public"),
                root.join("static"),
                root.to_path_buf(),
            ] {
                if let Some(icon) = read_icon(root, &base.join(href)) {
                    return Some(icon);
                }
            }
        }
    }
    // Next.js metadata file conventions and common static-site public roots.
    for dir in ["app", "src/app", "public", "static", "."] {
        for name in [
            "favicon.svg",
            "favicon.ico",
            "icon.svg",
            "icon.png",
            "favicon.png",
            "apple-icon.png",
            "apple-touch-icon.png",
        ] {
            if let Some(icon) = read_icon(root, &root.join(dir).join(name)) {
                return Some(icon);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle r="8" cx="8" cy="8"/></svg>"#;

    #[test]
    fn discovers_next_metadata_and_explicit_html_icons() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join("src/app")).unwrap();
        std::fs::create_dir_all(root.join("public/brand")).unwrap();
        std::fs::write(root.join("src/app/icon.svg"), SVG).unwrap();
        assert_eq!(find_icon(&root).unwrap().0, "image/svg+xml");
        let custom = SVG.replace("circle", "ellipse");
        std::fs::write(root.join("public/brand/mark.svg"), &custom).unwrap();
        std::fs::write(
            root.join("index.html"),
            r#"<link href='/brand/mark.svg?v=2' rel='shortcut icon'>"#,
        )
        .unwrap();
        assert_eq!(find_icon(&root).unwrap().1, custom.as_bytes());
    }

    #[test]
    fn rejects_escape_symlinks_oversize_and_html_fallbacks() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.svg"), SVG).unwrap();
        std::os::unix::fs::symlink(outside.path().join("secret.svg"), root.join("favicon.svg"))
            .unwrap();
        assert!(find_icon(&root).is_none());
        std::fs::write(root.join("favicon.ico"), "<html>SPA fallback</html>").unwrap();
        assert!(find_icon(&root).is_none());
        std::fs::write(root.join("icon.png"), vec![0; MAX_FILE_BYTES as usize + 1]).unwrap();
        assert!(find_icon(&root).is_none());
        assert!(decode_segment("%2e%2e").is_none());
        assert!(decode_segment("a%2fb").is_none());
        assert!(decode_segment("%XX").is_none());
        assert_eq!(
            decode_segment("hello%20world").as_deref(),
            Some("hello world")
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn serves_registered_stopped_service_and_head_without_crossing_service_dirs() {
        use crate::config::{load_manifest, save_manifest};
        use crate::models::Project;
        use crate::test_support::TestEnv;
        use http_body_util::BodyExt;
        let env = TestEnv::new();
        let root = env.project_dir("default", "sample");
        std::fs::create_dir_all(root.join("web/public")).unwrap();
        std::fs::create_dir_all(root.join("studio")).unwrap();
        std::fs::write(root.join("web/public/favicon.svg"), SVG).unwrap();
        std::fs::write(root.join(".project.yaml"), "language: ts\nconfig_version: local\nservices:\n  front:\n    dir: web\n  studio:\n    dir: studio\n  web:\n    dir: .\n").unwrap();
        let mut manifest = load_manifest().unwrap();
        manifest.projects.push(Project::new(
            "sample".into(),
            "default".into(),
            "sample".into(),
            "sample".into(),
        ));
        save_manifest(&manifest).unwrap();
        let path = "/api/favicon/default/sample/front";
        let get = response(&Method::GET, path).await;
        assert_eq!(get.status(), StatusCode::OK);
        assert_eq!(get.headers()["content-type"], "image/svg+xml");
        assert_eq!(
            get.into_body().collect().await.unwrap().to_bytes(),
            SVG.as_bytes()
        );
        assert_eq!(
            response(&Method::GET, "/api/favicon/default/sample/web")
                .await
                .status(),
            StatusCode::OK
        );
        let head = response(&Method::HEAD, path).await;
        assert_eq!(head.status(), StatusCode::OK);
        assert_eq!(head.headers()["content-length"], SVG.len().to_string());
        assert!(
            head.into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .is_empty()
        );
        for path in [
            "/api/favicon/default/sample/studio",
            "/api/favicon/default/sample/missing",
            "/api/favicon/default/unregistered/front",
        ] {
            assert_eq!(
                response(&Method::GET, path).await.status(),
                StatusCode::NO_CONTENT
            );
        }
    }

    #[tokio::test]
    async fn absent_icon_and_mutation_http_contract() {
        let response = response(&Method::GET, "/api/favicon/a/b/../bad").await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = super::response(&Method::POST, "/api/favicon/a/b/c").await;
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
}

/**
 * The PM dashboard's four screens, rebuilt on aster.
 *
 * One renderer per screen, parameterised by viewport, so a desktop frame and
 * its mobile counterpart cannot drift apart: the difference between them is
 * either a CSS breakpoint or an explicit branch here, never a second copy of
 * the markup.
 *
 * Label text comes from the dashboard's own display helpers (`humanizeState`,
 * `taskProgressText`, `changeValidationSummary`, `projectStackSummary`,
 * `formatTimestamp`) rather than from hand-typed strings, so a frame cannot
 * show a label the app would never produce.
 */
import {
  changeValidationSummary,
  formatTimestamp,
  humanizeState,
  projectStackSummary,
  taskProgressText,
} from "../../src/project-display";
import { projectNeedsAttention } from "../../src/dashboard-projects";
import type {
  ArtifactReadiness,
  ChangeSummary,
  ProjectDiagnostic,
  ProjectPortfolioEntry,
} from "../../src/dashboard-projects";
import {
  getRouteWarning,
  isProcessRunning,
  type DashboardApp,
} from "../../src/dashboard";
import {
  DETAIL_PROJECT,
  FRONTENDS,
  PORTFOLIO_DIAGNOSTICS,
  PORTFOLIO_GENERATED_AT,
  PORTFOLIO_SUMMARY,
  PROJECTS,
  REFRESH_ERROR,
  SPARSE_PROJECT,
  SUPPORTING,
  type FrontendApp,
} from "./data";
import { icon } from "./icons";
import { escapeHtml } from "./css";

export type Viewport = "desktop" | "mobile";

/* ── state → badge ─────────────────────────────────────────────────────────
 * The dashboard sorts every derived state into four buckets. aster ships
 * exactly four badge treatments, and they line up one to one — which is why
 * this migration needs no new colour token:
 *
 *   positive  → as-badge--ok         status green, dotted marker
 *   negative  → as-badge--danger     status red
 *   neutral   → as-badge             plain hairline, no hue
 *   otherwise → as-badge--tentative  warn ink on a dashed hairline
 *
 * The fourth bucket is the interesting one. Today it is a *filled* amber chip,
 * which makes an unrecognised state the loudest thing in the row and shaped
 * exactly like a real warning. aster keeps the warn hue but drops the fill and
 * dashes the border, so what separates "not established" from "warning" is the
 * border style rather than the tone.                                         */
const POSITIVE = new Set([
  "active",
  "available",
  "configured",
  "present",
  "ready",
  "tasks_complete",
  "valid",
]);
const NEGATIVE = new Set([
  "error",
  "invalid",
  "invalid_link",
  "invalid_path",
  "not_file",
  "too_large",
  "unreadable",
  "unsupported_version",
]);
const NEUTRAL = new Set([
  "archived",
  "manifest_cache",
  "no_active_changes",
  "no_tasks",
  "not_configured",
  "skipped",
  "unavailable",
]);

export function stateBadge(state: string, label?: string): string {
  const text = escapeHtml(label ?? humanizeState(state));
  if (POSITIVE.has(state)) {
    return `<span class="as-badge as-badge--ok"><span class="as-badge__dot"></span>${text}</span>`;
  }
  if (NEGATIVE.has(state)) {
    return `<span class="as-badge as-badge--danger"><span class="as-badge__dot"></span>${text}</span>`;
  }
  if (NEUTRAL.has(state)) {
    return `<span class="as-badge">${text}</span>`;
  }
  return `<span class="as-badge as-badge--tentative"><span class="as-badge__dot"></span>${text}</span>`;
}

const freshness = (value?: string) =>
  value
    ? `<time datetime="${value}">${escapeHtml(formatTimestamp(value))}</time>`
    : `<span class="as-quiet">Not available</span>`;

const monogram = (project: ProjectPortfolioEntry) => {
  const initials = project.product.name
    .split(/[\s_-]+/)
    .slice(0, 2)
    .map((part) => part.charAt(0))
    .join("")
    .toUpperCase();
  return escapeHtml(initials || project.project.charAt(0).toUpperCase());
};

/* ── shell ─────────────────────────────────────────────────────────────────*/

interface Metric {
  label: string;
  value: number;
  attention?: boolean;
}

/**
 * `system` is checked by default because it is the absence of an override:
 * aster's light-dark() already follows the OS, so the toggle only ever writes
 * a data-theme when the reader wants to overrule it.
 */
export function themeToggle(active: "system" | "light" | "dark" = "system"): string {
  const item = (value: string, label: string, name: string) =>
    `<button type="button" role="radio" aria-checked="${value === active}" aria-label="${label}">` +
    `${icon(name, 13)}</button>`;
  return `<div class="as-segmented" role="radiogroup" aria-label="Theme">
        ${item("system", "Follow system theme", "monitor")}
        ${item("light", "Light theme", "sun")}
        ${item("dark", "Dark theme", "moon")}
      </div>`;
}

function shell(
  active: "processes" | "projects",
  railLabel: string,
  metrics: Metric[] | null,
  opts: { paused?: boolean; refreshing?: boolean } = {},
): string {
  const link = (view: "processes" | "projects", label: string) =>
    `<a class="pm-nav__link" href="#/${view}"${
      view === active ? ' aria-current="page"' : ""
    }>${label}</a>`;

  const rail = metrics
    ? metrics
        .map(
          (m) =>
            `<span class="pm-metric${m.attention ? " is-attention" : ""}">` +
            `<span class="pm-metric__value">${m.value}</span> ${escapeHtml(m.label)}</span>`,
        )
        .join("\n        ")
    : ['<span class="as-skeleton" style="width:74px;height:12px"></span>',
       '<span class="as-skeleton" style="width:88px;height:12px"></span>',
       '<span class="as-skeleton" style="width:104px;height:12px"></span>'].join("\n        ");

  return `<header class="pm-shell">
  <div class="pm-shell__inner">
    <div class="pm-shell__brand">
      <a class="pm-wordmark" href="#/processes" aria-label="PM dashboard home">PM</a>
      <nav class="pm-nav" aria-label="Dashboard views">
        ${link("processes", "Processes")}
        ${link("projects", "Projects")}
      </nav>
    </div>
    <div class="pm-rail" aria-label="${escapeHtml(railLabel)} summary">
      <span class="pm-rail__label">${escapeHtml(railLabel)}</span>
        ${rail}
    </div>
    <div class="pm-shell__theme">
      ${themeToggle()}
    </div>
    <div class="pm-shell__actions">
      <button class="as-btn as-btn--secondary as-btn--sm" aria-pressed="${Boolean(opts.paused)}">
        ${icon(opts.paused ? "play" : "pause", 13)}<span class="pm-btn-label">${
          opts.paused ? "Resume" : "Pause"
        }</span>
      </button>
      <button class="as-btn as-btn--secondary as-btn--sm"${opts.refreshing ? " disabled" : ""}>
        ${icon("refresh-cw", 13)}<span class="pm-btn-label">Refresh</span>
      </button>
    </div>
  </div>
</header>`;
}

const sectionHead = (id: string, title: string, count: string, note?: string) =>
  `<div class="as-section-head">
      <h2 class="as-section-head__title" id="${id}">${escapeHtml(title)}</h2>
      <span class="as-section-head__count">${escapeHtml(count)}</span>
      ${note ? `<span class="as-section-head__note">${escapeHtml(note)}</span>` : ""}
    </div>`;

/* ── processes ─────────────────────────────────────────────────────────────*/

const IMAGES: Record<string, string> = {
  "prod/korion/studio": "korion-studio",
  "personal/social-manager/front": "social-manager",
  "prod/topclass/front": "topclass",
};

function processBadges(app: DashboardApp): string {
  const running = isProcessRunning(app.status);
  const warning = getRouteWarning(app.status);
  return [
    running
      ? '<span class="as-badge as-badge--ok"><span class="as-badge__dot"></span>Running</span>'
      : '<span class="as-badge">Stopped</span>',
    warning
      ? `<span class="as-badge as-badge--danger"><span class="as-badge__dot"></span>${warning}</span>`
      : "",
    `<span class="as-badge">${app.mode === "background" ? "Background" : "Foreground"}</span>`,
  ]
    .filter(Boolean)
    .join("\n          ");
}

function appCard(entry: FrontendApp): string {
  const { app, open } = entry;
  const identity = `${app.workspace}/${app.project}/${app.service}`;
  const image = IMAGES[identity];
  const media = image
    ? `<img src="../assets/${image}.jpg" alt="" width="640" height="480" loading="eager">`
    : `<div class="pm-app__placeholder">${icon("box", 24)}<span>${escapeHtml(entry.displayName)}</span></div>`;

  const foot = open
    ? `<span class="pm-app__open">Open via ${open.kind} :${open.port} ${icon("arrow-up-right", 13)}</span>`
    : `<span class="as-muted">Route unavailable</span>`;

  const body = `<div class="pm-app__body">
      <div class="pm-app__head">
        <div>
          <span class="pm-app__path">${app.workspace} / ${app.project} / ${app.service}</span>
          <h3 class="pm-app__title">${escapeHtml(entry.displayName)}</h3>
        </div>
        <div class="pm-app__tags">
          ${processBadges(app)}
        </div>
      </div>
      <p class="pm-app__desc">${escapeHtml(entry.description)}</p>
      <dl class="pm-facts">
        <div><dt>Port</dt><dd>${app.upstream_port ?? "—"}</dd></div>
        <div><dt>PID</dt><dd>${app.pid}</dd></div>
        <div><dt>Started</dt><dd>${escapeHtml(app.started_at)}</dd></div>
      </dl>
      <div class="pm-app__foot">${foot}</div>
    </div>`;

  const inner = `<div class="pm-app__media">${media}</div>\n    ${body}`;

  return open
    ? `<a class="pm-app" href="#" aria-label="Open ${escapeHtml(entry.displayName)} via ${open.kind}">\n    ${inner}\n  </a>`
    : `<article class="pm-app is-unavailable" aria-label="${escapeHtml(entry.displayName)} is unavailable">\n    ${inner}\n  </article>`;
}

function supportingTable(): string {
  const rows = SUPPORTING.map((app) => {
    const running = isProcessRunning(app.status);
    const warning = getRouteWarning(app.status);
    return `<tr>
          <td>${app.workspace} / ${app.project} / ${app.service}</td>
          <td><span class="as-status${running ? " as-status--ok" : ""}">${running ? "Running" : "Stopped"}</span>${
            warning
              ? `<br><span class="as-status as-status--danger">${warning}</span>`
              : ""
          }</td>
          <td>${app.mode === "background" ? "Background" : "Foreground"}</td>
          <td class="as-num">${app.upstream_port ?? "—"}</td>
          <td class="as-num">${app.pid}</td>
          <td>${escapeHtml(app.started_at)}</td>
        </tr>`;
  }).join("\n        ");

  return `<div class="as-table-wrap">
      <table class="as-table">
        <thead>
          <tr>
            <th>Workspace / service</th><th>Status</th><th>Mode</th>
            <th class="as-num">Port</th><th class="as-num">PID</th><th>Started</th>
          </tr>
        </thead>
        <tbody>
        ${rows}
        </tbody>
      </table>
    </div>`;
}

function supportingList(): string {
  const items = SUPPORTING.map((app) => {
    const running = isProcessRunning(app.status);
    const warning = getRouteWarning(app.status);
    return `<li>
        <div style="display:grid;gap:var(--as-sp-2);width:100%">
          <div style="display:flex;align-items:flex-start;justify-content:space-between;gap:var(--as-sp-3)">
            <div>
              <span class="pm-identity__name">${app.project} / ${app.service}</span>
              <span class="pm-identity__path">${app.workspace}</span>
            </div>
            <div class="pm-app__tags">
              <span class="as-badge${running ? " as-badge--ok" : ""}">${running ? '<span class="as-badge__dot"></span>Running' : "Stopped"}</span>
              ${warning ? `<span class="as-badge as-badge--danger"><span class="as-badge__dot"></span>${warning}</span>` : ""}
            </div>
          </div>
          <dl class="pm-facts">
            <div><dt>Port</dt><dd>${app.upstream_port ?? "—"}</dd></div>
            <div><dt>PID</dt><dd>${app.pid}</dd></div>
            <div><dt>Started</dt><dd>${escapeHtml(app.started_at)}</dd></div>
          </dl>
        </div>
      </li>`;
  }).join("\n      ");

  return `<ul class="pm-list">\n      ${items}\n    </ul>`;
}

function processesDefault(viewport: Viewport): string {
  return `<main class="pm-main">
  <h1 class="as-sr-only" id="page-title">Processes</h1>
  <section class="pm-section" aria-labelledby="frontends-title">
    ${sectionHead("frontends-title", "Frontend applications", String(FRONTENDS.length))}
    <div class="pm-apps">
  ${FRONTENDS.map(appCard).join("\n  ")}
    </div>
  </section>
  <section class="pm-section" aria-labelledby="supporting-title">
    ${sectionHead("supporting-title", "Backend & other processes", String(SUPPORTING.length))}
    ${viewport === "desktop" ? supportingTable() : supportingList()}
  </section>
</main>`;
}

function processesLoading(): string {
  const card = `<div class="pm-skeleton-card">
      <span class="as-skeleton" style="width:100%;aspect-ratio:4/3"></span>
      <span class="as-skeleton" style="width:96px;height:10px"></span>
      <span class="as-skeleton" style="width:150px;height:18px"></span>
      <span class="as-skeleton" style="width:100%;height:34px"></span>
      <span class="as-skeleton" style="width:100%;height:44px"></span>
    </div>`;
  return `<main class="pm-main" aria-busy="true">
  <h1 class="as-sr-only" id="page-title">Processes</h1>
  <section class="pm-section" aria-labelledby="frontends-title" aria-label="Dashboard loading">
    ${sectionHead("frontends-title", "Frontend applications", "—")}
    <div class="pm-apps">
    ${[card, card, card].join("\n    ")}
    </div>
  </section>
</main>`;
}

function processesEmpty(): string {
  return `<main class="pm-main">
  <h1 class="as-sr-only" id="page-title">Processes</h1>
  ${emptyState(
    "box",
    "No PM processes are running",
    "Start an application through PM and it will appear here automatically.",
  )}
</main>`;
}

function processesError(): string {
  return `<main class="pm-main">
  <h1 class="as-sr-only" id="page-title">Processes</h1>
  <div class="as-alert as-alert--danger" role="status">
    <div><span class="as-alert__title">Dashboard unavailable</span> — the proxy answered <code>503</code> for /api/dashboard.</div>
  </div>
  <div class="pm-empty-wrap">
    <div class="as-empty">
      <p class="as-empty__title">PM could not read the process snapshot.</p>
      <p class="as-empty__hint">The last successful poll was 4 minutes ago. Nothing has been started or stopped by this view.</p>
      <button class="as-btn as-btn--secondary as-btn--sm">${icon("refresh-cw", 13)} Try again</button>
    </div>
  </div>
</main>`;
}

/* ── projects overview ─────────────────────────────────────────────────────*/

/** Mirrors VISIBLE_CHANGES in projects-overview.tsx — see C-05 for why. */
const VISIBLE_CHANGES = 3;

function changeChips(project: ProjectPortfolioEntry): string {
  const changes = project.planning.active_changes;
  if (changes.length === 0) {
    return `<span class="as-quiet">No active changes</span>`;
  }
  const hidden = changes.length - VISIBLE_CHANGES;
  const chips = changes
    .slice(0, VISIBLE_CHANGES)
    .map(
      (change) =>
        `<span class="pm-change-chip" title="${escapeHtml(change.id)}: ${taskProgressText(change.tasks)} tasks">` +
        `<span class="pm-change-chip__id">${escapeHtml(change.id)}</span>` +
        `<span class="pm-change-chip__ratio">${escapeHtml(taskProgressText(change.tasks))}</span></span>`,
    )
    .join("\n            ");
  return `<span class="pm-changes">
            <span class="pm-changes__count">${changes.length} active ${changes.length === 1 ? "change" : "changes"}</span>
            ${chips}
            ${hidden > 0 ? `<span class="pm-changes__more">+${hidden} more</span>` : ""}
          </span>`;
}

function filters(resultCount: number, cleared: boolean): string {
  const select = (label: string, value: string, active: boolean) =>
    `<button class="as-select${active ? " is-active" : ""}">` +
    `<span class="as-select__label">${label}</span>` +
    `<span class="as-select__value">${escapeHtml(value)}</span>` +
    `<span class="as-select__caret">▾</span></button>`;

  return `<div class="pm-filters">
      <div class="pm-filters__row">
        ${select("Workspace", cleared ? "personal" : "All", cleared)}
        ${select("Status", "All", false)}
        ${select("Stage", cleared ? "Sunset" : "All", cleared)}
        ${select("Attention", "All", false)}
        <label class="as-search">
          ${icon("search", 14)}
          <input type="search" placeholder="Search projects"${cleared ? ' value="deploy"' : ""}>
        </label>
      </div>
      <div class="pm-filters__result">
        <p aria-live="polite">Showing <strong>${resultCount}</strong> of <strong>${PROJECTS.length}</strong> projects</p>
        ${cleared ? `<button class="as-btn as-btn--ghost as-btn--sm">Clear filters</button>` : ""}
      </div>
    </div>`;
}

function portfolioTable(): string {
  const rows = PROJECTS.map((project) => {
    const validation = changeValidationSummary(project.planning.active_changes);
    const attention = projectNeedsAttention(project);
    return `<tr>
          <td>
            <a class="pm-identity-link pm-identity" href="#/projects/${project.workspace}/${project.project}">
              <span class="pm-monogram" aria-hidden="true">${monogram(project)}</span>
              <span style="min-width:0">
                <span class="pm-identity__name">${escapeHtml(project.product.name)}</span>
                <span class="pm-identity__path">${project.workspace} / ${project.project} · ${escapeHtml(projectStackSummary(project))}</span>
              </span>
            </a>
            <p class="pm-summary">${escapeHtml(project.product.summary ?? "No product summary")}</p>
          </td>
          <td>
            <span class="pm-cell-stack">
              ${stateBadge(project.product.status ?? project.product.state)}
              <span class="as-quiet" style="font-size:var(--as-t-2xs)">${escapeHtml(
                project.product.stage
                  ? humanizeState(project.product.stage)
                  : humanizeState(project.product.state),
              )}</span>
            </span>
          </td>
          <td>
            <span class="pm-cell-stack">
              ${stateBadge(project.prd.state)}
              ${
                project.prd.path
                  ? `<span class="as-quiet" style="font-family:var(--as-font-mono);font-size:var(--as-t-2xs)">${escapeHtml(project.prd.path)}</span>`
                  : ""
              }
            </span>
          </td>
          <td>${stateBadge(project.planning.state)}</td>
          <td>${changeChips(project)}</td>
          <td>${stateBadge(validation)}</td>
          <td class="as-muted pm-col-updated" style="font-size:var(--as-t-2xs)">${freshness(project.freshness)}</td>
          <td>${
            attention
              ? `<span class="as-status as-status--danger">Review</span>`
              : `<span class="as-status">None</span>`
          }</td>
        </tr>`;
  }).join("\n        ");

  return `<div class="as-table-wrap">
      <table class="as-table pm-portfolio">
        <thead>
          <tr>
            <th>Project</th><th>Product</th><th>PRD</th><th>Planning</th>
            <th>Active changes</th><th>Validation</th><th>Updated</th><th>Attention</th>
          </tr>
        </thead>
        <tbody>
        ${rows}
        </tbody>
      </table>
    </div>`;
}

function portfolioCards(): string {
  return `<div class="pm-project-cards">
    ${PROJECTS.map((project) => {
      const validation = changeValidationSummary(project.planning.active_changes);
      const attention = projectNeedsAttention(project);
      return `<a class="pm-project-card" href="#/projects/${project.workspace}/${project.project}">
        <span class="pm-identity">
          <span class="pm-monogram" aria-hidden="true">${monogram(project)}</span>
          <span style="min-width:0">
            <span class="pm-identity__name">${escapeHtml(project.product.name)}</span>
            <span class="pm-identity__path">${project.workspace} / ${project.project}</span>
          </span>
        </span>
        <p class="pm-summary" style="margin:0">${escapeHtml(project.product.summary ?? "No product summary")}</p>
        <dl class="as-dl">
          <dt>Product</dt><dd>${stateBadge(project.product.status ?? project.product.state)}</dd>
          <dt>Stack</dt><dd>${escapeHtml(projectStackSummary(project))}</dd>
          <dt>PRD</dt><dd>${stateBadge(project.prd.state)}</dd>
          <dt>Planning</dt><dd>${stateBadge(project.planning.state)}</dd>
          <dt>Validation</dt><dd>${stateBadge(validation)}</dd>
          <dt>Delivery</dt><dd>${changeChips(project)}</dd>
        </dl>
        <span class="pm-project-card__foot">
          <span class="as-muted">Updated ${freshness(project.freshness)}</span>
          ${
            attention
              ? `<span class="as-status as-status--danger">Needs attention</span>`
              : `<span class="as-status">No attention</span>`
          }
        </span>
      </a>`;
    }).join("\n    ")}
  </div>`;
}

const emptyState = (icon_: string, title: string, hint: string, action = "") =>
  `<div class="pm-empty-wrap">
      <div class="as-empty">
        ${icon(icon_, 20)}
        <h1 class="as-empty__title" id="page-title">${escapeHtml(title)}</h1>
        <p class="as-empty__hint">${escapeHtml(hint)}</p>
        ${action}
      </div>
    </div>`;

function projectsLoading(): string {
  return `<main class="pm-main" aria-busy="true">
  <div class="pm-section" aria-label="Projects loading">
    <h1 class="as-sr-only" id="page-title">Loading project portfolio</h1>
    <div class="pm-page-head">
      <span class="as-skeleton" style="width:210px;height:34px"></span>
      <span class="as-skeleton" style="width:100%;max-width:620px;height:16px"></span>
    </div>
    <div class="pm-skeleton-rows">
      ${[0, 1, 2, 3, 4]
        .map(() => `<div><span class="as-skeleton" style="width:100%;height:44px"></span></div>`)
        .join("\n      ")}
    </div>
  </div>
</main>`;
}

function projectsUnavailable(): string {
  return `<main class="pm-main">
  ${emptyState(
    "circle-alert",
    "Project portfolio unavailable",
    REFRESH_ERROR,
    `<button class="as-btn as-btn--secondary as-btn--sm">${icon("refresh-cw", 13)} Try again</button>`,
  )}
</main>`;
}

function projectsEmpty(): string {
  return `<main class="pm-main">
  ${emptyState(
    "folder-kanban",
    "No managed projects",
    "Projects registered in the PM manifest will appear here. This dashboard does not discover or register repositories.",
  )}
</main>`;
}

function projectDetailMissing(): string {
  return `<main class="pm-main">
  ${emptyState(
    "folder-kanban",
    "Project not found",
    "No managed project matches prod / atlas in this snapshot.",
    `<a class="as-btn as-btn--secondary as-btn--sm" href="#/projects">Return to projects</a>`,
  )}
</main>`;
}

function projectsOverview(
  viewport: Viewport,
  state: "default" | "filtered-empty" | "degraded",
): string {
  const empty = state === "filtered-empty";
  const body = empty
    ? `<div class="pm-empty-wrap">
      <div class="as-empty">
        ${icon("search-x", 20)}
        <p class="as-empty__title">No projects match these filters.</p>
        <p class="as-empty__hint">Workspace <code>personal</code>, stage <code>Sunset</code> and the search “deploy” are applied together.</p>
        <button class="as-btn as-btn--secondary as-btn--sm">Clear filters</button>
      </div>
    </div>`
    : viewport === "desktop"
      ? portfolioTable()
      : portfolioCards();

  const banners =
    state === "degraded"
      ? `<div class="as-alert as-alert--warn" role="status">
    <div><span class="as-alert__title">Latest refresh failed.</span> Showing the most recent successful snapshot. <span>${escapeHtml(REFRESH_ERROR)}</span></div>
  </div>
  <div class="as-alert as-alert--warn" role="status">
    <div><span class="as-alert__title">Stale portfolio snapshot.</span> The last successful scan was generated ${PORTFOLIO_GENERATED_AT}.</div>
  </div>
  ${diagnostics(PORTFOLIO_DIAGNOSTICS, "Portfolio diagnostics")}`
      : "";

  return `<main class="pm-main">
  ${banners}
  <div class="pm-page-head">
    <h1 id="page-title">Projects</h1>
    <p>Product intent, technical configuration, active plans, delivery, validation, and source freshness across the managed portfolio.</p>
  </div>
  <section class="pm-section">
    ${filters(empty ? 0 : PROJECTS.length, empty)}
    ${body}
  </section>
  <p class="pm-footnote">Portfolio snapshot generated ${PORTFOLIO_GENERATED_AT}. This view is read-only.</p>
</main>`;
}

/* ── project detail ────────────────────────────────────────────────────────*/

function diagnostics(list: ProjectDiagnostic[], title: string): string {
  if (list.length === 0) return "";
  const worst = list.some((d) => d.severity === "error") ? "danger" : "warn";
  const items = list
    .map(
      (d) =>
        `<li class="pm-diagnostic"><span class="pm-diagnostic__code">${escapeHtml(d.code)}</span>` +
        `<span>${escapeHtml(d.message)}</span></li>`,
    )
    .join("\n        ");
  return `<section class="as-alert as-alert--${worst}" aria-label="${escapeHtml(title)}">
      <div class="pm-diagnostics">
        <span class="as-alert__title">${escapeHtml(title)}</span>
        <ul class="pm-diagnostics__list">
        ${items}
        </ul>
      </div>
    </section>`;
}

function readiness(value?: ArtifactReadiness): string {
  if (!value) return `<span class="as-quiet">Not derived</span>`;
  const parts: [string, string][] = [
    ["Proposal", value.proposal],
    ["Design", value.design],
    ["Tasks", value.tasks],
    ["Specs", value.specs],
  ];
  return `<span class="pm-readiness">
            ${stateBadge(value.ready ? "ready" : "not_ready", value.ready ? "Ready" : "Not ready")}
            ${parts
              .map(([label, state]) => stateBadge(state, `${label}: ${humanizeState(state)}`))
              .join("\n            ")}
          </span>`;
}

function changeOutcome(change: ChangeSummary): string {
  if (change.delivery === "tasks_complete" && change.validation === "unavailable") {
    return "Tasks complete; validation unavailable";
  }
  if (change.delivery === "tasks_complete" && change.validation === "invalid") {
    return "Tasks complete; validation invalid";
  }
  if (change.archive_candidate) return "Archive candidate";
  return change.delivery ? humanizeState(change.delivery) : "Delivery state not derived";
}

function changeItem(change: ChangeSummary): string {
  return `<article class="pm-change">
        <div class="pm-change__grid">
          <div style="min-width:0">
            <h4 class="pm-change__id">${icon("git-pull-request", 13)}<span>${escapeHtml(change.id)}</span>${
              change.archive_candidate ? '<span class="as-badge as-badge--solid">Archive candidate</span>' : ""
            }</h4>
            <p class="as-quiet" style="margin-top:4px;font-size:var(--as-t-2xs)">${
              change.schema ? `Schema: ${escapeHtml(change.schema)}` : "Schema unavailable"
            }</p>
            <p style="margin-top:var(--as-sp-2);font-size:var(--as-t-sm)">${escapeHtml(changeOutcome(change))}</p>
          </div>
          <div>
            <p class="pm-subhead">Planning readiness</p>
            ${readiness(change.readiness)}
          </div>
          <div>
            <p class="pm-subhead">Tasks</p>
            <p class="as-mono" style="margin-top:6px;font-size:var(--as-t-md)">${escapeHtml(taskProgressText(change.tasks))}</p>
          </div>
          <div>
            <p class="pm-subhead">Validation</p>
            <p style="margin-top:6px">${stateBadge(change.validation)}</p>
          </div>
        </div>
        <div class="pm-change__foot">Source updated: ${freshness(change.source_modified_at)}</div>
        ${
          change.diagnostics.length > 0
            ? `<div style="padding:var(--as-sp-3);border-top:1px solid var(--as-rule)">${diagnostics(
                change.diagnostics,
                `${change.id} diagnostics`,
              )}</div>`
            : ""
        }
      </article>`;
}

function productBrief(project: ProjectPortfolioEntry): string {
  return `<section class="pm-panel" aria-labelledby="brief-title">
      <div class="pm-panel__head">
        <h2 id="brief-title" style="font-size:var(--as-t-xl)">${icon("file-text", 16)} Product brief</h2>
        <p>Durable product intent and its canonical PRD pointer.</p>
      </div>
      <p style="font-size:var(--as-t-lg);line-height:var(--as-lh-relaxed)">${escapeHtml(
        project.product.summary ?? "No product summary is available.",
      )}</p>
      <dl class="as-dl">
        <dt>Descriptor</dt><dd>${stateBadge(project.product.state)}</dd>
        <dt>Source</dt><dd>${escapeHtml(humanizeState(project.product.source))}</dd>
        <dt>Lifecycle</dt><dd>${
          project.product.status ? stateBadge(project.product.status) : '<span class="as-quiet">Not configured</span>'
        }</dd>
        <dt>PRD state</dt><dd>${stateBadge(project.prd.state)}</dd>
        <dt>PRD path</dt><dd><span class="as-mono" style="font-size:var(--as-t-xs)">${escapeHtml(
          project.prd.path ?? "Not configured",
        )}</span></dd>
        <dt>PRD updated</dt><dd>${freshness(project.prd.source_modified_at)}</dd>
      </dl>
    </section>`;
}

function stackAndStandards(project: ProjectPortfolioEntry): string {
  const profile = project.technical_profile;
  const services = profile.services
    .map(
      (service) => `<li>
            <span>
              <span class="pm-services__id">${escapeHtml(service.id)}${
                service.primary ? '<span class="as-badge">Primary</span>' : ""
              }</span>
              <span class="pm-services__dir">${escapeHtml(service.directory || ".")}</span>
            </span>
            <span class="pm-services__stack">${escapeHtml(
              [service.language, service.framework].filter(Boolean).join(" / "),
            )}</span>
            <span class="as-quiet" style="font-size:var(--as-t-2xs)">${escapeHtml(
              service.port_kind ? humanizeState(service.port_kind) : "No stable port",
            )}</span>
          </li>`,
    )
    .join("\n          ");

  return `<section class="pm-panel" aria-labelledby="stack-title">
      <div class="pm-panel__head">
        <h2 id="stack-title" style="font-size:var(--as-t-xl)">${icon("boxes", 16)} Stack and standards</h2>
        <p>Recorded technical configuration and available PM guidance.</p>
      </div>
      <dl class="as-dl">
        <dt>Profile</dt><dd>${stateBadge(profile.state)}</dd>
        <dt>Source</dt><dd>${escapeHtml(profile.source ? humanizeState(profile.source) : "Not available")}</dd>
        <dt>Language</dt><dd>${escapeHtml(profile.language ?? "Service-specific")}</dd>
        <dt>Framework</dt><dd>${escapeHtml(profile.framework ?? "Service-specific")}</dd>
        <dt>Config</dt><dd><span class="as-mono">v${escapeHtml(profile.config_version ?? "—")}</span></dd>
        <dt>Updated</dt><dd>${freshness(profile.source_modified_at)}</dd>
      </dl>
      <div>
        <p class="pm-subhead">Standards references</p>
        <dl class="as-dl" style="margin-top:var(--as-sp-2)">
          <dt>PM guide</dt><dd>${
            profile.guide
              ? `<span class="as-mono">${escapeHtml(profile.guide.id)}</span> ${stateBadge(
                  profile.guide.available ? "available" : "missing",
                )}`
              : '<span class="as-quiet">Not recorded</span>'
          }</dd>
          <dt>Repo spec</dt><dd>${
            profile.repo_spec
              ? `<span class="as-mono">${escapeHtml(profile.repo_spec.id)} · v${escapeHtml(profile.repo_spec.version)}</span>`
              : '<span class="as-quiet">Not recorded</span>'
          }</dd>
        </dl>
        <p class="pm-panel__note" style="margin-top:var(--as-sp-3)">Availability and recorded application are shown separately; they are not a standards-compliance claim.</p>
      </div>
      <div>
        <p class="pm-subhead">Services (${profile.services.length})</p>
        ${
          profile.services.length > 0
            ? `<ul class="pm-services" style="margin-top:var(--as-sp-2)">\n          ${services}\n        </ul>`
            : `<p class="as-quiet" style="margin-top:var(--as-sp-2);font-size:var(--as-t-sm)">No service-level technical profile is available.</p>`
        }
      </div>
    </section>`;
}

function projectDetail(project: ProjectPortfolioEntry): string {
  const planning = project.planning;

  return `<main class="pm-main">
  <div class="pm-detail">
    <nav class="as-breadcrumb" aria-label="Breadcrumb">
      <a href="#/projects">${icon("arrow-left", 13)} Projects</a>
      <span>/</span>
      <span aria-current="page">${escapeHtml(project.product.name)}</span>
    </nav>

    <header class="pm-detail__head">
      <div class="pm-detail__title">
        <h1 id="page-title">${escapeHtml(project.product.name)}</h1>
        ${stateBadge(project.product.status ?? project.product.state)}
      </div>
      <p class="pm-detail__lead">${escapeHtml(project.product.summary ?? "")}</p>
      <p class="pm-detail__meta">
        <span>${icon("building", 13)} Workspace <strong>${project.workspace}</strong></span>
        <span>Project <strong>${project.project}</strong></span>
        <span>Last updated ${freshness(project.freshness)}</span>
      </p>
    </header>

    <div class="as-stats">
      <div class="as-stat"><div class="as-stat__key">Stage</div><div class="as-stat__value" style="font-size:var(--as-t-lg);font-family:var(--as-font-sans)">${escapeHtml(
        project.product.stage ? humanizeState(project.product.stage) : "Not configured",
      )}</div></div>
      <div class="as-stat"><div class="as-stat__key">Kind</div><div class="as-stat__value" style="font-size:var(--as-t-lg);font-family:var(--as-font-sans)">${escapeHtml(
        project.product.kind ? humanizeState(project.product.kind) : "Not configured",
      )}</div></div>
      <div class="as-stat"><div class="as-stat__key">PRD</div><div style="margin-top:6px">${stateBadge(
        project.prd.state,
      )} <span class="as-mono as-quiet" style="font-size:var(--as-t-2xs)">${escapeHtml(project.prd.path ?? "")}</span></div></div>
      <div class="as-stat"><div class="as-stat__key">Effective root</div><div style="margin-top:6px">${stateBadge(
        project.root_state,
      )}</div></div>
    </div>

    <div class="pm-detail__cols">
      <div class="pm-detail__column">
        ${productBrief(project)}

        <section class="pm-panel" aria-labelledby="changes-title">
          <div class="pm-panel__head">
            <h2 id="changes-title" style="font-size:var(--as-t-xl)">${icon("git-pull-request", 16)} Active changes</h2>
            <p>${stateBadge(planning.state)} ${escapeHtml(
              planning.provider
                ? `${humanizeState(planning.provider)} · ${humanizeState(planning.source ?? "configured")}`
                : "No planning provider configured",
            )}</p>
          </div>
          ${
            planning.active_changes.length > 0
              ? planning.active_changes.map(changeItem).join("\n          ")
              : `<div class="as-empty">
            <p class="as-empty__title">No active changes</p>
            <p class="as-empty__hint">${
              planning.state === "not_configured"
                ? "Planning is not configured for this project."
                : "No active planning changes were found."
            }</p>
          </div>`
          }
        </section>

        <section class="pm-panel" aria-labelledby="specs-title">
          <div class="pm-panel__head">
            <h2 id="specs-title" style="font-size:var(--as-t-xl)">${icon("file-check", 16)} Current specs</h2>
            <p>Current capability contracts discovered from the planning provider.</p>
          </div>
          ${
            planning.capabilities.length === 0
              ? `<div class="as-empty"><p class="as-empty__title">No current specs are available.</p></div>`
              : `<ul class="pm-list">
          ${planning.capabilities
            .map(
              (capability) => `<li>
              <span>
                <span class="pm-list__id">${escapeHtml(capability.id)}</span>
                <span class="as-quiet" style="display:block;font-size:var(--as-t-2xs)">Source updated: ${formatTimestamp(
                  capability.source_modified_at,
                )}</span>
              </span>
              ${stateBadge(capability.spec)}
            </li>`,
            )
            .join("\n          ")}
          </ul>`
          }
        </section>

        <section class="pm-panel" aria-labelledby="archived-title">
          <div class="pm-panel__head">
            <h2 id="archived-title" style="font-size:var(--as-t-xl)">${icon("archive", 16)} Archived changes</h2>
            <p>${planning.archived_count} archived changes recorded.</p>
          </div>
          ${
            planning.archived_changes.length === 0
              ? `<div class="as-empty"><p class="as-empty__title">No archived changes are available.</p></div>`
              : `<ul class="pm-list">
          ${planning.archived_changes
            .map(
              (change) => `<li>
              <span class="pm-list__id">${escapeHtml(change.id)}</span>
              <span class="as-muted" style="font-size:var(--as-t-xs)">Archived source updated: ${freshness(
                change.source_modified_at,
              )}</span>
            </li>`,
            )
            .join("\n          ")}
          </ul>`
          }
        </section>
      </div>

      <div class="pm-detail__column pm-detail__column--aside">
        ${stackAndStandards(project)}
      </div>
    </div>

    <p class="pm-footnote">Latest recognized source update: ${formatTimestamp(
      project.freshness,
    )}. This view is read-only and does not infer merged, deployed, or released state.</p>
  </div>
</main>`;
}

/* ── not found ─────────────────────────────────────────────────────────────*/

function notFound(): string {
  return `<main class="pm-notfound">
  <div class="pm-notfound__card">
    <p class="pm-notfound__eyebrow">PM dashboard</p>
    <h1 id="page-title">View not found</h1>
    <p class="as-muted" style="font-size:var(--as-t-sm)">The dashboard route <code>#/deployments</code> does not exist.</p>
    <div style="display:flex;gap:var(--as-sp-2)">
      <a class="as-btn as-btn--secondary" href="#/processes">Processes</a>
      <a class="as-btn as-btn--primary" href="#/projects">Projects</a>
    </div>
  </div>
</main>`;
}

/* ── entry point ───────────────────────────────────────────────────────────*/

export function renderScreen(
  screen: string,
  state: string,
  viewport: Viewport,
): string {
  const EMPTY_PROCESS_METRICS: Metric[] = [
    { label: "background", value: 0 },
    { label: "foreground", value: 0 },
    { label: "need attention", value: 0, attention: true },
  ];
  const processMetrics: Metric[] = [
    { label: "background", value: 5 },
    { label: "foreground", value: 1 },
    { label: "need attention", value: 1, attention: true },
  ];
  const EMPTY_METRICS: Metric[] = [
    { label: "projects", value: 0 },
    { label: "configured", value: 0 },
    { label: "active changes", value: 0 },
    { label: "need attention", value: 0, attention: true },
  ];
  const projectMetrics: Metric[] = [
    { label: "projects", value: PORTFOLIO_SUMMARY.project_count },
    { label: "configured", value: PORTFOLIO_SUMMARY.configured_count },
    { label: "active changes", value: PORTFOLIO_SUMMARY.active_change_count },
    {
      label: "need attention",
      value: PORTFOLIO_SUMMARY.attention_count,
      attention: true,
    },
  ];

  if (screen === "processes") {
    if (state === "loading") {
      return shell("processes", "Process fleet", null) + "\n" + processesLoading();
    }
    if (state === "empty") {
      return shell("processes", "Process fleet", EMPTY_PROCESS_METRICS) + "\n" + processesEmpty();
    }
    if (state === "error") {
      return (
        shell("processes", "Process fleet", null, { paused: true }) +
        "\n" +
        processesError()
      );
    }
    return (
      shell("processes", "Process fleet", processMetrics) +
      "\n" +
      processesDefault(viewport)
    );
  }

  if (screen === "projects") {
    const chrome = (body: string, metrics: Metric[] | null = projectMetrics) =>
      shell("projects", "Project portfolio", metrics) + "\n" + body;

    if (state === "loading") return chrome(projectsLoading(), null);
    if (state === "unavailable") return chrome(projectsUnavailable(), null);
    if (state === "empty") return chrome(projectsEmpty(), EMPTY_METRICS);
    return chrome(
      projectsOverview(viewport, state as "default" | "filtered-empty" | "degraded"),
    );
  }

  if (screen === "project-detail") {
    const body =
      state === "not-found"
        ? projectDetailMissing()
        : projectDetail(state === "sparse" ? SPARSE_PROJECT : DETAIL_PROJECT);
    return shell("projects", "Project portfolio", projectMetrics) + "\n" + body;
  }

  if (screen === "not-found") {
    return notFound();
  }

  throw new Error(`unknown screen: ${screen}`);
}

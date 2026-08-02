/**
 * Boards — the parts of the dashboard aster does not already answer.
 *
 * A board exists only where PM adds vocabulary on top of the system. Buttons,
 * inputs, tables, badges, alerts and the rest are already specified by the
 * `Aster Design System` project; repeating them here would create two sources
 * of truth for the same component and guarantee they drift.
 *
 * Every board renders light and dark side by side from one markup string. The
 * two stages are not duplicated values — they flip `color-scheme` on a subtree
 * and read the same tokens, which is aster's own review convention.
 */
import { icon } from "./icons";
import { stateBadge, themeToggle } from "./screens";
import { escapeHtml } from "./css";

export interface Board {
  id: string;
  slug: string;
  group: string;
  name: string;
  subtitle: string;
  desc: string;
  body: string;
  notes?: string[];
  /**
   * Stack the light and dark stages instead of setting them side by side.
   *
   * Side-by-side halves the stage to ~590px, which is narrower than any width
   * this dashboard is used at. For a full-bleed component — the shell, an
   * entrance card, a five-control filter row — that does not show it smaller,
   * it shows a different layout, and a board that renders a layout the app
   * never produces is worse than no board.
   */
  wide?: boolean;
}

const cap = (text: string) => `<p class="doc-cap">${escapeHtml(text)}</p>`;

const specTable = (head: string[], rows: string[][]) =>
  `<table class="spec-table"><thead><tr>${head
    .map((h) => `<th>${escapeHtml(h)}</th>`)
    .join("")}</tr></thead><tbody>${rows
    .map((r) => `<tr>${r.map((c) => `<td>${c}</td>`).join("")}</tr>`)
    .join("")}</tbody></table>`;

/* ── F-01 · token mapping ──────────────────────────────────────────────────*/

const TOKEN_MAP: [string, string, string][] = [
  ["--background", "--as-canvas", "웜 뉴트럴 oklch(0.975 0.012 82) → 채도 0. 배경에서 색이 사라집니다."],
  ["--card", "— (없음)", "카드 면을 별도 색으로 두지 않습니다. 상자가 필요한 곳은 canvas + 헤어라인."],
  ["--foreground", "--as-ink-1", "본문 잉크."],
  ["--muted-foreground", "--as-ink-3", "보조 본문. AA 유지."],
  ["--primary", "--as-accent", "올리브 oklch(0.405 0.071 129) → 잉크. 액센트에서 색상이 제거됩니다."],
  ["--primary-foreground", "--as-on-accent", "잉크 위 텍스트."],
  ["--secondary / --accent", "--as-hover · --as-active", "면이 아니라 상호작용 알파로 대체."],
  ["--destructive", "--as-danger-ink", "유지. 의미가 있는 색."],
  ["amber-500 / amber-900", "--as-warn-ink · --as-warn-surface", "유지. 의미가 있는 색."],
  ["--border · --input", "--as-line", "고정 hex → 잉크 위 알파. 다크 전용 선언이 사라집니다."],
  ["--ring", "--as-focus", "올리브 링 → 잉크 링. 모든 면 위에서 보장되는 유일한 표시."],
  ["--radius: 0.5rem", "--as-r-lg · --as-r-xl · --as-r-pill", "컨트롤은 pill, 컨테이너만 상자."],
  ["--chart-1..5", "— (없음)", "차트 팔레트를 쓰지 않습니다. 대시보드에 차트가 없습니다."],
  ["--sidebar-*", "— (없음)", "사이드바가 없습니다. 8개 토큰이 통째로 사라집니다."],
  [".dark 클래스", "light-dark() + color-scheme", "다크 모드 토글이 CSS 한 줄이 되고 JS가 필요 없습니다."],
];

const F01: Board = {
  id: "F-01",
  slug: "token-map",
  group: "Foundations",
  name: "F-01 · 토큰 이관",
  subtitle: "shadcn base-nova → aster",
  desc:
    "현재 대시보드는 shadcn base-nova 스타일의 웜 뉴트럴/올리브 팔레트를 씁니다. 이관은 값을 바꾸는 일이 아니라 토큰 개수를 줄이는 일입니다 — 34개 CSS 변수와 .dark 중복 블록이 aster 시맨틱 토큰으로 접히고, 사이드바·차트 토큰 13개는 쓰이지 않으므로 사라집니다.",
  body: `
    ${cap("palette · before / after")}
    <div class="doc-row" style="gap:var(--as-sp-4);align-items:flex-start">
      <div class="swatch" style="width:150px">
        <i style="background:oklch(0.975 0.012 82)"></i><b>--background</b><span>현재 · 웜 샌드</span>
      </div>
      <div class="swatch" style="width:150px">
        <i style="background:var(--as-canvas)"></i><b>--as-canvas</b><span>이후 · 채도 0</span>
      </div>
      <div class="swatch" style="width:150px">
        <i style="background:oklch(0.405 0.071 129)"></i><b>--primary</b><span>현재 · 올리브</span>
      </div>
      <div class="swatch" style="width:150px">
        <i style="background:var(--as-accent)"></i><b>--as-accent</b><span>이후 · 잉크</span>
      </div>
    </div>
    ${cap("mapping")}
    ${specTable(
      ["현재 토큰", "aster", "메모"],
      TOKEN_MAP.map(([from, to, note]) => [
        `<code>${escapeHtml(from)}</code>`,
        `<code>${escapeHtml(to)}</code>`,
        escapeHtml(note),
      ]),
    )}`,
  notes: [
    "삭제되는 토큰이 추가되는 토큰보다 많습니다. <code>src/index.css</code>의 <code>@theme inline</code> 블록 47줄과 <code>:root</code>/<code>.dark</code> 두 벌 선언이 전부 사라지고, 남는 것은 aster import 한 줄입니다.",
    "색이 남는 자리는 셋뿐입니다 — <code>--as-ok-*</code>, <code>--as-warn-*</code>, <code>--as-danger-*</code>. 대시보드에서 색이 보이면 그것은 반드시 상태입니다.",
  ],
};

/* ── C-01 · shell ──────────────────────────────────────────────────────────*/

const shellSpecimen = `
    ${cap("desktop")}
    <div style="border:1px solid var(--as-line);border-radius:var(--as-r-lg);overflow:hidden">
      <header class="pm-shell" style="position:static">
        <div class="pm-shell__inner" style="padding:0 var(--as-sp-4)">
          <div class="pm-shell__brand">
            <a class="pm-wordmark" href="#">PM</a>
            <nav class="pm-nav">
              <a class="pm-nav__link" href="#" aria-current="page">Processes</a>
              <a class="pm-nav__link" href="#">Projects</a>
            </nav>
          </div>
          <div class="pm-rail">
            <span class="pm-rail__label">Process fleet</span>
            <span class="pm-metric"><span class="pm-metric__value">5</span> background</span>
            <span class="pm-metric"><span class="pm-metric__value">1</span> foreground</span>
            <span class="pm-metric is-attention"><span class="pm-metric__value">1</span> need attention</span>
          </div>
          <div class="pm-shell__theme">${themeToggle()}</div>
          <div class="pm-shell__actions">
            <button class="as-btn as-btn--secondary as-btn--sm">${icon("pause", 13)}<span class="pm-btn-label">Pause</span></button>
            <button class="as-btn as-btn--secondary as-btn--sm">${icon("refresh-cw", 13)}<span class="pm-btn-label">Refresh</span></button>
          </div>
        </div>
      </header>
    </div>
    ${cap("paused · loading")}
    <div class="doc-row">
      <button class="as-btn as-btn--secondary as-btn--sm" aria-pressed="true">${icon("play", 13)}<span class="pm-btn-label">Resume</span></button>
      <button class="as-btn as-btn--secondary as-btn--sm" disabled>${icon("refresh-cw", 13)}<span class="pm-btn-label">Refresh</span></button>
      <span class="as-skeleton" style="width:74px;height:12px"></span>
      <span class="as-skeleton" style="width:88px;height:12px"></span>
    </div>
    ${cap("theme — system / light / dark")}
    <div class="doc-row" style="gap:var(--as-sp-4)">
      ${themeToggle("system")}
      ${themeToggle("light")}
      ${themeToggle("dark")}
    </div>`;

const C01: Board = {
  id: "C-01",
  wide: true,
  slug: "shell",
  group: "Shell",
  name: "C-01 · 셸 · 메트릭 레일",
  subtitle: "상단 내비게이션 · 폴링 컨트롤 · 테마",
  desc:
    "aster는 세로 사이드바(.as-nav)만 제공하고 PM은 처음부터 상단 바입니다. 바는 canvas 위에 헤어라인 하나로 얹히므로 페이지 위에 떠 있는 별개의 면으로 읽히지 않습니다. 활성 탭은 채워진 pill이 아니라 잉크 밑줄로 표시합니다 — 채워진 탭은 화면에서 가장 진한 요소가 되어 주 액션보다 무거워집니다.",
  body: shellSpecimen,
  notes: [
    "카운트는 mono · tabular-nums입니다. 폴링이 5초마다 값을 바꾸는데 비례폭 숫자면 그때마다 줄 전체가 흔들립니다.",
    "<code>need attention</code>만 색조를 허용하고, 그것도 0이 아닐 때뿐입니다. 0을 danger 잉크로 칠하면 아무 일도 없는데 경보를 울리는 셈입니다.",
    "메트릭이 아직 없는 동안에는 <code>.as-skeleton</code> 세 줄이 자리를 지킵니다. 셸 높이가 로딩 전후로 달라지지 않습니다.",
    "390px에서는 Pause·Refresh가 라벨을 버리고 정사각형이 됩니다 — 브랜드(190px)와 라벨 버튼 두 개(175px)가 한 줄에 들어가지 않고, 밀리는 쪽이 내비게이션이기 때문입니다. 라벨은 <code>display:none</code>이 아니라 시각적으로만 감춰지므로 버튼의 접근 가능한 이름은 그대로 'Pause'·'Refresh'입니다 — <code>aria-label</code>로 이름을 한 번 더 적으면 같은 문자열을 두 곳에서 관리하게 됩니다.",
    "테마 컨트롤은 액션 그룹에 끼지 않고 자기 그리드 칸을 갖습니다. 390px에서 브랜드 + 세그먼트 + 버튼 둘을 한 줄에 놓으면 내비게이션의 'Projects'가 잘립니다. 모바일에서는 레일과 같은 줄, 데스크톱에서는 액션 왼쪽입니다.",
    "<code>system</code>이 기본값인 이유는 그것이 <strong>재정의의 부재</strong>이기 때문입니다. aster의 <code>light-dark()</code>가 이미 OS를 따르므로, 토글은 사용자가 OS를 거스르려 할 때만 <code>data-theme</code>을 씁니다. 두 프레임 세트(light/dark)는 이 축의 양끝입니다.",
  ],
};

/* ── C-02 · state badge taxonomy ───────────────────────────────────────────*/

const POSITIVE_STATES = ["active", "available", "configured", "present", "ready", "valid", "tasks_complete"];
const NEGATIVE_STATES = ["invalid", "unreadable", "invalid_link", "not_file", "too_large", "unsupported_version"];
const NEUTRAL_STATES = ["not_configured", "unavailable", "archived", "skipped", "no_tasks", "no_active_changes", "manifest_cache"];
const TENTATIVE_STATES = ["paused", "degraded", "missing", "in_progress", "not_started"];

const C02: Board = {
  id: "C-02",
  slug: "state-badge",
  group: "Semantics",
  name: "C-02 · 상태 배지 분류",
  subtitle: "24개 파생 상태 → aster 배지 4종",
  desc:
    "대시보드는 스물네 개가 넘는 파생 상태를 네 갈래로 나눕니다. aster의 배지 변형도 정확히 넷이고 일대일로 맞아떨어집니다 — 그래서 이 이관에는 새 색 토큰이 하나도 필요하지 않습니다. 바뀌는 것은 네 번째 갈래뿐입니다.",
  body: `
    ${cap("positive → as-badge--ok")}
    <div class="doc-row">${POSITIVE_STATES.map((s) => stateBadge(s)).join("")}</div>
    ${cap("negative → as-badge--danger")}
    <div class="doc-row">${NEGATIVE_STATES.map((s) => stateBadge(s)).join("")}</div>
    ${cap("neutral → as-badge")}
    <div class="doc-row">${NEUTRAL_STATES.map((s) => stateBadge(s)).join("")}</div>
    ${cap("unclassified → as-badge--tentative")}
    <div class="doc-row">${TENTATIVE_STATES.map((s) => stateBadge(s)).join("")}</div>
    ${cap("composite · readiness")}
    <div class="doc-row">
      ${stateBadge("ready", "Ready")}
      ${stateBadge("present", "Proposal: Present")}
      ${stateBadge("present", "Design: Present")}
      ${stateBadge("missing", "Tasks: Missing")}
      ${stateBadge("present", "Specs: Present")}
    </div>`,
  notes: [
    "네 번째 갈래가 이 보드의 요점입니다. 지금은 <code>bg-amber-100 text-amber-900</code> — <strong>채워진</strong> 앰버 칩이라 행에서 가장 시끄러운 요소가 되고, 진짜 경고와 생김새가 같습니다. 하지만 분류되지 않은 상태는 경고가 아니라 <strong>정보의 부재</strong>입니다.",
    "<code>as-badge--tentative</code>는 채움을 버리고 점선 테두리를 씁니다. <strong>색조는 그대로 warn을 공유합니다</strong>(<code>--as-warn-ink</code>) — 여기서 달라지는 것은 톤이 아니라 형태입니다. 확정되지 않음과 경고를 가르는 것이 이제 색이 아니라 테두리 모양이고, 무게가 한 단계 내려갑니다.",
    "면을 채우는 배지는 시스템 전체에서 <code>as-badge--solid</code> 하나뿐입니다(C-06의 Archive candidate). 사람의 판단을 요구하는 유일한 항목이라 그 무게를 독점합니다.",
    "라벨은 <code>humanizeState()</code>가 만듭니다. 이 보드의 문자열은 손으로 적은 것이 아니라 앱과 같은 함수를 통과한 값입니다.",
  ],
};

/* ── C-03 · process status ─────────────────────────────────────────────────*/

const C03: Board = {
  id: "C-03",
  slug: "process-status",
  group: "Semantics",
  name: "C-03 · 프로세스 상태 · 모드",
  subtitle: "running · stale · route_missing · route_mismatch",
  desc:
    "프로세스 상태는 두 축이 겹쳐 있습니다 — 살아 있는가(running/stale)와 라우트가 맞는가(route_missing/route_mismatch). 배지 하나에 접으면 '실행 중이지만 라우트가 없음'을 말할 수 없으므로 두 개를 나란히 둡니다. 모드(background/foreground)는 상태가 아니라 분류이므로 색을 갖지 않습니다.",
  body: `
    ${cap("card — 배지, 오른쪽 정렬 랩")}
    <div class="doc-col">
      <div class="pm-app__tags" style="max-width:none;justify-content:flex-start">
        <span class="as-badge as-badge--ok"><span class="as-badge__dot"></span>Running</span>
        <span class="as-badge">Background</span>
      </div>
      <div class="pm-app__tags" style="max-width:none;justify-content:flex-start">
        <span class="as-badge as-badge--ok"><span class="as-badge__dot"></span>Running</span>
        <span class="as-badge as-badge--danger"><span class="as-badge__dot"></span>Route missing</span>
        <span class="as-badge">Background</span>
      </div>
      <div class="pm-app__tags" style="max-width:none;justify-content:flex-start">
        <span class="as-badge">Stopped</span>
        <span class="as-badge">Foreground</span>
      </div>
    </div>
    ${cap("table — 점 하나짜리 status")}
    <div class="as-table-wrap">
      <table class="as-table">
        <thead><tr><th>Workspace / service</th><th>Status</th><th class="as-num">Port</th><th class="as-num">PID</th></tr></thead>
        <tbody>
          <tr><td>personal / pm / proxy</td><td><span class="as-status as-status--ok">Running</span></td><td class="as-num">8080</td><td class="as-num">47901</td></tr>
          <tr><td>prod / korean-news / collector</td><td><span class="as-status as-status--ok">Running</span><br><span class="as-status as-status--danger">Route missing</span></td><td class="as-num">—</td><td class="as-num">48402</td></tr>
          <tr><td>prod / topclass / front</td><td><span class="as-status">Stopped</span></td><td class="as-num">—</td><td class="as-num">46118</td></tr>
        </tbody>
      </table>
    </div>`,
  notes: [
    "카드에서는 <code>.as-badge</code>, 표에서는 <code>.as-status</code>를 씁니다. 표의 행 높이는 20px 남짓이고 배지의 테두리와 패딩이 그 안에서 격자를 만들기 때문입니다. 같은 의미, 다른 밀도.",
    "Stopped은 색을 갖지 않습니다. 멈춤은 실패가 아니라 상태이고, 실제로 문제인 것 — 라우트 불일치 — 이 색을 독점해야 눈에 띕니다.",
    "포트가 없는 프로세스는 <code>—</code>입니다. 빈 칸으로 두면 데이터가 없는 것인지 값이 0인 것인지 구분되지 않습니다.",
  ],
};

/* ── C-04 · entrance card ──────────────────────────────────────────────────*/

const C04: Board = {
  id: "C-04",
  wide: true,
  slug: "entrance-card",
  group: "Surfaces",
  name: "C-04 · 엔트런스 애플리케이션 카드",
  subtitle: "스크린샷 · 상태 · 접속 경로",
  desc:
    "PM에서 콘텐츠가 화면에 나오는 유일한 자리입니다. 채도 0이 존재하는 이유가 정확히 이것 — 제품 스크린샷이 프레임 안에서 색을 가진 유일한 것이 되고, 카드 크롬은 그것과 경쟁하지 않습니다. 미디어 면은 테마를 따르지 않습니다(--as-media, 항상 흰색).",
  body: `
    ${cap("default · unavailable · no artwork")}
    <div style="display:grid;gap:var(--as-sp-3)">
      <a class="pm-app" href="#" style="grid-template-columns:minmax(0,0.45fr) minmax(0,1fr)">
        <div class="pm-app__media" style="border-bottom:0;border-right:1px solid var(--as-rule)">
          <img src="../assets/korion-studio.jpg" alt="" width="640" height="480">
        </div>
        <div class="pm-app__body">
          <div class="pm-app__head">
            <div>
              <span class="pm-app__path">prod / korion / studio</span>
              <h3 class="pm-app__title">Korion Studio</h3>
            </div>
            <div class="pm-app__tags">
              <span class="as-badge as-badge--ok"><span class="as-badge__dot"></span>Running</span>
              <span class="as-badge">Background</span>
            </div>
          </div>
          <p class="pm-app__desc">A private content studio for characters, word art, storybooks and social publishing.</p>
          <dl class="pm-facts">
            <div><dt>Port</dt><dd>14311</dd></div>
            <div><dt>PID</dt><dd>48213</dd></div>
            <div><dt>Started</dt><dd>Aug 2, 09:14</dd></div>
          </dl>
          <div class="pm-app__foot"><span class="pm-app__open">Open via Tailnet :14311 ${icon("arrow-up-right", 13)}</span></div>
        </div>
      </a>
      <article class="pm-app is-unavailable" style="grid-template-columns:minmax(0,0.45fr) minmax(0,1fr)">
        <div class="pm-app__media" style="border-bottom:0;border-right:1px solid var(--as-rule)">
          <div class="pm-app__placeholder">${icon("box", 24)}<span>ledger</span></div>
        </div>
        <div class="pm-app__body">
          <div class="pm-app__head">
            <div>
              <span class="pm-app__path">personal / ledger / front</span>
              <h3 class="pm-app__title">ledger</h3>
            </div>
            <div class="pm-app__tags">
              <span class="as-badge">Stopped</span>
              <span class="as-badge">Foreground</span>
            </div>
          </div>
          <p class="pm-app__desc">A frontend application managed by PM.</p>
          <dl class="pm-facts">
            <div><dt>Port</dt><dd>—</dd></div>
            <div><dt>PID</dt><dd>46118</dd></div>
            <div><dt>Started</dt><dd>—</dd></div>
          </dl>
          <div class="pm-app__foot"><span class="as-muted">Route unavailable</span></div>
        </div>
      </article>
    </div>`,
  notes: [
    "라우트가 없는 카드는 <code>&lt;a&gt;</code>가 아니라 <code>&lt;article&gt;</code>입니다. 아무 데도 가지 않는 링크는 만들지 않습니다 — 투명도만 낮추고 클릭 가능한 척하게 두면 접근성 트리에서 거짓말이 됩니다.",
    "등록된 아트워크가 없으면 아이콘과 이름으로 대체하되, 자리는 그대로 미디어 면 위에 둡니다. 카드 높이가 종류별로 달라지지 않습니다.",
    "Port · PID · Started 세 값은 전부 셀 수 있는 것이므로 스트립 전체가 mono입니다.",
  ],
};

/* ── C-05 · project identity & changes ─────────────────────────────────────*/

const C05: Board = {
  id: "C-05",
  slug: "project-identity",
  group: "Data",
  name: "C-05 · 프로젝트 식별 · 변경 칩",
  subtitle: "모노그램 · 경로 · 작업 비율",
  desc:
    "포트폴리오 표의 첫 칸은 세 가지를 한 번에 말해야 합니다 — 무엇인지, 어디 있는지, 무엇으로 만들었는지. 모노그램은 아바타가 아닙니다: aster의 .as-avatar는 사람을 위한 채워진 원이고, 프로젝트는 헤어라인 상자 — 시스템의 컨테이너 형태 — 로 둡니다.",
  body: `
    ${cap("identity")}
    <div class="doc-col">
      <a class="pm-identity" href="#">
        <span class="pm-monogram">PM</span>
        <span style="min-width:0">
          <span class="pm-identity__name">PM</span>
          <span class="pm-identity__path">personal / pm · Rust / Axum · TypeScript / React / Vite</span>
        </span>
      </a>
      <a class="pm-identity" href="#">
        <span class="pm-monogram">SM</span>
        <span style="min-width:0">
          <span class="pm-identity__name">Social Manager</span>
          <span class="pm-identity__path">personal / social-manager · TypeScript / Next.js</span>
        </span>
      </a>
    </div>
    ${cap("active changes — 1건 / 2건 / 15건(3개까지) / 없음")}
    <div class="doc-row" style="align-items:flex-start;gap:var(--as-sp-6)">
      <span class="pm-changes" style="width:250px">
        <span class="pm-changes__count">1 active change</span>
        <span class="pm-change-chip"><span class="pm-change-chip__id">add-character-authoring-modes</span><span class="pm-change-chip__ratio">22 / 26</span></span>
      </span>
      <span class="pm-changes" style="width:250px">
        <span class="pm-changes__count">2 active changes</span>
        <span class="pm-change-chip"><span class="pm-change-chip__id">dashboard-aster-design-system</span><span class="pm-change-chip__ratio">3 / 14</span></span>
        <span class="pm-change-chip"><span class="pm-change-chip__id">embed-bundled-configs</span><span class="pm-change-chip__ratio">9 / 9</span></span>
      </span>
      <span class="pm-changes" style="width:250px">
        <span class="pm-changes__count">15 active changes</span>
        <span class="pm-change-chip"><span class="pm-change-chip__id">add-card-generation-queue-workbench</span><span class="pm-change-chip__ratio">30 / 35</span></span>
        <span class="pm-change-chip"><span class="pm-change-chip__id">add-character-authoring-modes</span><span class="pm-change-chip__ratio">30 / 34</span></span>
        <span class="pm-change-chip"><span class="pm-change-chip__id">add-character-direction-refinement-loop</span><span class="pm-change-chip__ratio">40 / 42</span></span>
        <span class="pm-changes__more">+12 more</span>
      </span>
      <span class="as-quiet">No active changes</span>
    </div>`,
  notes: [
    "칩은 id를 왼쪽, 작업 비율을 오른쪽에 고정합니다. id 길이는 예측할 수 없고(<code>dashboard-aster-design-system</code>은 29자) 비율은 스캔 대상이므로, 긴 id가 비율을 밀어내면 열이 읽히지 않습니다. id는 잘리고 비율은 절대 잘리지 않습니다.",
    "비율은 <code>taskProgressText()</code>가 만듭니다. 작업이 없으면 <code>0 / 0</code>이 아니라 <code>No tasks</code>입니다 — 0/0은 완료율 계산에서 100%로도 0%로도 읽힙니다.",
    "모노그램은 제품 이름에서 최대 두 단어의 첫 글자를 뽑습니다. 비어 있으면 프로젝트 디렉터리 이름의 첫 글자로 떨어집니다.",
    "<strong>칩은 3개까지만 보이고 나머지는 <code>+N more</code>로 접힙니다.</strong> 이 규칙은 실제 포트폴리오를 붙이고 나서야 생겼습니다 — korion이 열린 변경 15건을 들고 있었고, 칩 15개가 쌓이니 그 행 하나가 400px가 되어 표가 표이기를 그만뒀습니다. 총 개수는 위 줄이 이미 말하고 전체 목록은 프로젝트 상세에 있으므로, 접어서 잃는 정보는 클릭 한 번 거리에 있는 것뿐입니다.",
  ],
};

/* ── C-06 · readiness matrix ───────────────────────────────────────────────*/

const C06: Board = {
  id: "C-06",
  wide: true,
  slug: "readiness",
  group: "Data",
  name: "C-06 · 준비도 · 변경 항목",
  subtitle: "proposal · design · tasks · specs",
  desc:
    "변경 하나는 네 개의 아티팩트 상태와 하나의 종합 판정을 갖습니다. 종합(Ready / Not ready)을 앞에 두고 근거 넷을 뒤에 두면, 판정만 훑고 지나가는 읽기와 왜 그런지 확인하는 읽기가 같은 줄에서 둘 다 됩니다.",
  body: `
    ${cap("readiness")}
    <div class="doc-col">
      <span class="pm-readiness">
        ${stateBadge("ready", "Ready")}
        ${stateBadge("present", "Proposal: Present")}
        ${stateBadge("present", "Design: Present")}
        ${stateBadge("present", "Tasks: Present")}
        ${stateBadge("present", "Specs: Present")}
      </span>
      <span class="pm-readiness">
        ${stateBadge("not_ready", "Not ready")}
        ${stateBadge("present", "Proposal: Present")}
        ${stateBadge("missing", "Design: Missing")}
        ${stateBadge("present", "Tasks: Present")}
        ${stateBadge("present", "Specs: Present")}
      </span>
    </div>
    ${cap("change item")}
    <article class="pm-change">
      <div class="pm-change__grid" style="grid-template-columns:minmax(0,1.5fr) minmax(0,1.1fr) auto auto;align-items:start">
        <div style="min-width:0">
          <h4 class="pm-change__id">${icon("git-pull-request", 13)}<span>embed-bundled-configs</span><span class="as-badge as-badge--solid">Archive candidate</span></h4>
          <p class="as-quiet" style="margin-top:4px;font-size:var(--as-t-2xs)">Schema: spec-driven</p>
          <p style="margin-top:var(--as-sp-2);font-size:var(--as-t-sm)">Tasks complete; validation unavailable</p>
        </div>
        <div>
          <p class="pm-subhead">Planning readiness</p>
          <span class="pm-readiness">
            ${stateBadge("not_ready", "Not ready")}
            ${stateBadge("present", "Proposal: Present")}
            ${stateBadge("missing", "Design: Missing")}
            ${stateBadge("present", "Tasks: Present")}
            ${stateBadge("present", "Specs: Present")}
          </span>
        </div>
        <div>
          <p class="pm-subhead">Tasks</p>
          <p class="as-mono" style="margin-top:6px;font-size:var(--as-t-md)">9 / 9</p>
        </div>
        <div>
          <p class="pm-subhead">Validation</p>
          <p style="margin-top:6px">${stateBadge("unavailable")}</p>
        </div>
      </div>
      <div class="pm-change__foot">Source updated: Jul 28, 2026, 9:55 PM</div>
    </article>`,
  notes: [
    "<code>Not ready</code>는 부정 갈래가 아니라 미확정 갈래입니다 — 점선. 아티팩트가 빠진 것은 잘못된 것이 아니라 아직 없는 것입니다. 실제로 깨진 상태(<code>invalid</code>, <code>unreadable</code>)만 danger를 씁니다.",
    "<code>Archive candidate</code>는 잉크로 채운 유일한 배지입니다(<code>as-badge--solid</code>). 사람의 판단을 요구하는 유일한 항목이라 목록에서 튀어야 합니다.",
    "출처 시각은 본문이 아니라 헤어라인 아래 발치에 둡니다. 파일 mtime에 대한 진술이지 변경 자체에 대한 진술이 아니기 때문입니다.",
  ],
};

/* ── C-07 · diagnostics ────────────────────────────────────────────────────*/

const C07: Board = {
  id: "C-07",
  slug: "diagnostics",
  group: "Feedback",
  name: "C-07 · 진단",
  subtitle: "error · warning · info",
  desc:
    "진단은 목록으로 도착하는 알림입니다. 그래서 새 패널을 만들지 않고 aster의 .as-alert를 그대로 쓰되, 안에 코드와 메시지 쌍을 넣습니다. 심각도가 aster 변형을 고르고, 화면에서 색조가 허용되는 마지막 자리가 여기입니다.",
  body: `
    ${cap("error · warning")}
    <div class="doc-col">
      <section class="as-alert as-alert--danger">
        <div class="pm-diagnostics">
          <span class="as-alert__title">Project diagnostics</span>
          <ul class="pm-diagnostics__list">
            <li class="pm-diagnostic"><span class="pm-diagnostic__code">root.missing</span><span>The recorded root does not resolve to a directory.</span></li>
            <li class="pm-diagnostic"><span class="pm-diagnostic__code">change.spec.unreadable</span><span>specs/publish/spec.md is not valid spec-driven markdown.</span></li>
          </ul>
        </div>
      </section>
      <section class="as-alert as-alert--warn">
        <div class="pm-diagnostics">
          <span class="as-alert__title">Planning diagnostics</span>
          <ul class="pm-diagnostics__list">
            <li class="pm-diagnostic"><span class="pm-diagnostic__code">change.design.missing</span><span>design.md is absent, so readiness cannot be derived as ready.</span></li>
          </ul>
        </div>
      </section>
    </div>
    ${cap("refresh · staleness — role=status")}
    <div class="doc-col">
      <div class="as-alert as-alert--warn"><div><span class="as-alert__title">Latest refresh failed</span> — showing the most recent successful snapshot. 503 from /api/projects.</div></div>
      <div class="as-alert as-alert--warn"><div><span class="as-alert__title">Stale portfolio snapshot</span> — the last successful scan was generated Aug 2, 2026, 9:15 AM.</div></div>
    </div>`,
  notes: [
    "코드가 메시지보다 앞에 옵니다. <code>change.spec.unreadable</code>은 문법이고 메시지는 산문입니다 — 같은 코드가 여러 프로젝트에서 반복될 때 왼쪽 정렬된 mono 열이 그것을 하나로 묶어 보여줍니다.",
    "현재 구현은 코드를 <code>humanizeState()</code>로 사람 말처럼 바꿔 <code>Change spec unreadable:</code>로 보여줍니다. 원래 코드가 검색 가능한 문자열이므로 그대로 두는 편이 낫습니다.",
    "진단이 0건이면 컴포넌트 자체가 렌더되지 않습니다. '문제 없음' 배너는 화면 공간을 쓰면서 아무것도 말하지 않습니다.",
  ],
};

/* ── C-08 · filters ────────────────────────────────────────────────────────*/

const C08: Board = {
  id: "C-08",
  wide: true,
  slug: "filters",
  group: "Forms",
  name: "C-08 · 필터 바",
  subtitle: "select 4 · search · 결과 수",
  desc:
    "네이티브 <select>는 테마를 입힐 수 없고, 패싯 건수도 다중 선택도 표시하지 못합니다. aster가 통째로 대체하는 유일한 컨트롤이고, 이 화면이 정확히 그것을 필요로 합니다 — 한 줄에 다섯 개 컨트롤이 늘어서는데 OS 위젯만 각지고 색을 갖게 됩니다. 제약이 걸린 필터는 잉크로 반전되어 멀리서도 보입니다.",
  body: `
    ${cap("default")}
    <div class="pm-filters" style="border-bottom:0;padding-bottom:0">
      <div class="pm-filters__row">
        <button class="as-select"><span class="as-select__label">Workspace</span><span class="as-select__value">All</span><span class="as-select__caret">▾</span></button>
        <button class="as-select"><span class="as-select__label">Status</span><span class="as-select__value">All</span><span class="as-select__caret">▾</span></button>
        <button class="as-select"><span class="as-select__label">Stage</span><span class="as-select__value">All</span><span class="as-select__caret">▾</span></button>
        <button class="as-select"><span class="as-select__label">Attention</span><span class="as-select__value">All</span><span class="as-select__caret">▾</span></button>
        <label class="as-search" style="max-width:240px">${icon("search", 14)}<input type="search" placeholder="Search projects"></label>
      </div>
      <div class="pm-filters__result">
        <p>Showing <strong>7</strong> of <strong>7</strong> projects</p>
      </div>
    </div>
    ${cap("constrained — 잉크로 반전")}
    <div class="pm-filters" style="border-bottom:0;padding-bottom:0">
      <div class="pm-filters__row">
        <button class="as-select is-active"><span class="as-select__label">Workspace</span><span class="as-select__value">personal</span><span class="as-select__caret">▾</span></button>
        <button class="as-select"><span class="as-select__label">Status</span><span class="as-select__value">All</span><span class="as-select__caret">▾</span></button>
        <button class="as-select is-active"><span class="as-select__label">Stage</span><span class="as-select__value">Sunset</span><span class="as-select__caret">▾</span></button>
        <button class="as-select"><span class="as-select__label">Attention</span><span class="as-select__value">All</span><span class="as-select__caret">▾</span></button>
        <label class="as-search" style="max-width:240px">${icon("search", 14)}<input type="search" value="deploy"></label>
      </div>
      <div class="pm-filters__result">
        <p>Showing <strong>0</strong> of <strong>7</strong> projects</p>
        <button class="as-btn as-btn--ghost as-btn--sm">Clear filters</button>
      </div>
    </div>
    ${cap("empty result")}
    <div class="as-empty" style="max-width:420px">
      ${icon("search-x", 20)}
      <p class="as-empty__title">No projects match these filters.</p>
      <p class="as-empty__hint">Workspace <code>personal</code>, stage <code>Sunset</code> and the search “deploy” are applied together.</p>
      <button class="as-btn as-btn--secondary as-btn--sm">Clear filters</button>
    </div>`,
  notes: [
    "빈 결과 문구는 <strong>무엇이 걸려 있는지</strong>를 말합니다. 'No results'만 적으면 사용자가 필터 네 개를 하나씩 되돌려 보며 원인을 찾아야 합니다.",
    "결과 수는 <code>aria-live=\"polite\"</code>입니다. 검색은 타이핑마다 갱신되므로 assertive면 스크린리더가 글자마다 끼어듭니다.",
    "<code>Clear filters</code>는 제약이 걸렸을 때만 나타납니다. 항상 있으면 아무것도 하지 않는 버튼이 화면에 상주합니다.",
  ],
};

export const BOARDS: Board[] = [F01, C01, C02, C03, C04, C05, C06, C07, C08];

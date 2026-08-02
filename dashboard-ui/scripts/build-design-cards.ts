/**
 * Builds the Claude Design bundle for the PM dashboard on aster.
 *
 * The frames are not mockups drawn beside the app: they link the *real* aster
 * stylesheet — so a frame cannot show a control aster does not have — and the
 * layout CSS they use is `src/styles/pm-aster.css`, the file the app itself
 * loads. One file, so a card and the screen it documents cannot disagree.
 *
 * Labels come from the dashboard's own display helpers and the fixtures are
 * typed against its real DTOs, so no frame can claim a state or a string the
 * versioned snapshot cannot produce.
 *
 * Usage:  pnpm design:build     (then pnpm design:measure)
 */
import { execFileSync } from "node:child_process";
import { promises as fs } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

process.env.TZ ??= "Asia/Seoul"; // formatTimestamp() is locale/zone sensitive.

import { BOARDS } from "./design/boards";
import { escapeAttr, escapeHtml, expandThemes, flattenLayers } from "./design/css";
import { renderScreen, type Viewport } from "./design/screens";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const PM_ROOT = path.resolve(ROOT, "..");
/** Matches korion's `"aster": "file:../../../shared/aster"` dependency path. */
const ASTER = path.resolve(ROOT, "../../../shared/aster");
const OUT = path.join(ROOT, "design/claude/pm-dashboard-aster-v1");
const SHEETS = ["src/tokens.css", "src/base.css", "src/components.css"];
/** Read from its production home, not from a design-only copy: one file, no drift. */
const SCREENS_CSS = "src/styles/pm-aster.css";

const FONTS =
  "https://fonts.googleapis.com/css2?family=Noto+Sans+KR:wght@400;500;600;700" +
  "&family=Noto+Serif+KR:wght@400;500;600&family=JetBrains+Mono:wght@400;500&display=swap";

/* ── frame inventory ───────────────────────────────────────────────────────*/

interface ScreenSpec {
  slug: string;
  group: string;
  route: string;
  states: { slug: string; label: string; note: string }[];
}

const SCREENS: ScreenSpec[] = [
  {
    slug: "processes",
    group: "Processes",
    route: "#/processes",
    states: [
      { slug: "default", label: "기본", note: "프론트엔드 3 · 보조 프로세스 3" },
      { slug: "loading", label: "로딩", note: "스켈레톤 · aria-busy" },
      { slug: "empty", label: "프로세스 없음", note: "PM이 띄운 것이 하나도 없음" },
      { slug: "error", label: "오류", note: "스냅숏 없음 · 재시도" },
    ],
  },
  {
    slug: "projects",
    group: "Projects",
    route: "#/projects",
    states: [
      { slug: "default", label: "기본", note: "프로젝트 7 · 필터 없음" },
      { slug: "filtered-empty", label: "필터 결과 없음", note: "제약 3개 적용" },
      { slug: "loading", label: "로딩", note: "스켈레톤 · aria-busy" },
      { slug: "degraded", label: "노후 · 새로고침 실패", note: "배너 2 + 포트폴리오 진단" },
      { slug: "unavailable", label: "조회 실패", note: "스냅숏 없음 · 재시도" },
      { slug: "empty", label: "관리 프로젝트 없음", note: "매니페스트가 비어 있음" },
    ],
  },
  {
    slug: "project-detail",
    group: "Project detail",
    route: "#/projects/personal/pm",
    states: [
      { slug: "default", label: "기본", note: "활성 변경 2 · 진단 1" },
      { slug: "sparse", label: "계획 없음", note: "변경·스펙·아카이브 모두 0" },
      { slug: "not-found", label: "프로젝트 없음", note: "스냅숏에 없는 경로" },
    ],
  },
  {
    slug: "not-found",
    group: "Not found",
    route: "#/deployments",
    states: [{ slug: "default", label: "기본", note: "알 수 없는 라우트" }],
  },
];

const VIEWPORTS: { name: Viewport; width: number; height: number }[] = [
  { name: "desktop", width: 1440, height: 1000 },
  { name: "mobile", width: 390, height: 844 },
];

const THEMES = ["light", "dark"] as const;

/* ── artwork ───────────────────────────────────────────────────────────────*/

/**
 * The entrance cards carry real product screenshots, and the whole argument for
 * chroma zero on that screen is that the shot is the only coloured thing in the
 * frame. Hatched placeholders would hide exactly the effect under review.
 *
 * The originals are 270–530 KB each, over DesignSync's 256 KiB per-file ceiling
 * once several sit in one bundle, so they are resampled to the pixels the card
 * actually paints at 2×.
 */
const ARTWORK: [string, string][] = [
  ["korion-studio-card-v2.jpg", "korion-studio.jpg"],
  ["social-manager-card-v2.jpg", "social-manager.jpg"],
  ["topclass-card-v2.jpg", "topclass.jpg"],
];

async function buildArtwork() {
  await fs.mkdir(path.join(OUT, "assets"), { recursive: true });
  for (const [from, to] of ARTWORK) {
    const source = path.join(PM_ROOT, "assets/dashboard", from);
    const target = path.join(OUT, "assets", to);
    execFileSync("sips", [
      "-Z", "640",
      "--setProperty", "formatOptions", "55",
      source, "--out", target,
    ], { stdio: "ignore" });
    const { size } = await fs.stat(target);
    console.log(`  assets/${to.padEnd(24)} ${(size / 1024).toFixed(0)} KB`);
  }
}

/* ── card chrome (boards only) ─────────────────────────────────────────────
 * Belongs to the board, not to the dashboard. Every specimen inside a stage
 * uses aster's classes or pm-aster.css and nothing from here. Kept in step
 * with aster's own build-design-cards.ts so the two projects' boards read as
 * one set.                                                                  */
const CHROME = `
/* ═══ preview-card chrome ═══════════════════════════════════════════════════*/
body.card {
  margin: 0;
  padding: 26px 28px 30px;
  background: var(--as-canvas);
  color: var(--as-ink-1);
  font-family: var(--as-font-sans);
  font-size: var(--as-t-md);
  line-height: var(--as-lh-normal);
}
.card-head { margin-bottom: var(--as-sp-5); }
.card-id {
  font-family: var(--as-font-mono); font-size: var(--as-t-xs);
  letter-spacing: .06em; color: var(--as-ink-4);
}
.card-head h2 { font-size: var(--as-t-2xl); margin: 4px 0 var(--as-sp-2); }
.card-head > p { max-width: 76ch; color: var(--as-ink-3); font-size: var(--as-t-sm); }

.doc-pair { display: grid; grid-template-columns: 1fr 1fr; gap: var(--as-sp-3); align-items: start; }
/* Full-bleed specimens stack instead of pairing: half of 1280 is narrower than
   any width the dashboard runs at, so a side-by-side stage would render a
   layout the app never produces. */
.doc-stack { display: grid; gap: var(--as-sp-4); }
.doc-mode {
  font-family: var(--as-font-mono); font-size: var(--as-t-2xs);
  letter-spacing: .09em; text-transform: uppercase;
  color: var(--as-ink-4); margin-bottom: var(--as-sp-2);
}
.doc-stage {
  background: var(--as-canvas); color: var(--as-ink-1);
  border: 1px solid var(--as-line); border-radius: var(--as-r-xl);
  padding: var(--as-sp-5);
}
.doc-row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--as-sp-2); }
.doc-col { display: grid; gap: var(--as-sp-3); }
.doc-cap {
  font-family: var(--as-font-mono); font-size: var(--as-t-2xs);
  letter-spacing: .06em; text-transform: uppercase;
  color: var(--as-ink-4); margin-bottom: var(--as-sp-2);
}
.doc-cap:not(:first-child) { margin-top: var(--as-sp-4); }
.doc-notes { margin-top: var(--as-sp-4); padding-left: 18px; color: var(--as-ink-3); font-size: var(--as-t-sm); }
.doc-notes li { margin: var(--as-sp-1) 0; }

.doc-notes code,
.doc-stage p code,
.spec-table code {
  background: var(--as-sunken); padding: 1px 5px; border-radius: var(--as-r-xs);
  font-family: var(--as-font-mono); font-size: 0.92em;
}

.spec-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(148px, 1fr)); gap: var(--as-sp-3); }
.swatch { display: grid; gap: 6px; }
.swatch i {
  display: block; height: 46px; border-radius: var(--as-r-md);
  border: 1px solid var(--as-rule);
}
.swatch b, .swatch span {
  font-family: var(--as-font-mono); font-size: var(--as-t-2xs); font-weight: var(--as-fw-normal);
}
.swatch b { color: var(--as-ink-2); }
.swatch span { color: var(--as-ink-4); }

table.spec-table { width: 100%; border-collapse: collapse; font-size: var(--as-t-sm); }
table.spec-table th, table.spec-table td {
  text-align: left; padding: 7px 10px; border-bottom: 1px solid var(--as-rule);
  vertical-align: top;
}
table.spec-table th {
  font-family: var(--as-font-mono); font-size: var(--as-t-2xs); font-weight: var(--as-fw-normal);
  letter-spacing: .06em; text-transform: uppercase; color: var(--as-ink-4);
}
table.spec-table td code { font-family: var(--as-font-mono); font-size: var(--as-t-xs); }
`;

/* ── emit ──────────────────────────────────────────────────────────────────*/

interface Card {
  path: string;
  group: string;
  name: string;
  subtitle: string;
}

function boardDocument(board: (typeof BOARDS)[number]): string {
  const stage = (mode: "light" | "dark") =>
    `  <div>\n    <p class="doc-mode">${mode}</p>\n` +
    `    <div class="doc-stage as-${mode}">\n${board.body}\n    </div>\n  </div>`;

  return [
    `<!-- @dsCard group="${board.group}" viewport="1280x900" ` +
      `name="${escapeAttr(board.name)}" subtitle="${escapeAttr(board.subtitle)}" -->`,
    `<!doctype html>`,
    `<html lang="ko"><head><meta charset="utf-8">`,
    `<title>${escapeHtml(board.name)} — PM dashboard on aster</title>`,
    `<link rel="preconnect" href="https://fonts.googleapis.com">`,
    `<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>`,
    `<link rel="stylesheet" href="${FONTS}">`,
    `<link rel="stylesheet" href="../styles.css">`,
    `</head>`,
    `<body class="card">`,
    `<header class="card-head">`,
    `  <span class="card-id">${board.id}</span>`,
    `  <h2>${escapeHtml(board.name)}</h2>`,
    `  <p>${escapeHtml(board.desc)}</p>`,
    `</header>`,
    `<div class="${board.wide ? "doc-stack" : "doc-pair"}">`,
    stage("light"),
    stage("dark"),
    `</div>`,
    board.notes?.length
      ? `<ul class="doc-notes">${board.notes.map((n) => `<li>${n}</li>`).join("")}</ul>`
      : "",
    `</body></html>`,
    ``,
  ]
    .filter(Boolean)
    .join("\n");
}

function frameDocument(
  screen: ScreenSpec,
  state: ScreenSpec["states"][number],
  viewport: (typeof VIEWPORTS)[number],
  theme: "light" | "dark",
): string {
  const name = `${state.label} · ${viewport.name} · ${theme}`;
  const subtitle = `${screen.route} · ${state.note} · ${viewport.width}×${viewport.height}`;

  return [
    `<!-- @dsCard group="${screen.group}" viewport="${viewport.width}x${viewport.height}" ` +
      `name="${escapeAttr(name)}" subtitle="${escapeAttr(subtitle)}" -->`,
    `<!doctype html>`,
    `<html lang="en" data-theme="${theme}"><head><meta charset="utf-8">`,
    `<meta name="viewport" content="width=device-width, initial-scale=1">`,
    `<title>${escapeHtml(`${screen.group} · ${state.label}`)} — PM dashboard</title>`,
    `<link rel="preconnect" href="https://fonts.googleapis.com">`,
    `<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>`,
    `<link rel="stylesheet" href="${FONTS}">`,
    `<link rel="stylesheet" href="../styles.css">`,
    `</head>`,
    `<body style="min-height:${viewport.height}px">`,
    renderScreen(screen.slug, state.slug, viewport.name),
    `</body></html>`,
    ``,
  ].join("\n");
}

async function main() {
  await fs.rm(OUT, { recursive: true, force: true });
  for (const dir of ["boards", "frames", "tokens", "screens", "assets"]) {
    await fs.mkdir(path.join(OUT, dir), { recursive: true });
  }

  /* styles.css — aster's real CSS plus this project's layout layer, with
   * @layer flattened and light-dark() expanded to explicit scopes so a frame
   * can pin one theme in any renderer. */
  const asterCss = (
    await Promise.all(SHEETS.map((s) => fs.readFile(path.join(ASTER, s), "utf8")))
  ).join("\n\n");
  const screensCss = await fs.readFile(path.join(ROOT, SCREENS_CSS), "utf8");

  await fs.writeFile(
    path.join(OUT, "styles.css"),
    `/* PM dashboard on aster — generated by scripts/build-design-cards.ts.\n` +
      `   Sources: ~/ws/shared/aster/src/*.css and dashboard-ui/src/styles/pm-aster.css. */\n` +
      expandThemes(flattenLayers(`${asterCss}\n\n${screensCss}`)) +
      CHROME,
  );

  // The unmodified sources ship alongside: the expanded copy above is a build
  // artifact, and the light-dark() original is what the app installs.
  for (const sheet of [...SHEETS, "src/fonts.css", "src/aster.css"]) {
    await fs.copyFile(
      path.join(ASTER, sheet),
      path.join(OUT, "tokens", path.basename(sheet)),
    );
  }
  await fs.copyFile(
    path.join(ROOT, SCREENS_CSS),
    path.join(OUT, "screens/pm-aster.css"),
  );

  // Prose lives in design/bundle/ rather than in a template literal here: it is
  // the part a reviewer edits, and it should be editable as markdown.
  for (const doc of ["README.md", "MANIFEST.md", "DELTA.md"]) {
    await fs.copyFile(path.join(ROOT, "design/bundle", doc), path.join(OUT, doc));
  }

  await buildArtwork();

  const cards: Card[] = [];

  for (const board of BOARDS) {
    const file = `boards/${board.id.toLowerCase()}-${board.slug}.card.html`;
    await fs.writeFile(path.join(OUT, file), boardDocument(board));
    cards.push({
      path: file,
      group: board.group,
      name: board.name,
      subtitle: board.subtitle,
    });
  }

  for (const screen of SCREENS) {
    for (const state of screen.states) {
      for (const viewport of VIEWPORTS) {
        for (const theme of THEMES) {
          const file = `frames/${screen.slug}-${state.slug}-${viewport.name}-${theme}.card.html`;
          await fs.writeFile(
            path.join(OUT, file),
            frameDocument(screen, state, viewport, theme),
          );
          cards.push({
            path: file,
            group: screen.group,
            name: `${state.label} · ${viewport.name} · ${theme}`,
            subtitle: screen.route,
          });
        }
      }
    }
  }

  await fs.writeFile(
    path.join(OUT, "thumbnail.html"),
    [
      `<!doctype html><html lang="ko"><head><meta charset="utf-8">`,
      `<link rel="stylesheet" href="${FONTS}">`,
      `<link rel="stylesheet" href="styles.css">`,
      `<style>`,
      `body{margin:0;display:grid;grid-template-columns:1fr 1fr;height:100vh;font-family:var(--as-font-sans)}`,
      `.half{display:grid;align-content:center;gap:14px;padding:40px}`,
      `.half.as-light{background:#fcfcfc;color:#050505}`,
      `.half.as-dark{background:#141414;color:#fcfcfc}`,
      `h1{font-family:var(--as-font-serif);font-size:32px;letter-spacing:-.02em}`,
      `p{font-size:13px;opacity:.66;max-width:32ch;line-height:1.55}`,
      `</style></head><body>`,
      `<div class="half as-light"><h1>PM dashboard</h1>`,
      `<p>웜 뉴트럴과 올리브를 걷어내고 aster 위로. 색이 보이면 그것은 상태입니다.</p>`,
      `<div class="doc-row"><span class="as-badge as-badge--ok"><span class="as-badge__dot"></span>Running</span>`,
      `<span class="as-badge as-badge--tentative"><span class="as-badge__dot"></span>Not ready</span>`,
      `<span class="as-badge">Background</span></div></div>`,
      `<div class="half as-dark"><h1>PM dashboard</h1>`,
      `<p>다크 모드는 선언이 아니라 color-scheme의 결과입니다.</p>`,
      `<div class="doc-row"><span class="as-badge as-badge--ok"><span class="as-badge__dot"></span>Running</span>`,
      `<span class="as-badge as-badge--danger"><span class="as-badge__dot"></span>Route missing</span>`,
      `<span class="as-badge">Background</span></div></div>`,
      `</body></html>`,
      ``,
    ].join("\n"),
  );

  await fs.writeFile(path.join(OUT, "_cards.json"), `${JSON.stringify(cards, null, 2)}\n`);

  const boards = cards.filter((c) => c.path.startsWith("boards/")).length;
  console.log(`${cards.length} cards → ${path.relative(ROOT, OUT)}`);
  console.log(`  boards ${boards}`);
  console.log(`  frames ${cards.length - boards}`);
}

await main();

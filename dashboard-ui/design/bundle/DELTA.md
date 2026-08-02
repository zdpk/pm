# DELTA · 이관이 바꾼 것

design-first 아티팩트라 이 문서는 "디자인과 구현의 차이"가 아니라 **이관이 코드에서
바꾼 것**의 목록입니다. 2026-08-02 기준으로 아래 항목은 전부 반영되어 있습니다.

이전: `dashboard-ui` @ `ac847c5` — React 19 + Vite + Tailwind v4 + shadcn(base-nova),
`src/index.css` 124줄, 화면 4개, TSX 약 2,500줄.

---

## 1. 색 — 없어지는 것

| # | 이전 | 이후 | 왜 |
| --- | --- | --- | --- |
| 1.1 | 캔버스 `oklch(0.975 0.012 82)` 웜 샌드 | `--as-canvas` 채도 0 | Processes 화면에는 제품 스크린샷 세 장이 있습니다. 배경에 색이 있으면 그것들과 경쟁합니다. |
| 1.2 | primary `oklch(0.405 0.071 129)` 올리브 | `--as-accent` = 잉크 | 액센트가 잉크가 되면 색조가 통째로 비고, 그 자리를 상태가 독점합니다. |
| 1.3 | 미분류 상태 배지 `bg-amber-100 text-amber-900` (채워진 칩) | `as-badge--tentative` — 채움 없음, `--as-warn-ink` + 점선 테두리 | **행동이 바뀌는 유일한 항목입니다.** 분류되지 않은 상태는 경고가 아니라 정보의 부재인데, 지금은 채워진 앰버라서 `Paused`·`Missing`이 행에서 가장 시끄럽고 진짜 경고와 생김새가 같습니다. 색조는 warn을 계속 공유합니다 — 달라지는 것은 톤이 아니라 형태입니다. |
| 1.4 | `--chart-1..5`, `--sidebar-*` 13개 토큰 | 삭제 | 대시보드에 차트도 사이드바도 없습니다. |
| 1.5 | `--border`/`--input` 고정 oklch + `.dark` 재선언 | `--as-line` (잉크 위 알파) | 선언 하나가 두 테마 모두에서 맞습니다. 다크 전용 테두리 값이 사라집니다. |
| 1.6 | 포커스 링 `--ring` 올리브 | `--as-focus` 잉크 2px | 모노크롬에서 잉크 링만이 모든 면 위에서 보이는 것이 보장됩니다 (WCAG 2.4.11). |

앰버는 두 자리에 남습니다 — 진단(실제로 경고)과 미확정 배지. 둘을 가르는 것은
색이 아니라 형태입니다: 진단은 채워진 `.as-alert--warn`, 미확정은 채움 없는 점선.
면을 채우는 배지는 시스템 전체에서 `as-badge--solid`(Archive candidate) 하나뿐입니다.

## 2. 다크 모드 — 메커니즘 교체

| # | 이전 | 이후 |
| --- | --- | --- |
| 2.1 | `@custom-variant dark (&:is(.dark *))` + `:root`/`.dark` 토큰 두 벌 | `light-dark()` + `color-scheme` |

`.dark` 클래스를 붙이고 떼는 코드가 사라졌고, OS 설정을 따르는 데 JS가 0줄 듭니다.
이전 대시보드에는 다크 토큰만 정의되어 있고 `.dark`를 붙이는 곳이 없었으므로,
이 변경이 **다크 모드를 처음으로 실제 동작하게 만들었습니다.**

그 위에 셸의 3단 토글(시스템/라이트/다크)이 재정의를 제공합니다 — `system`은
값이 아니라 재정의의 부재라서 선택하면 `data-theme`을 지우고 OS로 돌아갑니다.
자세한 것은 `6-b`와 `C-01`.

## 3. 형태

| # | 이전 | 이후 |
| --- | --- | --- |
| 3.1 | 컨트롤 `rounded-lg`(8px), 버튼 높이 `size="lg"` | pill(`--as-r-pill`), 높이 30px / sm 26px |
| 3.2 | `rounded-xl border bg-card` 상자를 화면 전반에 사용 | 헤어라인(`--as-rule`)으로 구분. 상자는 상세 페이지 패널과 엔트런스 카드에만 |
| 3.3 | `--radius: 0.5rem` 파생 6단 | `--as-r-sm/md/lg/xl` 4단 + pill |

3.2가 시각적으로 가장 큰 변화입니다. Projects 개요는 지금 `rounded-xl border
bg-card/25` 컨테이너 안에 필터 바와 표가 들어 있는데, 제안에서는 컨테이너가 사라지고
필터 바 아래 헤어라인 하나만 남습니다.

## 4. 타이포그래피

| # | 이전 | 이후 |
| --- | --- | --- |
| 4.1 | `ui-sans-serif, -apple-system, …` 시스템 스택 | Noto Sans KR / Noto Serif KR / JetBrains Mono |
| 4.2 | 본문 14px (Tailwind `text-sm` 기본) | 13px (`--as-t-md`) |
| 4.3 | 포트·PID·작업 비율만 `tabular-nums` | 셀 수 있는 것 전부 mono + tabular-nums — id, 카운트, 버전, 경로, 시각 |
| 4.4 | `font-serif` = Tailwind 기본(`ui-serif, Georgia`) | `--as-font-serif` = Noto Serif KR |

세리프 제목이라는 방향 자체는 지금 대시보드와 같습니다. 바뀌는 것은 어떤 세리프인가뿐입니다.

**결정 — Google Fonts CDN** (2026-08-02). `index.html`에서 세 서체를 직접 링크하고,
자체 호스팅은 하지 않습니다.

결정적인 제약은 `vite.config.ts`였습니다. 빌드가 `dist/`에 정확히 `index.html`,
`pm-dashboard.css`, `pm-dashboard.js` 세 파일만 있는지 검증하고, 그 셋이 Rust
바이너리가 임베드하는 것입니다. woff2를 자체 호스팅하려면 그 검증과 임베드 목록을
먼저 바꿔야 했습니다.

대가는 분명합니다: **오프라인에서는 조판이 시스템 스택으로 떨어집니다.** 글자가
사라지는 것이 아니라 서체만 달라지므로(aster의 스택이 그렇게 설계되어 있습니다)
읽기에는 지장이 없습니다. 자체 호스팅으로 옮기려면 `EXPECTED_DIST_FILES`와
`src/commands/proxy/dashboard.rs`의 임베드 목록을 함께 고치면 됩니다.

## 5. 정보 구조

| # | 이전 | 이후 | 왜 |
| --- | --- | --- | --- |
| 5.1 | 포트폴리오 표 9열, `min-w-[90rem]` | 8열. `Stack` 열을 프로젝트 셀의 경로 줄로 접음 | 9열의 자연폭은 약 1,390px인데 1440 뷰포트의 콘텐츠 폭은 1,376px입니다. 지금은 항상 가로 스크롤이 조금 걸립니다. 접으면 1,240px로 들어갑니다. |
| 5.2 | 진단 코드를 `humanizeState()`로 산문화 (`Change spec unreadable:`) | 원문 코드를 mono로 (`change.spec.unreadable`) | 코드는 검색 가능한 문자열입니다. 산문으로 바꾸면 같은 코드가 여러 프로젝트에서 반복될 때 묶어 보이지 않습니다. |
| 5.3 | 모바일 셸에 라벨 달린 Pause/Refresh | 390px에서 아이콘 전용. 라벨은 `display:none`이 아니라 시각적으로만 감춰지므로 접근 가능한 이름은 그대로 | 브랜드(≈190px)와 라벨 버튼 둘(≈175px)이 358px 안에 들어가지 않고, 밀리는 쪽이 내비게이션입니다. |
| 5.4 | 상세 상단 정의 목록 4칸 (`sm:grid-cols-2 xl:grid-cols-4`) | `.as-stats` — 데스크톱 1행 4칸, 모바일 2×2 | 1px 간격이 헤어라인 배경 위에 격자를 그리므로 셀마다 테두리를 줄 필요가 없습니다. |
| 5.5 | 엔트런스 카드 미디어가 `bg-muted` | `--as-media` (항상 흰색) | 제품 스크린샷은 흰 배경에 그려지고 투명도를 포함하는 경우가 많습니다. 테마를 따르게 두면 다크에서 사라집니다. |

5.1과 5.2가 검토에서 가장 이견이 갈릴 항목입니다.

## 6. 의존성 — 제거

```
- @base-ui/react            (shadcn base-nova의 프리미티브)
- class-variance-authority
- clsx
- tailwind-merge
- tailwindcss  @tailwindcss/vite
- tw-animate-css
- shadcn
+ aster                     file:../../../shared/aster
```

`lucide-react`는 남습니다. 아이콘은 aster의 범위가 아닙니다.

삭제되는 파일:

- `src/components/ui/{badge,button,card,empty,separator,skeleton,table}.tsx` — 7개
- `src/lib/utils.ts` (`cn()` — Tailwind 클래스 병합 전용)
- `components.json`
- `src/index.css` 124줄 → 18줄 (레이어 선언 + import 두 줄)

추가되는 파일:

- `src/styles/pm-aster.css` — 레이아웃 레이어. 번들의 `screens/pm-aster.css`가 이 파일의 사본입니다
- 레이어 순서는 별도 파일 없이 `src/index.css` 첫 줄에서 선언합니다 —
  `@layer aster.tokens, aster.base, aster.components, aster.utilities, pm.screens;`

## 6-b. 새로 만든 것

- `src/theme.tsx` — 테마 선택. `system`은 값이 아니라 **재정의의 부재**라서,
  선택하면 `data-theme`을 지웁니다. 컨텍스트도 프로바이더도 없습니다 — 상태 전체가
  `<html>`의 속성 하나이고 CSS가 그것을 직접 읽습니다. 첫 페인트 전에
  `index.html`의 인라인 스크립트가 저장된 선택을 복원하므로 다크로 새로고침해도
  라이트가 번쩍이지 않습니다.
- `src/select.tsx` — aster의 select. 트리거 하나에 라벨·값·캐럿, 제약이 걸리면
  잉크 반전, 팝업은 `.as-listbox`. 키보드(↑↓ Home End Enter Esc), 외부 포인터
  닫기, 포커스 복귀를 처리합니다. 팝업은 포털이 아니라 앵커된 자식입니다 —
  필터 바에 `overflow:auto` 조상이 없어서 여기서만 안전한 선택입니다.
- `src/theme-store.ts` — 테마 상태(저장·적용·복원). 컴포넌트가 아닌 것을
  `theme.tsx`에서 분리해 fast-refresh 규칙을 지킵니다.
- `src/select.test.tsx`, `src/theme.test.tsx` — 위 둘의 동작 테스트 13개.

## 7. 하지 않는 것

- **라우팅·데이터·폴링은 손대지 않습니다.** `dashboard-route.ts`,
  `dashboard-projects.ts`, `use-dashboard.ts`, `use-projects.ts`, `polling.ts`는
  이 변경의 범위 밖입니다.
- **DTO도 바꾸지 않습니다.** 프레임은 현재 스키마가 만들 수 있는 값만 보여줍니다.
- **기능을 더하지 않았습니다** — 테마 토글 하나만 예외입니다. 정렬, 페이지네이션,
  열 선택, 다중 선택 필터는 전부 별개의 작업으로 남습니다. 테마 토글이 예외인
  이유는 다크 모드를 **확인할 수 있게** 만드는 데 필요하기 때문입니다. OS가 라이트
  모드인 기계에서는 그것 없이 다크를 볼 방법이 없습니다.

## 8. 결과

**번들 크기** (실측, 이관 전 → 후)

| 산출물 | 이전 | 이후 | 차이 |
| --- | --- | --- | --- |
| `pm-dashboard.css` | 45.4 KB | 56.3 KB | **+10.9 KB** |
| `pm-dashboard.js` | 301.6 KB | 253.2 KB | **−48.4 KB** |
| 합계 | 347.0 KB | 309.5 KB | **−37.5 KB** |

CSS가 늘어난 것은 예상대로입니다 — Tailwind는 실제로 쓴 유틸리티만 내보내지만
aster는 카탈로그 전체를 싣습니다. JS가 그보다 많이 줄어든 것은 `@base-ui/react`,
`class-variance-authority`, `clsx`, `tailwind-merge`가 통째로 빠졌기 때문입니다.

**테스트** 40개 통과(이관 전 27개 + 새 컴포넌트 13개). 기존 테스트 중 네 개는
어서션을 고쳤고, 전부 이 문서에 적힌 의도적 변경 때문입니다:

| 테스트 | 왜 |
| --- | --- |
| `shows aster skeletons…` | `[data-slot="skeleton"]` → `.as-skeleton` (shadcn 제거) |
| 진단 문자열 | `Portfolio Refresh Failed:` → `portfolio.refresh_failed` (5.2) |
| Workspace 필터 값 | 트리거가 `<button>`이라 `toHaveValue`가 성립하지 않음 (`C-08`) |
| `uses the aster empty state…` | 이름만 변경 |

**대비 검증**은 새로 돌릴 조합이 없습니다. aster의 `scripts/contrast.ts`가 44개
조합을 두 테마에서 이미 검증하고, `pm-aster.css`는 색을 하나도 선언하지 않고
토큰만 참조합니다 — 이 파일이 그렇게 쓰인 이유가 정확히 이것입니다.

**실행 검증**은 두 번 했습니다. 먼저 새 `dist/`를 별도 포트로 띄우고 `/api`만 실행
중인 데몬으로 넘겨서, 그 다음 데몬 자체를 새 바이너리로 재시작하고
`pm.localhost:7100`에서. 프레임만 봤으면 하나도 잡히지 않았을 것들입니다.

**1차 (별도 포트) — 셋**

1. 390px에서 테마 토글이 액션 그룹에 들어가면 `Projects` 탭이 잘렸습니다 →
   테마를 자기 그리드 칸으로 분리.
2. `ul`의 UA 기본 `padding-left: 40px`. aster의 리셋은 `margin`만 지웁니다 →
   구조용 리스트 셋에 명시.
3. 포트폴리오 표의 프로젝트 셀 링크에 링크 밑줄이 붙었습니다 → 프로즈가 아니라
   타깃이므로 `.pm-identity-link`로 해제.

**2차 (데몬 재시작 후) — 넷. 첫 번째가 가장 컸습니다.**

4. **프록시의 CSP가 폰트와 테마 부트스트랩을 통째로 막고 있었습니다.**
   `style-src 'self'`가 Google Fonts 스타일시트를, `script-src 'self'`가
   `index.html`의 인라인 스크립트를 차단했습니다. 즉 4.1에서 결정한 CDN 방식은
   **그대로는 동작하지 않았고**, 조판은 조용히 시스템 스택으로 떨어져 있었습니다.
   콘솔을 읽지 않았다면 "적용됐다"고 보고했을 것입니다.
   - `src/commands/proxy/dashboard.rs`의 CSP에 `style-src`의
     `https://fonts.googleapis.com`과 `font-src https://fonts.gstatic.com`을
     추가했습니다. 이 둘이 이 정책이 허용하는 유일한 제3자입니다.
   - 인라인 스크립트는 `'unsafe-inline'`을 여는 대신 **없앴습니다.** 테마 복원은
     번들 안(`theme-store.ts`의 `restoreTheme()`, `main.tsx`에서 첫 렌더 전 호출)
     으로 옮겼습니다. 대가는 OS와 다른 테마를 고정해 둔 사람이 새로고침 때 한
     프레임 깜빡임을 볼 수 있다는 것입니다. 기본값 `system`인 사람은 겪지 않습니다.
5. **활성 변경 칩에 상한이 필요했습니다.** 픽스처의 최대치는 2건이었는데 실제
   korion은 **15건**을 들고 있었고, 칩 15개가 쌓이니 그 행 하나가 400px가 되어
   표가 표이기를 그만뒀습니다 → 3개까지만 보이고 `+N more`로 접습니다(`C-05`).
   총 개수는 위 줄이 이미 말하고 전체 목록은 상세 페이지에 있습니다.
6. **390px 가로 오버플로.** `.pm-*` 스택들이 `display:grid`에 명시적 컬럼이 없어
   암시적 `auto` 트랙이 **max-content**로 잡혔고, 줄바꿈되는 필터 행의 펼친 너비가
   페이지 폭을 정해 버렸습니다 → 단일 컬럼 스택 전부에
   `grid-template-columns: minmax(0, 1fr)`, 모바일 카드의 `.as-dl` 값 컬럼도 동일.
7. `theme.tsx`가 컴포넌트가 아닌 것을 내보내 fast-refresh 경고가 났습니다 →
   상태를 `theme-store.ts`로 분리.

프레임을 다시 재서 수평 오버플로 0건을 확인했고, 실제 앱에서도 390px에서 문서 폭이
정확히 390px임을 확인했습니다.

**3차 (커버리지 마감) — 둘.** 프레임 없던 상태 아홉 개를 채우는 과정에서, 프레임
렌더러가 앱 로직을 손으로 다시 구현한 자리 두 곳이 어긋나 있었습니다.

8. 보조 프로세스 표가 `route_mismatch`를 표시하지 않았습니다(앱은 표시합니다) →
   렌더러가 앱의 `getRouteWarning()`·`isProcessRunning()`을 그대로 import합니다.
9. 계획이 없는 상세 화면에서 빈 패널이 `.as-empty` 대신 빈 `<ul>` 테두리를
   그렸습니다 → 앱과 같은 빈 상태 마크업으로 맞췄습니다.

프레임은 28장에서 **56장**(상태 14개)이 되었고, 앱에서 도달 가능한 화면 상태는
전부 덮였습니다.

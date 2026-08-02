# PM dashboard · aster · Claude Design

## Status

- Design workflow: **design-first** — Claude Design 아티팩트가 프로덕션 UI 코드보다
  먼저 만들어졌고, 그 뒤 같은 날 구현이 따라왔습니다.
- Claude Design state: `approved`
- Claude Design project ID: `de74d3b1-803e-47e2-84b5-fd1b48ec85ec`
- Claude Design project: `PM Dashboard · aster Design System`
- Claude Design version: `pm-dashboard-aster-v1`
- Created: `2026-08-02`
- Local review bundle: `dashboard-ui/design/claude/pm-dashboard-aster-v1/`
- User approval receipt: **승인** (2026-08-03). 사용자가 구현을 먼저 지시했고
  (2026-08-02, "디자인을 실제로 적용해보자"), 커버리지를 마감한 뒤 아티팩트를
  승인했습니다. 승인 범위는 업로드된 카드 65장 전부이며, `DELTA.md`의 변경
  항목(특히 1.3 미분류 배지, 5.1 표 8열, 5.2 진단 코드 원문)을 포함합니다.
- Production implementation: **shipped** (2026-08-02) — Tailwind v4 · shadcn ·
  `@base-ui/react` · `class-variance-authority` · `clsx` · `tailwind-merge` ·
  `tw-animate-css` 제거, `aster` 도입. 테스트 39개 통과.
- Related:
  - `Aster Design System` (`7e14113d-d2e6-4840-b7ed-99319c6f1548`) — 시스템 자체
  - `Korion Card Studio · aster 화면` (`aa48669c-9ddf-4093-9b6c-86e7129eda87`) —
    같은 시스템을 소비하는 다른 앱. 그쪽은 사후 기록, 이쪽은 사전 설계

## 무엇을 만들었나

대시보드 네 화면(Processes, Projects, Project detail, Not found)을 aster 위에서
다시 지은 것. 보드 9장 + 프레임 56장 = 카드 65장. 상태 14개를 덮으며, 앱에서
도달 가능한 화면 상태는 전부 들어 있습니다.

프레임은 상태 하나당 desktop 1440×1000 / mobile 390×844 × light / dark 4장입니다.
`@dsCard`의 높이는 6000px 에뮬레이션 창에서 실제로 측정한 값이고, 폭은 카드마다
다시 잡습니다 — 390px 프레임을 1440px 창에서 재면 desktop 레이아웃 높이가 나옵니다.
65장 모두 선언한 폭 안에 들어가며 수평 오버플로는 0건입니다.

## 왜 캡처가 아니라 목업이었나

Korion의 aster 화면 아티팩트는 실행 중인 Studio의 하이드레이트된 DOM을 캡처한
것입니다. 그 방법은 여기서 성립하지 않았습니다 — 프레임을 만들 시점의 대시보드는
아직 Tailwind + shadcn이었고, 캡처하면 바꾸자는 것이 아니라 바꾸기 전 상태가
나옵니다.

목업이 표류하지 않게 하는 장치는 둘이었고, 구현 후 둘 다 실제로 지켜졌습니다.

1. **카드가 진짜 스타일시트를 링크합니다.** `styles.css`는 `~/ws/shared/aster/src`의
   실제 패키지 CSS를 `@layer` 평탄화 + `light-dark()` 확장한 빌드 산출물입니다.
   카드가 aster에 없는 컨트롤을 주장할 수 없습니다.
2. **레이아웃 CSS가 곧 납품물이었습니다.** 그 파일은 이제 `src/styles/pm-aster.css`
   이고, 번들의 `screens/pm-aster.css`는 빌드 시점에 거기서 복사됩니다. 앱과 프레임이
   같은 파일을 읽으므로 대조할 목업 레이어가 존재하지 않습니다.

추가로, 픽스처는 `ProjectPortfolioEntry`·`DashboardApp` 실제 타입으로 검사되고
(`pnpm design:check`) 라벨은 `humanizeState()`·`taskProgressText()` 같은 앱 자신의
표시 함수를 통과합니다. 스키마에 없는 상태값이나 앱이 만들지 않을 문자열은
프레임에 나올 수 없습니다.

## 산출 방법

```
cd dashboard-ui
pnpm design:check      # 픽스처를 실제 DTO로 타입 검사
pnpm design:build      # 카드 생성
pnpm design:measure    # 실제 렌더 높이 측정
```

원본 소스: `src/styles/pm-aster.css`, `scripts/design/{data,screens,boards,icons,css}.ts`.
Claude Design에서 카드를 직접 고치면 다음 빌드에 덮어써지고, "카드가 CSS에 없는
것을 주장할 수 없다"는 보증이 조용히 깨집니다.

## 검토 안건

`DELTA.md`가 전체 목록입니다. 전부 구현되어 있으므로 아래는 "무엇을 되돌릴지"의
목록으로 읽으면 됩니다. 이견이 갈릴 만한 것 넷:

1. **미분류 상태 배지의 채움 제거** (`DELTA` 1.3). `Paused`, `Missing`, `In Progress`가
   지금은 채워진 앰버 칩이라 행에서 가장 시끄럽고 진짜 경고와 생김새가 같습니다.
   제안은 `as-badge--tentative` — 채움을 버리고 점선 테두리를 씁니다. 색조는 warn을
   계속 공유하므로, 달라지는 것은 톤이 아니라 형태입니다.
   **행동이 바뀌는 유일한 항목입니다.**
2. **포트폴리오 표 9열 → 8열** (`DELTA` 5.1). `Stack` 열을 프로젝트 셀의 경로 줄로
   접습니다. 9열의 자연폭 1,390px는 1440 뷰포트의 콘텐츠 폭 1,376px를 넘어 지금도
   항상 가로 스크롤이 조금 걸립니다.
3. **진단 코드를 산문화하지 않음** (`DELTA` 5.2). `Change spec unreadable:` 대신
   `change.spec.unreadable`.
4. **폰트 = Google Fonts CDN** (`DELTA` 4.1, 사용자 결정). 이 결정은 프록시의
   CSP를 함께 고쳐야 성립했습니다 — `style-src 'self'`가 폰트 스타일시트를 막고
   있었습니다(`DELTA` 8-4). 자체 호스팅으로 옮기려면 `EXPECTED_DIST_FILES`와
   `dashboard.rs`의 임베드 목록을 함께 고쳐야 합니다. 대가는 오프라인에서 조판이
   시스템 스택으로 떨어지는 것입니다.

## 디자인 이후에 추가된 것

**셸의 테마 토글** (시스템/라이트/다크). 원래 아티팩트에는 없었고, 사용자가
"다크모드도 적용되어야 한다"고 요구해서 넣었습니다 — OS가 라이트 모드인 기계에서는
토글 없이 다크를 확인할 방법이 없습니다. `C-01` 보드와 프레임 28장을 재생성해
아티팩트를 구현과 맞췄습니다.

## 다루지 않은 것

v1 초판의 프레임 공백 아홉 개는 전부 채웠습니다. 남은 것은 구조적으로 프레임에
담을 수 없는 것뿐입니다 — 대화상자·시트·토스트(대시보드에 트리거가 없음),
hover/focus/active(프레임은 정적), 그리고 실제 데이터(픽스처는 실행 중 스냅숏이
아님). `MANIFEST.md` 참조.

공백을 채우는 과정에서 프레임 렌더러가 앱과 어긋난 자리 두 곳을 잡았습니다
(`DELTA` 8-8, 8-9). 둘 다 렌더러가 앱 로직을 손으로 다시 구현한 곳이었고, 이제
앱의 헬퍼를 그대로 import합니다.

## 남은 것

1. ~~아티팩트 검토와 승인 영수증~~ — **완료** (2026-08-03).
2. ~~커버되지 않은 상태의 시각 검토~~ — **완료**. 프레임 공백 아홉 개를 채웠고
   그 과정에서 렌더러 불일치 둘을 잡았습니다.
3. ~~OpenSpec 변경 `dashboard-aster-design-system`~~ — **완료·아카이브**
   (`openspec/changes/archive/2026-08-02-dashboard-aster-design-system`).
   이 이관은 `local-dev-orchestrator`의 "dashboard UI SHALL be implemented as a
   shadcn/ui React application"과 `project-planning-dashboard`의 "exact change task
   ratios"를 둘 다 거짓으로 만들었으므로, 두 요구사항을 갱신해 스펙에 반영했습니다.

이 변경으로 남은 작업은 없습니다.
3. ~~`pm proxy` 재시작~~ — **완료** (2026-08-02). `make install` 후
   `~/.local/bin/pm`을 교체하고 데몬을 재시작했으며, 라우트 9개는
   `routes.json`에서 그대로 복원되었습니다. 재시작 후에야 드러난 결함 넷은
   `DELTA` 8에 기록했고 전부 고쳤습니다 — 그중 CSP 건은 폰트 결정 자체를
   무력화하고 있었습니다.

   재설치 시 주의: `make install`은 `~/.cargo/bin`에 넣는데 PATH에 있는 것은
   `~/.local/bin/pm`입니다. 덮어쓸 때는 `rm` 후 `cp`하고
   `codesign --force -s -`로 다시 서명해야 합니다 — 같은 inode에 덮어쓰면 arm64에서
   서명 캐시가 어긋나 실행 즉시 SIGKILL됩니다.

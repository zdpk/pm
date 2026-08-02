# PM dashboard · aster

PM 대시보드의 네 화면을 aster 위에서 다시 지은 것입니다. 디자인이 먼저였고,
**2026-08-02에 그대로 구현되어 나갔으며, 2026-08-03에 승인되었습니다.**
Tailwind와 shadcn은 저장소에서 사라졌습니다.

## 프레임과 앱이 어긋날 수 없는 이유

1. **프레임이 진짜 스타일시트를 링크합니다.** `styles.css`는 `~/ws/shared/aster/src`의
   실제 패키지 CSS에 `@layer`를 펼치고 `light-dark()`를 명시적 스코프로 확장한
   빌드 산출물입니다. 카드가 aster에 없는 컨트롤을 주장할 수 없습니다.
2. **레이아웃 CSS가 같은 파일입니다.** 프레임이 쓰는 `screens/pm-aster.css`는
   앱이 실제로 로드하는 `src/styles/pm-aster.css`를 그대로 복사한 것입니다.
   사본이 아니라 같은 소스라서 대조할 목업 레이어가 존재하지 않습니다.

라벨과 값도 지어낸 것이 아닙니다. 문자열은 대시보드 자신의 표시 함수
(`humanizeState`, `taskProgressText`, `changeValidationSummary`,
`projectStackSummary`, `formatTimestamp`)를 통과하고, 픽스처는 실제 DTO 타입으로
검사됩니다. 스키마에 없는 상태값은 프레임에 나올 수 없습니다.

## 읽는 법

- **Foundations · Shell · Semantics · Surfaces · Data · Feedback · Forms** — 보드 9장.
  aster가 이미 답한 것(버튼, 입력, 표, 배지…)은 여기 없습니다. `Aster Design System`
  프로젝트가 그 단일 출처이고, 여기 복제하면 두 벌이 되어 반드시 어긋납니다.
  이 보드들은 PM이 aster 위에 **더하는 어휘**만 다룹니다.
- **Processes · Projects · Project detail · Not found** — 프레임 56장, 상태 14개.
  상태 하나당 desktop 1440×1000 / mobile 390×844 × light / dark = 4장.
  로딩·빈 상태·오류·노후 스냅숏까지 포함해, 앱에서 도달 가능한 화면 상태는
  전부 들어 있습니다.
- 보드는 라이트와 다크를 나란히(혹은 위아래로) 보여줍니다. 값을 복제한 것이 아니라
  서브트리의 `color-scheme`만 뒤집은 것이고, 두 무대가 같은 토큰을 읽습니다.
- 프레임은 정적입니다. hover, focus, 열린 팝업 같은 것은 없습니다.

## 무엇이 달라지는가

한 줄로: **UI에서 색이 사라지고, 콘텐츠와 상태에만 남습니다.**

웜 뉴트럴 캔버스와 올리브 액센트가 채도 0의 중립과 잉크 액센트로 바뀝니다. 그러면
Processes 화면에서 제품 스크린샷이 프레임 안에서 색을 가진 유일한 것이 되고,
Projects 표에서 초록·빨강·앰버가 보이면 그것은 언제나 상태를 뜻합니다.

토큰 대응표는 `F-01`, 항목별 변경 목록과 그 근거는 `DELTA.md`에 있습니다.

## 다루지 않는 것

`MANIFEST.md`에 빠짐없이 적었습니다. 커버리지처럼 읽히는 공백이 아티팩트가 아예
없는 것보다 나쁘기 때문입니다.

## 이 프로젝트는 생성물입니다

손으로 그린 것이 아니라 저장소에서 빌드됩니다.

```
cd dashboard-ui
npx tsx scripts/build-design-cards.ts   # 카드 생성
node scripts/measure-design-cards.mjs   # 실제 렌더 높이 측정
```

Claude Design에서 카드를 고치는 대신 소스를 고치고 다시 올리세요. 여기서 고친 것은
다음 빌드에 덮어써지고, 무엇보다 "카드가 CSS에 없는 것을 주장할 수 없다"는 보증이
조용히 깨집니다.

# CrowShow UI/메뉴 검증 및 디자인 개선 보고서

작성: 2026-11-19 · 프로젝트: `D:\App coding\CrowShow` (v1.5.0 기반)  
역할: UI/UX 디자이너 & 메뉴 기능 검증  
원칙: **기존 핵심 기능(HANDOFF.md 명세 및 파일/저장 형식) 변경 없이** UI·아이콘·폰트·동적 반응·메뉴 동작을 검증·개선하고, 차기 UI 개편안을 조율·기록함.

---

## 1. 실제 코드에 반영된 오류 수정 및 UI 개선 내역

### 1.1 메뉴·모달 기능 오류 수정
| 구분 | 발견된 문제 | 수정 파일 및 반영 내용 |
|---|---|---|
| **모달 `Esc` 닫기 실패** | `KeyboardShortcutManager`([keyboardShortcutManager.ts](../../../src/presentation/keyboardShortcutManager.ts#L62))가 `.modal-backdrop`/`.modal-overlay`/`[role=dialog]` 내부 포커스 시 조기 return하여, 사용자가 모달 안 버튼·테마·체크박스를 클릭한 후 `Esc`를 누르면 모달이 닫히지 않음 | [SettingsModal.tsx](../../../src/components/SettingsModal.tsx), [ConfirmModal.tsx](../../../src/components/ConfirmModal.tsx), [GoToSlideModal.tsx](../../../src/components/GoToSlideModal.tsx), [PrintDialog.tsx](../../../src/components/PrintDialog.tsx)에 윈도우 캡처 `Escape` 리스너 및 `role="dialog"`, `aria-modal="true"` 추가. `PrintDialog`는 바깥 클릭 닫기 및 통일된 `X` 닫기 버튼 추가 |
| **상단 저장 메뉴 `Esc` 및 접근성** | `HeaderToolbar`의 `저장` 팝오버가 바깥 클릭으로만 닫히고 `Esc`에 반응하지 않으며, 메뉴 항목 `role="menuitem"` 및 전환 효과 `<select>` 라벨이 누락됨 | [HeaderToolbar.tsx](../../../src/components/HeaderToolbar.tsx)에 `Escape` 닫기, `aria-haspopup="menu"`, `aria-expanded`, `role="menuitem"`, 전환/소리 `<select>` `aria-label`·`title` 추가. `노트` 버튼에 아이콘+`노트` 텍스트 라벨 추가 |
| **하단 도구 팝업 아이콘·라벨 모호함** | `ToolDock` 팝업 상단이 형광펜·색상표·두께·레이저에서도 모두 `PenLine` 아이콘만 표시하고 제목이 없었음. `필압`/`기울임` 버튼도 텍스트가 없어 기능 식별이 어려움 | [ToolDock.tsx](../../../src/components/ToolDock.tsx)의 `.popup-topline`에 패널별 전용 아이콘 + 한국어 제목(`펜`, `형광펜`, `지우개`, `도형`, `펜/형광펜/레이저 색상`, `펜/형광펜 두께`, `레이저`) 표시 및 `필압`/`기울임` 라벨 칩 적용 |
| **Notebook 하이퍼링크 UX** | `https://` 없이 `example.com`만 입력하면 실패 처리되고, 오류 메시지가 하단 상태줄에만 작게 표시됨 | [NotebookPanel.tsx](../../../src/components/NotebookPanel.tsx) `addLink`에서 스킴 없는 도메인 입력 시 `https://` 자동 보정 후 기존 `safeLink` 검증(`http`/`https`만 허용) 유지, 폼 내부 인라인 오류(`role="alert"`) 및 `Esc` 닫기 추가 |

### 1.2 테마 일관성 · 폰트 · 동적 반응 개선
| 항목 | 개선 전 문제 | 수정 파일 및 반영 내용 |
|---|---|---|
| **4종 테마 색상 불일치** | `v13.css`·`workspace.css`의 하드코딩 다크 배경(`#202735`, `#212a3a`, `#263b60`, `#344c75`, `#7e2935`)이 Light·Pink·Blue 테마에서 어둡게 떠 있음 | [v15.css](../../../src/styles/v15.css)에서 `.selection-actions`, `.page-file-actions button`, `.note-link-form button`, `.note-command`, `.command-select-wrap option`을 테마 토큰(`--bg-surface`, `--bg-elevated`, `--accent-primary` 등) 기반으로 재정의. 밝은 테마에서 흰색 색상 점이 보이도록 `.status-tool i` 외곽 그림자 보강, 설정창 4개 테마 버튼 반응형 줄바꿈 정리 |
| **Windows 한글 폰트 기준선** | `--font-family`에 한글 폰트가 지정되지 않아 영문 `Segoe UI`와 한글 시스템 폴백 간 높이/두께가 어긋남 | [fluent.css](../../../src/styles/fluent.css#L2-L3)에 `'Pretendard Variable'`, `'Pretendard'`, `'Segoe UI Variable Text'`, `'Malgun Gothic'` 등 로컬 폰트 우선순위 적용(오프라인 Store 정책 준수, 외부 CDN 미사용) |
| **동적 시각 피드백** | 슬라이드 썸네일 드래그 순서 변경 시 드롭 대상 강조가 없고, 팝업/버튼 피드백이 단조로움 | [SlideThumbnailList.tsx](../../../src/components/SlideThumbnailList.tsx)에 `dragOverPage` 상태(`.drag-over` 점선·강조 테두리) 추가. [v15.css](../../../src/styles/v15.css)에 팝업 열림(`@keyframes popover-pop`), 버튼 누름(`scale(0.95)`), `:focus-visible` 키보드 포커스 링 추가 |

---

## 2. 검증 내역 및 한계

최종 소스 수정 후 아래 명령을 `D:\App coding\CrowShow`에서 모두 실행해 통과를 확인했습니다.

1. **정적 검사 및 프로덕션 빌드**
   - `npm.cmd run lint` (`oxlint`): `0 warnings, 0 errors` (67 files)
   - `npm.cmd run build` (`tsc -b && vite build`): 성공 (`662ms`)
2. **프로젝트 기존 자동 검증 스크립트 (HANDOFF.md 기준 9종)**
   - `node scripts/v15-performance.cjs` — PASS (`editMs: 0`, `wholeDocumentClones: 0`, `synchronousWrites: 0`)
   - `node scripts/v15-storage.cjs` — PASS
   - `node scripts/v15-transform.cjs` — PASS
   - `node scripts/v15-paint.cjs` — PASS
   - `node scripts/review3-selection.cjs` — PASS
   - `node scripts/review3-notebook.cjs` — PASS
   - `node scripts/review4-regression.cjs` — PASS
   - `node scripts/v13-data.cjs` — PASS
   - `node scripts/toolbar-notebook-data.cjs` — PASS
   - 참고: 구형 `scripts/regression.cjs`는 v1.2 96dpi 100% 기준을 단언하므로 현행 `fit-width = 100%` 명세(`HANDOFF.md` 5.1절)와 달라 제외함.
3. **메뉴·모달 컴포넌트 기능 검증** (임시 스크립트 `scratch/verify_menus.cjs`로 JSX/이벤트 단위 검증)
   - `HeaderToolbar`: `저장` 메뉴 4개 `menuitem` 렌더, `Esc` 닫기, 전환/소리 `<select>` `aria-label` 확인 — PASS
   - `SettingsModal`, `ConfirmModal`, `GoToSlideModal`, `PrintDialog`: `role="dialog"`/`aria-modal="true"` 및 `Esc` 닫기 확인 — PASS
   - `ToolDock`: 펜/형광펜 팝업 열림 및 헤더 제목·아이콘 표시 확인 — PASS
   - `SlideThumbnailList`: `onDragOver` 시 `.drag-over` 클래스 반영 및 `onDrop` 시 `onEdit('move', 1, 2)` 호출 확인 — PASS
4. **검증 한계**
   - 본 세션 환경에서 Chrome 원격 디버깅(`DevToolsActivePort`)이 활성화되어 있지 않아 라이브 브라우저 및 Tauri 데스크톱 창에서의 실클릭·시각 스크린샷 검증은 수행하지 못했습니다. 후속 UI 개편 구현 시 실제 창에서 4종 테마·팝오버·노트북 캡슐 동작을 육안 검증해야 합니다.

---

## 3. 사용자 조율로 확정된 차기 UI 개편 방향 (후속 구현 기준)

사용자와 디자인 조율을 거쳐 아래 방향으로 **시작 화면 · 아이콘 시스템 · 노트북 UI**를 개편하기로 합의했습니다. (프리뷰 아티팩트: `C:\Users\user\.gemini\antigravity\brain\b8282be8-39ab-4ea3-8524-18865bcc372c\crowshow-ui-proposals-v3.html`)

### 3.1 시작 화면 (미니멀 C안 유지)
- **핵심 문제 해결**: 기존 `!pdfDoc || !docInfo` 분기에서 PDF를 열기 전까지 노트북에 접근조차 할 수 없었던 차단 구조와 클릭되지 않는 가짜 상·하단 프리뷰를 제거합니다.
- **구성**:
  - 중앙 미니멀 카드에 **`PDF 열기`(주 버튼)**와 **`노트 시작`(보조 버튼)**을 나란히 배치합니다.
  - 드롭존이 `.pdf`뿐 아니라 `.crowshow`, `.crownotebook` 파일까지 인식합니다.
  - 최근 항목 칩으로 최근 PDF와 자동 저장 노트를 바로 이어 열 수 있고, 우측 상단 `?`·`⚙`로 시작 화면에서도 도움말·테마 설정을 엽니다.
  - PDF 없이 노트로 시작한 경우 왼쪽 PDF 슬라이드 패널을 숨겨 노트 캔버스를 전체 폭으로 사용합니다.

### 3.2 아이콘 시스템 전면 개선 (라운드 통일 · 고시인성 · 규격 통일)
- **조형 원칙**: 각진 직각 모서리와 얇아 묻히는 선을 없애고, 모든 커스텀 SVG를 `24×24` viewBox, `stroke-width: 1.9`, `stroke-linecap="round"`, `stroke-linejoin="round"`, 둥근 모서리(`rx`), 은은한 `14~18%` 면 채움(Two-tone tint)으로 통일해 Dark/Light/Pink/Blue 4종 테마에서 모두 또렷하게 보이도록 개선합니다.
- **크기 규격 완전 통일** (동일 메뉴 바 내 크기 혼재 `12~19px` 금지):
  - **상단 명령 바 (`HeaderToolbar`)**: 모든 아이콘 **`18×18px`** 통일
  - **하단 공통 도구바 (`ToolDock`)**: 모든 도구 아이콘 **`18×18px`** 통일
  - **노트 플로팅 캡슐 · 하단 상태바 · 팝업 내부 · 사이드바 편집 도구**: 모든 아이콘 **`16×16px`** 통일
- **주요 의미 교체 대상**:
  - 두께 (`SlidersHorizontal` → 3단 선 굵기 막대)
  - 레이저 포인터 (거친 직선 막대 → 글로우 광원+빔 포인트)
  - 펜 기울임 (`Hand` → 바닥선+펜 각도 아이콘)
  - 페이지 전체 맞춤 (`Scan` → 네 모서리 페이지 프레임)
  - 문서 전체 삭제 (`Files` → 문서+붉은 `X` 삭제 표식)
  - 노트 PDF 저장/불러오기 (`FileDown`/`FileUp` → 명확한 방향 화살표 문서 배지)
  - 올가미 (점선 루프 올가미), 상단 노트 버튼 (4종 테마 조화 칩 + `노트` 라벨)

### 3.3 노트북 UI (3안: 데스크 매트 + 플로팅 필기 캡슐) & 기본 배경 6종
- **구조 개편**:
  - 기존 노트북의 2줄 스택 툴바(`note-command-row`, `note-options-row`)와 동일 텍스트가 중복 노출되던 `[노트 선택]+[Notebook 이름]`, `[페이지 선택]+[페이지 제목]` 입력칸을 정리합니다.
  - 캔버스 상단 중앙에 떠 있는 **원형 플로팅 캡슐 바**(`노트 선택 ▾ | + | 페이지 ▾ | + | 용지 ▾ | 배경 ▾ | 이미지·링크 | 1p·2p | 파일·PDF ▾`)를 배치해 용지 가독성과 필기 면적을 극대화합니다.
  - 이름 변경은 인라인 편집 팝오버/버튼으로 분리합니다.
- **기본 노트 배경(데스크 매트) 6종 추가**:
  - 기존 단조로운 어두운 그라데이션 외에 노트북 주변 데스크 배경 프리셋을 추가합니다(용지 패턴 6종 및 용지 배경색과 독립 조합, `.crownotebook` 파일 포맷 호환 유지):
    1. **테마 기본** (현재 Dark/Light/Pink/Blue 앱 테마와 자동 연동)
    2. **웜 우드** (따뜻한 원목 결 + 상단 부드러운 조명감)
    3. **펠트 매트** (눈부심 없는 차콜 패브릭/펠트 질감)
    4. **스튜디오 도트** (미세 도트 작업판)
    5. **세이지 숲** (눈이 편안한 차분한 세이지 그린 그라데이션)
    6. **소프트 리넨** (밝고 포근한 리넨 텍스처)

## 4. CrowShow 1.6 검토판 구현

- 시작 화면에서 PDF와 독립 Notebook을 열고, `.pdf`·`.crowshow`·`.crownotebook` 파일을 끌어 놓을 수 있다. 최근 PDF와 자동 저장된 독립 노트는 시작 화면에서 이어 연다. PDF에 연결된 노트와 독립 노트에는 각각 기존 자동 저장 방식인 IndexedDB를 사용한다.
- 상단 명령 바·하단 필기 도구는 18px, 상태바·하위 팝업·사이드바·노트 캡슐은 16px 아이콘을 사용한다. 두께·레이저·기울임·페이지 맞춤·문서 지우기·노트 PDF·올가미·노트 아이콘을 v3 규격으로 바꿨다.
- 캡슐 메뉴에서 노트·페이지 이름 편집, 용지 무늬·색, 데스크 배경 6종, 이미지·링크, 한/두 페이지 보기, 파일·PDF·Drive 작업을 연다. 데스크 배경은 이 PC의 보기 설정에 저장되며 Notebook 문서의 용지나 파일 형식에 영향을 주지 않는다.
- 린트, TypeScript/Vite 빌드, 기존 회귀 검사 9종, Windows x64 실행 파일 빌드를 통과했다. 검토판은 `release/CrowShow-v1.6-Review-UI-x64.exe`에 있다.
- Windows 검토 창에서 PDF 없이 노트 시작, 전체 폭 필기장, 캡슐과 파일·PDF·Drive 명령, 데스크 견본 6종을 확인했다. 웜 우드 적용 후 용지색이 유지되고, 앱을 재실행한 뒤 최근 자동 저장 칩으로 같은 노트와 데스크 설정을 다시 열었다. 3종 파일의 실제 드롭과 4종 테마 전 화면에 대한 독립 검증은 남아 있다.

## 5. 시작 창과 Windows 설치 옵션

- 기본 시작 창은 클라이언트 영역 548×420이다. PDF 또는 독립 노트를 열면 작업 영역을 최대 1440×900으로 확대한다. 현재 모니터의 작업 영역에 맞춰 크기를 제한하고, 독립 노트에서 시작 화면으로 돌아오면 창이 다시 작아진다.
- Windows x64 EXE 설치 마법사에서 바탕 화면 바로가기 생성과 PDF 연결 프로그램 등록을 독립적으로 선택한다. PDF 기본 앱 선택은 Windows에 맡기고, 이전 설치가 남긴 CrowShow 소유의 연결 정보만 정리한다. 사용자가 Windows에서 CrowShow를 직접 기본 앱으로 지정하면 일반 문서용 Windows 아이콘을 사용한다.
- 바로가기 전용 ICO의 16~256px 10개 프레임에서 모서리 알파 0과 중앙 알파 255를 확인했다. 설치 파일에는 새 리소스 경로를 사용해 이전 바로가기의 아이콘 캐시와 구분했다.
- 로컬 산출물은 `release/CrowShow-v1.6-Setup-x64.exe`와 `release/CrowShow-v1.6-Review-Window-x64.exe`다. 프런트엔드 빌드·린트·회귀 검사 9종, Rust 테스트 5개, Microsoft Store 기능 컴파일과 NSIS 패키지 생성을 통과했다.
- Windows에서 시작 창 외곽 551×451, 노트·PDF 작업 창 외곽 1443×931을 관찰했다. 독립 노트를 닫자 551×451로 돌아왔다. 설치 동작을 비운 미리보기에서 한국어 체크박스 두 개가 기본 해제 상태로 표시됐다.
- 설치 마법사 확인 중 첫 1.6 빌드가 이 PC에 설치됐다. PDF 기본 앱은 ChromePDF로 유지됐고, 기존 CrowShow 바로가기는 투명 리소스를 참조했다. 점검에서 발견한 고아 PDF 연결값 복구는 최종 설치 파일에 추가했다. 최종 파일의 재설치와 PDF 연결 옵션을 켠 상태의 설치는 검증 대기다.

# CrowShow PC 작업 인계서

**기준일 2026-12-18 KST · 인수 모델 6.3 Astra · 작업 폴더 `D:\App coding\CrowShow`**

## 작업을 시작하기 전에

1. 같은 Windows 작업 폴더에서 `D:\App coding\AGENTS.md`를 읽고 `git status --short --branch`와 `git log -1 --oneline`을 확인한다. `D:\App coding\CrowShow_m`은 별도 모바일 프로젝트다.
2. 이 문서가 최신 인계 기준이다. [기존 1.5 인계서](HANDOFF.md)의 PDF·발표·필기·노트 세부 명세는 이어받고, 버전·배율 기본값·배포 상태는 이 문서를 적용한다. [다음 채팅 시작 문구](NEXT_CHAT_PROMPT.md)는 모델 전환에 그대로 사용할 수 있다.
3. **로컬 2.11 소스는 기존 작업 트리의 수정 파일과 Git 미추적 파일에 들어 있다.** 로컬 `main`과 로컬 추적 참조 `origin/main`의 관찰값은 `fca9729`다. GitHub API에서 확인한 실제 원격 `main`은 `05a4416e5defd8ea57f0165e1837cc7a48250ddb`이며 공개 `v2.0.0`과 같은 커밋이다. 새 clone이나 배포 소스 번들만으로는 2.11과 AGY 공용 코드 상태를 재현할 수 없다. 브랜치 정리나 공개 준비가 필요해지면 현재 수정 파일과 미추적 파일을 먼저 보존하고 원격과의 차이를 대조한다. `git clean`, `git reset --hard`, 일괄 덮어쓰기는 이 작업 트리의 소스를 잃을 수 있다.
4. 최신 사용자 요청에 맞춰 후속 개발을 진행한다. 이번 인계로 릴리스나 Store 제출을 새로 생성할 사항은 없다.

## 버전과 배포 상태

| 구분 | 인계 시점의 상태 | 근거 |
| --- | --- | --- |
| 로컬 개발판 | 표시 2.11, npm·Cargo·Tauri 2.11.0, Store 소스 매니페스트 2.11.0.0 | [package.json](package.json), [Cargo.toml](src-tauri/Cargo.toml), [Tauri 설정](src-tauri/tauri.conf.json), [Store 매니페스트](store/AppxManifest.xml) |
| 최신 로컬 실행 검토판 | `release/CrowShow-v2.11-HanShow-Review/CrowShow.exe`. 같은 폴더의 `rhwp`와 `resources`를 함께 사용한다. SHA-256 `737ad9b1dd133e88b8fb5b2c234029a7ee19bfc64d5b25babee0d6f6389ed65c` | 2026-11-27 빌드. 고유 식별자 `lab.crowscience.crowshow.review211hanshow`의 설정은 `D:\App coding\_archive\CrowShow-2026-11-27-hanshow-export-qa\hanshow-review.json` |
| GitHub 정식판 | `v2.0.0` 공개. 설치 EXE, 설치 체크섬, 포터블 ZIP과 전용 체크섬 첨부. 2026-12-18 공개 API로 재확인 | [공개 릴리스](https://github.com/CrowScienceLab/CrowShow/releases/tag/v2.0.0), [2.0 배포 기록](docs/maintenance/2026-11-24-v2.0-release/REPORT.md) |
| Microsoft Store | 제품 `9N2G0ST27LBW`. 사용자 승인으로 기존 제출 2 롤아웃 종료. 이후 제출 3 `1152921505702487180`에 MSIX 2.0.0.0을 올렸고 2026-11-24 Partner Center에서 인증 중(2/4), 인증 통과 시 자동 게시로 확인했다. 인계 시점의 인증 결과와 실제 배포 버전은 재확인하지 않았다. | [Store 작업 기록](docs/maintenance/2026-11-24-v2.0-release/REPORT.md) |

공개 v2.0 소스의 로컬 복구 기준은 `release/v2.0-toolbar-release/GitHub/CrowShow-v2.0.0-source.bundle`이다. 이 번들의 `v2.0.0`은 `05a4416e`다. `release/v2.0-ready`는 교사 아이콘을 적용하기 전 후보이며, `v2.0-toolbar-release`가 최종 공개 자산 및 Store 제출 자료의 위치다.

### Windows x64 포터블

- v1.0.0부터의 GitHub 공개 기록에는 설치 EXE가 있었고, 실행 가능한 포터블 ZIP은 2026-12-18에 처음 첨부했다. 최신 공개 2.0 설치 EXE의 공식 SHA-256을 확인하고 내부의 `crowshow.exe`, `resources`, `rhwp`(패치·MIT 라이선스·제3자 고지 포함)를 추출해 포터블로 묶었다. ZIP은 35,124,028바이트이며 SHA-256은 `177df691db7976db6f23d6553aee62d29aa6336f3d0349ddb347d86503d49198`이다. [ZIP](https://github.com/CrowScienceLab/CrowShow/releases/download/v2.0.0/CrowShow-v2.0-Portable-x64.zip) · [체크섬](https://github.com/CrowScienceLab/CrowShow/releases/download/v2.0.0/CrowShow-v2.0-Portable-x64.zip.sha256)
- ZIP 전체를 풀고 `CrowShow.exe`를 실행한다. WebView2 Runtime이 필요하며 설정과 캐시는 Windows 사용자 프로필에 저장될 수 있다. 한글과 공백이 포함된 경로에서 파일 해시 대조, 실제 앱 실행, HWP 열기 및 PDF 저장을 통과했다. 내보낸 PDF는 비교 기준과 바이트 단위로 일치했다. 증빙은 `D:\App coding\_archive\CrowShow-v2.0-portable-qa`에 있다.
- 당시에는 v2.0 릴리스에 수동으로 추가했다. 다음 버전 공개 시 같은 버전의 검증된 설치판과 리소스를 사용해 ZIP과 전용 SHA-256을 함께 산출하고 압축 해제 실행을 확인한다.

## 개발 이력과 유지해야 할 동작

### 1.0–1.5 · PDF, 발표, 노트

- 1.1에서 큰 PDF의 초기 표시와 오프라인 한글 리소스, 1.2에서 렌더링·확대·스크롤을 개선했다. 1.3 검토판에서 썸네일, 페이지 편집, 인쇄, 노트, 주석을 확장했다. 사용자 요청으로 원형 메뉴·스포트라이트·폭탄을 제거하고 편집·발표·노트 공통 하단 도구바를 채택했다.
- 1.5에서 개별 가로·세로 변형과 자유 회전, 대량 필기 처리, 독립 노트, 네 가지 UI 테마와 도움말을 정리했다. 레이저는 점과 항상 표시되는 잔상을 유지한다. 장치가 주는 펜 압력·기울기, 실제 페이지 전환음, PDF 페이지 순서 변경과 필기 재매핑은 회귀 검사 대상이다.
- `.crownotebook`은 독립 노트의 UTF-8 JSON이고, `.crowshow`는 PDF와 프로젝트 상태를 담을 수 있다. 노트 파일 저장에는 충돌 감지·이전 파일 백업·임시 파일 교체를 사용한다. 사용자 지정 Google Drive 데스크톱 동기화 폴더 연동은 로컬 파일 연동이다. JSON 압축과 전용 바이너리 형식은 제안 단계에 머물렀다. [기존 기능 및 저장 규칙](HANDOFF.md)

### 1.6 · Gemini 검증 반영, 작은 시작 창, Windows 설치 옵션

- 미니멀 시작 화면은 548×420에서 시작한다. PDF나 노트를 열면 작업 창을 확장한다. 문서 없이 노트 시작, 아이콘 규격과 모달·메뉴·테마 정리, 데스크 배경과 플로팅 노트 도구를 반영했다. [Gemini UI 보고서](docs/maintenance/2026-11-19-ui-review/REPORT.md)
- NSIS에서 바탕화면 바로가기와 PDF 연결을 각각 선택할 수 있게 했다. 바탕화면 아이콘은 투명 외곽 리소스를 사용한다. PDF 아이콘이 CrowShow 아이콘으로 일괄 변경되는 문제에 대응했으며 CrowShow에서 문서 열기는 Windows 기본 앱 선택과 별개다. 설치·제거·재설치 시 연결과 아이콘까지 함께 검증한다. [설치 훅](src-tauri/windows/installer-hooks.nsh), [NSIS 템플릿](src-tauri/windows/installer.nsi), [1.6 패키징 기록](docs/maintenance/2026-11-19-v1.6-release/REPORT.md)
- npm과 Rust 의존성 업데이트, GitHub 업데이트의 공식 자산·허용된 CDN·SHA-256 대조, Notebook 저장의 128 MiB 제한을 적용했다. 당시 감사 결과는 1.6 시점 기록이다. 현행 Tauri CSP 값은 `null`이며, 변경할 경우 PDF 워커·WASM·인쇄·청중 창을 함께 검증한다. [1.6 보안 보고서](docs/maintenance/2026-11-19-v1.6-security/REPORT.md)

### 2.0 · HWP/HWPX를 PDF로 변환

- Windows는 고정된 rhwp 0.9.1에 조판 패치를 적용해 리소스로 포함한다. 변환은 로컬에서 한 번에 한 문서를 처리하며 입력 64 MiB, 출력 128 MiB, 60초 제한과 `RHWP_WEBFONT_OFFLINE=1`을 적용한다. 원본은 유지하고 변환 PDF로 발표·필기·저장한다. 라이선스와 고지는 `rhwp/LICENSE`, `rhwp/notices/`에 둔다.
- **전자기적 상호작용의 그림·선택지 누락**은 rhwp가 들여쓰기된 줄의 폭만 단 폭과 대조해 같은 단의 줄을 건너뛴 문제였다. 줄 시작점에서 오른쪽 끝까지의 위치로 판별하도록 고쳤다. 2쪽 머리말 이미지는 첫 단 기준에 맞추고, 한 줄을 차지하는 들여쓰기 보기 표는 저장된 줄 시작점을 사용한다. 수정 엔진에서 문제 그림과 선택지를 확인했고, 수정 전 캐시는 갱신했다. 마지막 선택지 줄의 경계 초과와 일부 글꼴·여백 차이는 검증 기록에 남아 있다.
- 조판 경고나 검사 미완료 변환은 캐시에서 재사용하지 않는다. 정상 캐시는 원본 내용·형식에 따라 식별하고 저장값 SHA-256을 확인하며 최대 32개·256 MiB, 7일 미사용 기준으로 정리한다. 설정에 캐시 우회와 비우기 기능이 있다. 원본 용지로 표시하고 별도 **A4에 맞춰 PDF 저장**에서 비율을 유지한다. 수능 화학Ⅰ 272×394 mm 원본과 평가원 과탐 양식 사례, 병합 표·수식 사례는 보고서를 따른다.
- kordoc은 텍스트·표·구조를 비교하는 데 사용했다. 그림 누락과 실제 조판은 한컴에서 만든 PDF를 기준으로 육안·렌더 비교한다. 테스트 문서의 결과를 모든 HWP/HWPX의 일치로 일반화하지 않는다. [상세 검증 및 수정 경위](docs/maintenance/2026-11-23-v2.0-hwp/REPORT.md)
- 공개 2.0에는 편집 도구바의 까마구 교사 일러스트가 반영됐다. 로컬 2.11 최신판은 시작 화면에서도 동일한 `src/assets/crow-teacher-toolbar.png`를 사용한다.

### 2.1–2.11 · PowerPoint와 한쇼 비교

- 사용자 우선순위는 작은 설치 용량과 빠른 실행이다. Windows의 CrowShow에서 `.ppt`·`.pptx`를 선택하면 설치된 **PowerPoint → LibreOffice → Web-PPT** 순으로 시도한다. 앞 두 경로는 PDF 변환 후 기존 작업 화면으로 열며, 마지막은 외부 Office 없이 로컬에서 슬라이드를 이미지 형태로 직접 표시한다. LibreOffice나 Office를 앱에 번들하지 않는다. Windows 기본 PPT 연결을 변경하지 않는다.
- **한쇼는 검토용 별도 진입점**이다. 시작 화면의 **한쇼 비교**에서 문서를 고르면 직접 표시로 열린다. **한쇼로 PDF 변환**은 설치된 `HShow.Application` COM을 사용하고 같은 번호의 Web-PPT 슬라이드와 결과 PDF를 나란히 보여 준다. **PDF 작업 화면으로 열기**에서 발표·필기·저장을 할 수 있다. 자동 변환을 쓸 수 없으면 **한쇼에서 원본 열기 → 한쇼에서 PDF 저장 → 한쇼 PDF 비교** 순으로 진행한다. 검증 보관본에서 Show 2024가 생성한 PPT 2쪽, PPTX 10쪽 PDF를 확인했다. 한쇼 버전별 성공 여부나 다양한 강의 자료의 변환 품질 평가는 남아 있다.
- 이 PC에는 PowerPoint와 LibreOffice가 없다는 사용자 확인이 있다. 2.11 현행 소스의 두 자동 변환 경로를 실제 설치 환경에서 검증해야 한다. Web-PPT 직접 표시는 정적 미리보기로 취급한다. 복잡한 레이아웃, 글꼴, 영상, 애니메이션, 보호 문서의 표시 범위를 일반화하지 않는다. 비교 PDF 페이지 수가 보이는 슬라이드 수와 일치하는 경우 숨김 슬라이드를 제외해 비교 페이지를 매핑한다.
- Windows `Zone.Identifier`로 표시된 파일이나 확인 실패는 자동 Office 변환을 건너뛰고 Web-PPT 직접 표시로 보낸다. 한쇼 자동 변환에서도 보호 확인을 적용한다. PowerPoint 자동화 스크립트의 매크로 강제 비활성화, 자체 프로필을 사용하는 LibreOffice, Web-PPT의 SVG 이미지 렌더링을 유지한다.
- 문서 열기의 기본 배율은 **페이지 맞춤**이다. 사용자가 일부 문서에서 90~95%가 적합하다고 보고해, 고정 95% 대신 실제 작업 영역의 높이와 너비를 계산한다. 명시적 100%는 여전히 너비 맞춤이며 90%·95%는 수동 선택 단계에 있다. [배율 계산](src/pdf/pdfViewport.ts), [PowerPoint·한쇼 이용 안내](USER_GUIDE.md)

## 주요 코드와 협업 경계

| 영역 | 먼저 볼 파일 |
| --- | --- |
| 공용 시작 화면·문서 열기·발표 | [App.tsx](src/App.tsx), [StartScreen.tsx](src/components/StartScreen.tsx), [HeaderToolbar.tsx](src/components/HeaderToolbar.tsx), [desktopBridge.ts](src/utils/desktopBridge.ts) |
| Windows 문서 열기와 HWP | [document_open.rs](src-tauri/src/document_open.rs), [hwp_conversion.rs](src-tauri/src/hwp_conversion.rs), [hwp_cache.rs](src-tauri/src/hwp_cache.rs), [rhwp 준비 스크립트](scripts/prepare-rhwp.ps1), [rhwp 패치 폴더](scripts/patches), [레이아웃 회귀 검사](scripts/test-rhwp-layout.ps1) |
| PowerPoint, LibreOffice, 한쇼 | [powerpoint_conversion.rs](src-tauri/src/powerpoint_conversion.rs), [powerpoint_export.ps1](src-tauri/src/powerpoint_export.ps1), [hanshow_export.ps1](src-tauri/src/hanshow_export.ps1), [PresentationPreview.tsx](src/components/PresentationPreview.tsx) |
| 노트·저장 및 Windows 패키징 | [NotebookPanel.tsx](src/components/NotebookPanel.tsx), [notebook_files.rs](src-tauri/src/notebook_files.rs), [Tauri 명령 및 업데이트](src-tauri/src/lib.rs), [Store 패키징](store/package-store.ps1) |
| 웹 앱·원격 문서 | [browserHwpConverter.ts](src/utils/browserHwpConverter.ts), [remoteDocumentLoader.ts](src/utils/remoteDocumentLoader.ts), [웹 앱 및 정리 기록](docs/maintenance/2026-11-24-local-cleanup/REPORT.md) |

- Astra가 PC 기능 개발·수정과 보안을 이어받는다. UI 디자인과 제로베이스 검증은 Gemini/AGY가 맡는다. UI 요청·검증 자료와 웹 공용 소스는 로컬 정리와 배포 작업에서 보존한다.
- AGY 홈페이지는 `D:\App coding\CrowScienceLab`의 작업 영역이다. 웹 앱 배포 폴더는 그 아래 `crowshow`이며, `utility-crowshow.html`, `curriculum.html`, `Code.gs`가 진입·Drive 연동에 사용된다. 웹은 자체 브라우저 HWP 변환 경로를 사용한다. 공용 `App.tsx` 및 문서 열기를 바꾸면 Windows 기능과 브라우저 PDF·HWP·Drive·노트 진입을 함께 점검하고 홈페이지 반영은 AGY와 조율한다.
- 정리 시 현재 배포 파일, 라이선스, Gemini UI·보안 자료와 AGY 변경을 보호하며, 이전 후보·진단 산출물은 원래 폴더를 확인한 뒤 `D:\App coding\_archive` 규칙을 따른다. 이미 시행한 정리의 이동 목록은 `D:\App coding\_archive\CrowShow-2026-11-24-local-cleanup\MANIFEST.csv`에 있다.

## 재현과 검증 기준

Windows x64, PowerShell, WebView2, MSVC와 Windows SDK를 사용한다. Rust 최소 버전은 Cargo 기준 1.90이다. 이번 인계 확인 환경은 Node 26.13.0, npm 11.20.0, Rust 1.98.1이었다. 첫 설치 시 `npm ci`로 잠금 파일을 사용한다. `npm run build`는 PDF.js의 오프라인 CMap·폰트·WASM 등 정적 자산 준비를 포함한다.

```powershell
npm run lint
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline
node scripts/review4-regression.cjs
```

2026-12-18 현행 2.11 작업 트리에서 위 명령이 모두 통과했다. Rust 9개에는 노트 저장 충돌, HWP 캐시·조판, 업데이트 자산 검증, PPT 보호 확인과 형식 불일치 검사가 포함된다. 빌드는 Vite 청크 크기 경고를 출력했고 Rust 링크 단계에도 경고가 있었다. `--offline`은 로컬 Cargo 캐시가 준비된 환경 기준이다. 과거 HWP 보고서에서 실패한 `scripts/regression.cjs` 전체는 이번 인계에서 재실행하지 않았다.

- 로컬 실행은 `npm run tauri:dev`, 검토판 NSIS 빌드는 `npm run tauri:build -- --config src-tauri/tauri.review.conf.json`을 출발점으로 삼는다. 최신 한쇼 검토판과 같은 식별자가 필요하면 보관된 `hanshow-review.json`을 `--config`에 넘긴다. Tauri 빌드의 사전 단계에서 `scripts/prepare-rhwp.ps1`이 변환기를 준비한다. Windows 정식 NSIS는 별도 검토 설정 없이 `npm run tauri:build`, MSIX는 `store/package-store.ps1`이다. 패키징과 공개는 별도 작업이다.
- HWP 그림 회귀는 `scripts/test-rhwp-layout.ps1 -Source 'D:\App coding\_archive\CrowShow-2026-11-23-v2.0-final-qa\hwp-final\input.hwp'`로 실행한다. rhwp 조사 기록은 `D:\App coding\_archive\CrowShow-2026-11-23-rhwp-layout-repair`에 있고, 최종 배포 검증의 PDF 기준본은 `D:\App coding\_archive\CrowShow-2026-11-24-v2.0-release-qa\v2.0-toolbar-package-qa\review-fixed.pdf`다.
- PPT 보호 표시·페이지 맞춤 자료는 `D:\App coding\_archive\CrowShow-2026-11-27-v2.1-qa`, Web-PPT 샘플은 `CrowShow-2026-11-27-v2.11-qa`, 한쇼 입력과 PDF 기준본은 `CrowShow-2026-11-27-hanshow-export-qa`에 있다. 보관 문서는 검증 입력으로 사용한다.

## 다음 검토에서 확인할 항목

1. 현재 2.11을 기준으로 기존 검토 빌드를 열고 시작 창의 교사 아이콘, 소형 창과 작업 창 전환, 세로·가로 PDF의 페이지 맞춤, PPT/PPTX 직접 표시와 한쇼 비교를 확인한다. 한쇼 PDF를 기존 작업 화면으로 넘긴 뒤 저장까지 대조한다.
2. 2.11 공개 요청이 들어오면 PowerPoint와 LibreOffice가 설치된 환경에서 자동 변환 성공·실패 경로를 각각 확인한다. Web-PPT, 한쇼, HWP/HWPX를 같은 후보에서 회귀 검사하고 현재 잠금 파일을 다시 감사한다. 큰 문서와 다른 DPI·폰트 구성에서의 속도와 조판을 검토한다.
3. 차기 제출 시 Partner Center에서 기존 2.0 제출의 실제 상태를 먼저 확인한다. GitHub용 설치 EXE·포터블 ZIP·체크섬 및 Store용 MSIX가 동일한 버전과 기능을 포함하는지 대조하고, 설치 및 압축 해제 경로에서 각각 확인한다.

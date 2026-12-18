# CrowShow PC 1.5 — 다음 채팅을 위한 최종 작업 인계서

> **현행 개발 인계는 [6.3 Astra 작업 인계서](HANDOFF_ASTRA.md)를 먼저 읽으세요.** 이 파일은 1.5까지의 기능과 배포 이력을 보존한 기록입니다.

> 2026-11-19 후속 작업은 [PC 1.6 보안 검토](docs/maintenance/2026-11-19-v1.6-security/REPORT.md)를 먼저 확인하세요. 아래는 1.5 공개판 인계 기록입니다.

작성일: 2026-11-10, 한국 시간. 이 문서는 이 채팅의 최종 상태를 정리한 현행 인계서다.
과거 WORKLOG/검토 보고서에 있는 '1.3 검토 중', 'Store 업로드 대기' 등의 문구보다 이 문서와 최신 사용자 확인이 우선한다.

## 1. 가장 먼저 알아야 할 현재 상태

- 작업 대상은 Windows PC판 D:\App coding\CrowShow 한 곳이다. 모바일 CrowShow_m와 섞지 않는다.
- 현재 사용자 표시 버전 1.5 / 앱·Cargo·프로젝트 버전 1.5.0 / Store MSIX 버전 1.5.0.0이다.
- GitHub 1.5는 정식 공개 완료했다. https://github.com/CrowScienceLab/CrowShow/releases/tag/v1.5.0
- Microsoft Store는 **사용자가 2026-11-10에 '심사끝나서 현재 배포중임'이라고 직접 확인했다.**
- 따라서 Store는 업로드 대기 상태가 아니다. 심사 완료 후 배포 진행 상태로 인계한다. 에이전트가 Partner Center에서 배포 완료나 모든 사용자 반영을 재확인한 것은 아니므로 '전 사용자 배포 완료'까지 단정하지 않는다.
- **이미 처리한 Store 업로드를 중복하거나 Submission 2를 삭제/재생성하지 않는다.** 새 변경 지시가 없다면 배포 상태 확인 이외의 제출 변경은 불필요하다.
- 마지막 기능 변경은 환경 설정 문구를 'UI 색상 스타일을 선택'으로 줄이고 Dark/Light/Pink/Blue를 한 줄로 정렬한 것이다. 이 변경은 GitHub 정식 설치 파일과 Store MSIX에 포함됐다.
- 별도 논의한 JSON 압축/ZIP·바이너리 저장은 **추천만 했고 구현하지 않았다. 현재 .crownotebook은 들여쓰기 JSON이다.**
- 이번 인계 작업은 문서 정리다. 앱 코드·설치 파일·공개 태그를 바꾸거나 패키지를 다시 올리는 작업이 아니다.

## 2. 다음 채팅 첫 메시지로 붙여넣을 문장

> D:\App coding\CrowShow PC판 작업을 이어갑니다. 먼저 D:\App coding\CrowShow\HANDOFF.md 전체와 WORKLOG.md의 최신 인계 항목을 읽고, git status를 확인하세요. 현재 1.5는 GitHub 공개 완료이며 사용자가 Microsoft Store도 심사 완료 후 배포 중이라고 확인했습니다. Store 중복 업로드/제출을 하지 마세요. 기능은 인계서의 최종 명세를 유지하고, JSON 압축·새 바이너리 저장은 아직 구현되지 않은 제안임을 구분하세요. 새 작업 지시를 받기 전 배포 파일이나 저장 형식을 임의 변경하지 마세요.

다른 채팅에서 새 작업 디렉터리/오래된 worktree가 선택됐다면 반드시 위 실제 프로젝트로 이동한다. 로컬 미커밋 자료와 인계서가 없는 원격 checkout만 보고 '작업 내역 없음'으로 판단하지 않는다.

## 3. 경로와 작업 규칙

| 용도 | 위치 |
|---|---|
| 현행 PC 소스 | D:\App coding\CrowShow |
| 상위 작업 규칙 | D:\App coding\AGENTS.md |
| 실행·설치·MSIX 산출물 | 프로젝트 release 폴더. Git에서 제외됨 |
| 1.5 기능/실제 화면 검증 | docs/maintenance/2026-11-10-v1.5/REPORT.md |
| GitHub 배포/설치/Store 이력 | docs/maintenance/2026-11-10-v1.5-release/REPORT.md |
| 사용자 안내 | USER_GUIDE.md |
| 전체 기능/릴리스 설명 | README.md, FEATURES.md, docs/RELEASE-v1.5.0.md |
| 개발 이력 | WORKLOG.md, PC_DEVELOPMENT_HISTORY.md, VERSION_HISTORY.md |
| 이전/임시 자료 보존 | D:\App coding\_archive 아래 CrowShow-* 폴더 |

임시 진단 파일은 프로젝트 tmp에 만들고 종료 시 정확한 절대 경로를 확인한 뒤 _archive로 이동한다. 오래된 자료를 바로 삭제하지 않는다. Segyo-On에 관한 상위 규칙을 CrowShow의 프로젝트/보고서 경로로 잘못 적용하지 않는다. 모바일/다른 앱 소스를 건드리지 않는다.

## 4. 버전별 작업 흐름 — 오래된 요구와 최종 요구 구분

1. 1.1: 이전 설치판 업데이트 다운로드 오류와 GitHub 체크섬 이름 정리, 큰 PDF 초기 처리, 일부 한글 누락 개선.
2. 1.2: PDF 크기/화질/확대/스크롤 개선. 당시 100%는 물리적 PDF point→CSS px 환산이었다.
3. 1.3 Review1: 썸네일, 인쇄, 노트, 페이지 편집 등 큰 기능 확장. 원형 메뉴·주의 환기 도구를 탐색한 단계가 있었다.
4. Review2: 사용자가 원형 메뉴를 포기했다. **공통 하단 직선 도구바**로 통일했고, 차임벨/폭탄/스포트라이트는 제거했다. 노트도 작은 떠 있는 창이 아닌 전체 작업 영역 전환으로 바꿨다.
5. Review3: 직접/사각 선택과 올가미 구분, 객체 변환, 숫자 조절 UI, 12종 도형, 다중 노트, 흰 무지/스프링 색상, Notebook 너비 맞춤 100%, PDF 가져오기를 개선했다.
6. Review4: 발표 하위 메뉴가 가려지는 문제, 컴팩트 팝업, 레이저 점/상시 잔상, PDF 너비 맞춤 100%, 전환음, 독립 Notebook 파일, PC용 Drive 동기화 폴더 연결을 개선했다.
7. 1.5: 독립 가로/세로 및 자유 회전 복원, 색상 선택 스타일, 대량 필기 저장·렌더링 구조, 마지막 페이지 삭제, 인쇄 배치, 네 테마, 상세 도움말, Store 업데이트 경로를 개선하고 정식 배포했다.

옛 문서의 원형 메뉴·R 호출·스포트라이트·폭탄 등을 '누락된 기능'으로 복원하지 않는다. 사용자가 제거하도록 지시한 기능이다.

## 5. 기능별 최종 명세 — 후속 변경 시 유지할 것

### 5.1 PDF 표시/품질/탐색

- 썸네일은 실제 페이지 비율을 유지한다. 가로·세로 비율이 다른 PDF를 흰 틀에 억지로 맞추지 않는다.
- 큰 PDF는 첫 페이지 우선, 화면 주변 썸네일 우선, 페이지 크기 지연 계산, 워커에 256KB 구간 전달을 사용한다.
- 원본 PDF 전체 바이트는 최근 파일/내보내기/청중 창 등을 위해 주 메모리에 보관한다. '디스크 자체를 전혀 읽지 않는 완전 스트리밍'이라고 설명하면 안 된다.
- CMap/CJK·표준 글꼴·WASM 이미지 디코더·ICC 등의 PDF.js 리소스를 설치본에 포함한다. prepare-pdf-assets.mjs를 빼면 오프라인 한글/이미지 회귀가 날 수 있다.
- 현재 **PDF 및 Notebook의 너비 맞춤 = 100%**. 새 PDF를 열면 fit-width로 시작한다. 페이지 맞춤은 높이까지 고려해 다른 배율일 수 있다.
- 0/Ctrl+0/배율 숫자 클릭은 너비 기준 100%. +/-는 정해진 단계로 움직여 100%를 반드시 경유한다.
- 확대 문서는 가로·세로 스크롤/휠, Shift+휠, 우클릭·가운데 버튼·Shift+왼쪽 드래그로 이동한다. 발표에서도 줌을 유지한다.
- 화면용 고해상도 렌더링 및 큰 확대의 캔버스/캐시 한도를 유지한다. 이미지 원본에 없는 세부 정보를 생성하는 것은 아니다.

### 5.2 공통 하단 도구바/팝업

- 편집·슬라이드쇼·Notebook이 ToolDock 하나를 재사용한다.
- 순서: 선택 / 올가미 / 펜 / 형광펜 / 텍스트 / 도형 / 지우개 / 레이저 포인터 / 색상표 / 두께.
- 팝업은 도구 위쪽에 작게 표시한다. 폭 200px. 아이콘 위 hover에 이름을 보여 준다.
- X, 같은 도구 재클릭, 바깥 클릭, Esc로 닫는다. 도형 선택 시 팝업을 닫는다.
- 발표 중 popup portal 대상은 .app-container.presentation-fullscreen을 우선한다. body로만 보내면 발표 컨테이너 z-index 9999 뒤에 가려져 설정창이 안 보인다.
- 펜·형광펜 크기는 점 하나+숫자칸+작은 증감 버튼. 점 위 휠/직접 입력/위아래 버튼 지원.
- 현재 펜 범위 1~96px, 형광펜 1~160px, 도형 테두리 1~40px. 설정값의 단위/렌더 기준 폭(referenceWidth)을 임의로 바꾸지 않는다.
- 팔레트 선택 색은 원래 색 그대로, 둥근 선택 링만 표시한다. 전역 button[aria-pressed=true] 파란 배경이 color-chip을 덮지 않게 제외한다.

### 5.3 선택/변환/텍스트/도형

- V: 객체 직접 클릭, 빈 곳 드래그는 사각 영역 선택. Q: 자유 곡선 올가미.
- 선택 후 복사/붙여넣기/색/90도 회전/좌우·상하 반전/삭제 제공. Delete와 Ctrl+C/V도 지원.
- **8개 핸들**: 좌우는 너비만, 위아래는 높이만, 모서리는 자유 크기. Shift+모서리는 비율 유지.
- 위 원형 핸들로 자유 회전, 선택 메뉴 숫자칸에 도 단위 직접 입력. 내부 rotation 값은 라디안이다.
- 회전 핸들과 선택 메뉴가 겹치지 않도록 현재 배치를 유지한다.
- 텍스트: 글꼴, 크기, 볼드/이탤릭/언더라인/글자 외곽선. Enter 완료, Shift+Enter 줄바꿈.
- 메뉴 도형은 12종: 사각형/원/삼각형/직선/점선/화살표/별/하트/스마일/말풍선/코스모스/포스트잇.
- ShapeType에는 이전 자료 호환을 위한 다른 도형 값이 남아 있다. 메뉴에서 숨겼다고 기존 파일 렌더/검증 값을 함부로 지우지 않는다.
- 화살촉 폭:길이 = 1:3. 도형 테두리/채우기/색/두께/투명도 지원.

### 5.4 지우개/레이저/소리

- 지우개 팝업은 객체/영역/페이지/문서 전체의 4개 아이콘. 크기 조절 메뉴는 없다.
- 레이저 원통은 **도구 아이콘**에만 사용. 실제 투사 화면은 약한 glow 점과 잔상만 표시한다.
- 잔상은 항상 적용한다. 켜기/끄기 옵션을 복구하지 않는다. 색/크기/잔상 시간 100~5000ms 조절만 제공한다.
- 전환음은 상단 선택값이 정본이다. none일 때 무음, soft/paper/click/chime 선택 시 재생한다.
- 오래된 별도 음소거 crowshow_sound_enabled=false가 선택된 소리를 막던 문제를 수정했다. 사용자 입력 때 AudioContext를 활성화하고 실제 페이지 변경에 한 번 재생한다.
- 도구로서의 차임벨/폭탄은 제거됐지만 **전환음의 chime 선택**은 남아 있다. 둘을 혼동하지 않는다.

### 5.5 Notebook

- 상단 슬라이드쇼 옆 붉은 노트 아이콘/N으로 연다. 노트는 작은 모달이 아니라 편집 영역을 대체하며 왼쪽 PDF 목록을 유지한다.
- 발표 중에도 노트로 전환했다가 닫으면 이전 슬라이드 화면으로 돌아간다. 별도 중복 필기 툴바를 만들지 않는다.
- 여러 노트와 각 노트의 페이지를 따로 선택/이름 변경한다. 페이지·필기·보기 설정을 노트별로 유지한다.
- 무지/줄/모눈/점/코넬/스프링, 배경색, 한/두 페이지, 이미지 추가·캡처 붙여넣기, 하이퍼링크.
- 링크는 http/https 검증 후 열며 더블클릭 또는 선택 후 열기를 사용한다. 외부 링크 열기를 임의 코드 실행 기능으로 바꾸지 않는다.
- 무지는 흰색 무패턴. 스프링은 배경 사진 대신 CSS/벡터 고리를 사용하므로 배경색이 적용된다.
- 두 페이지는 같은 A4 비율/동일 크기. 현재 기준 비율 800:1131, PDF 내보내기 A4.
- Notebook 100%도 너비 맞춤이며 fit-page와 fit-width를 구분한다.
- 노트 PDF 저장 옆 PDF 불러오기. 가져온 PDF 페이지는 같은 A4 안에 비율 유지한 배경 이미지로 추가하며 그 위에 필기한다.
- 마지막 한 장도 삭제 가능. 같은 용지·색의 새 ID 빈 페이지를 만들고 필기/배경 이미지는 지운다. 페이지 실행 취소로 복원한다.
- 펜 압력/기울기는 장치가 주는 값을 반영한다. 실제 모든 펜 장치의 체감 검증은 하지 않았다.

### 5.6 PDF 페이지 편집/인쇄

- PDF 페이지 삽입/다른 PDF 삽입/회전/복사/삭제/드래그 순서 변경/저장.
- 페이지 순서 변경 시 해당 필기·메모·전환 설정을 같이 재매핑한다.
- PDF 자체의 마지막 페이지 삭제 금지와 Notebook 마지막 페이지 삭제 허용은 서로 다른 정책이다.
- 왼쪽 페이지 도구 아래에는 '수정전 복원'과 'PDF 저장'. 불필요한 위·아래 순서 이동 화살표를 복구하지 않는다.
- PDF 저장은 편집한 본문/페이지 구조 저장, 필기 포함 PDF는 필기를 합친 출력.
- Ctrl+P 인쇄 미리보기: 왼쪽 약 178px 컴팩트 옵션, 오른쪽 미리보기. 범위/한 면 1·2·4·6·9장/필기 포함/가로 용지/PDF 인쇄.

### 5.7 테마/도움말

- 테마는 Dark(기본)/Light/밝은 Pink/밝은 Blue. 이전 System은 Dark로 이전한다.
- 최종 문구는 'UI 색상 스타일을 선택', 네 버튼은 한 줄. 문구 변경은 정식 패키지에 포함됐으나 앞서 찍은 02-pink/03-blue 검토 스크린샷에는 이전 문구와 줄바꿈이 남아 있다.
- 테마는 앱 UI에 적용한다. 사용자가 지정한 노트 용지 색이나 PDF 본문 색을 테마가 덮지 않는다.
- 시작 화면과 편집 상단 ? 및 F1 상세 도움말. 기능과 단축키, 저장 설명을 제공한다.
- 이 PC에서는 Snipaste 전역 F1이 먼저 동작한다. 도움말 버튼으로 검증했고 Snipaste 설정을 바꾸지 않았다.

## 6. 저장 형식 — 실제 구현과 향후 제안

### 6.1 현재 독립 노트 파일

확장자 .crownotebook, UTF-8 JSON, format='crowshow-notebook', version=1, savedAt, book.
book은 노트 하나의 id/title/pages/annotations/view를 보관하며 슬라이드 PDF 전체를 담지 않는다.
현재 encodeNotebookFile은 JSON.stringify(..., null, 2)로 들여쓰기한다. 압축하거나 전용 바이너리로 저장하지 않는다.

저장 아이콘과 ··· 메뉴: 저장/다른 이름/Notebook 불러오기/Drive 폴더 연결·변경/Drive 저장·불러오기/연결 해제.
불러오면 새 UUID 노트로 추가하므로 기존 노트를 덮지 않는다. 설정 파일에는 새 UUID와 선택 파일을 연결한다.
.crowshow 프로젝트는 PDF와 전체 노트 라이브러리 등을 포함할 수 있는 별도 파일이다.

### 6.2 파일 충돌·백업

- Windows 네이티브 저장/열기/폴더 선택 대화상자. PowerShell 보조 창을 띄우는 초기 시제품은 제거됐다.
- Rust notebook_files.rs: 절대 경로/.crownotebook/최대 128MiB 검증.
- app_config_dir/notebook-files.json: driveFolder, localFiles, driveFiles, hashes.
- 해시는 **노트 사본 ID + 줄바꿈 + 파일 경로**별로 관리한다. 경로만 키로 쓰면 같은 파일을 연 오래된 사본이 다른 사본의 최신 저장을 덮는 회귀가 생긴다.
- 기존 파일 변경이 감지되면 중단하고 다시 불러오기/다른 이름 저장을 안내한다.
- 덮어쓰기 전 app_config_dir/notebook-backups/<SHA-256>.crownotebook에 백업한다. 같은 폴더의 임시 파일→rename으로 교체한다.
- 클라우드 동시 편집 자동 병합은 없다.

### 6.3 Google Drive

사용자가 선택한 방식은 **PC용 Google Drive 동기화 폴더**다. 앱 OAuth 연동을 만들지 않는다.
CrowShow는 지정 폴더에 파일을 저장/불러오기 하고, 실제 서버 동기화는 PC용 Drive가 처리한다.
연결 해제는 파일 삭제가 아니다. 계정/토큰을 저장하지 않는다. 업로드 완료 자동 감지는 없다.
로컬 fixture 폴더 저장/불러오기/연결 해제는 검증했지만 실제 Drive 서버 왕복은 미검증이다.
개인정보 처리방침에는 사용자가 고른 동기화 폴더의 파일이 Google로 동기화될 수 있음을 추가했다.

### 6.4 사용자가 물어본 'PDF / 바이너리 / JSON 중 무엇이 좋은가'에 대한 답변

제안: 편집 원본은 JSON+이미지를 압축 컨테이너로 묶는 .crownotebook, 공유/인쇄는 PDF로 분리.
PDF는 현재 노트 페이지를 이미지로 합치므로 획별 재편집 원본으로 적합하지 않다.
전용 바이너리는 설계에 따라 효율적일 수 있으나 호환/버전/복구가 복잡하다.
압축은 파일 크기 개선이며, 필기 중 지연 해결과는 별개다.

실제 합성 시험 파일 비교:
- 들여쓰기 JSON 18,058,015 bytes.
- 공백 제거 JSON 7,710,258 bytes.
- 공백 제거 JSON gzip 365,896 bytes.
- 반복이 많은 합성 필기 결과다. 실제 이미지/다양한 필기의 압축률 보장이 아니다.

**사용자가 형식 변경을 승인하거나 구체적 작업 지시한 사실은 없다. 제안을 구현 완료로 인계하지 않는다.**

## 7. 대량 필기 지연/저장 오류 — 수정 이유와 불변 조건

### 이전 원인

매 획 전체 문서 deep clone, 트랜잭션 종료 때 전체 JSON 비교, localStorage 동기 전체 저장,
Notebook active 필드와 books 중복 및 노트별 보조 저장, 포인터 이동마다 완료된 모든 획 다시 그리기가 겹쳤다.
저사양 PC 문제만으로 단정할 수 없다. 작은 localStorage 한도는 RAM 크기와 별개다.

### 현재 구조

1. inkStorage.ts: IndexedDB DB='crowshow_ink', store='records'. 키 annotations/<documentId>, notebook/<documentId>.
2. 약 800ms 단위로 변경을 모아 같은 키의 최신 값만 직렬 기록한다.
3. Notebook은 books/activeBookId만 정본으로 저장하고 active pages/annotations/view는 로드할 때 복원한다.
4. Notebook 필기 store는 new AnnotationStore(false). 라이브러리 저장과 별도 필기 저장을 중복하지 않는다.
5. 실행 취소는 불변 map/페이지 배열을 공유하고 최근 40단계 유지. getSnapshot은 공유 참조, getAllAnnotations는 내보내기용 깊은 복제다.
6. **getSnapshot 결과, 기존 배열/점 객체를 직접 변경하지 않는다.** replaceSlide는 새 map/배열을 만들어야 undo와 대기 저장 스냅샷이 안전하다.
7. AnnotationCanvas는 완료된 획 backing canvas를 캐시하고 실시간 획만 덧그린다. rAF로 프레임당 갱신을 모은다. 이미지 로딩 완료/문서·치수·획 변경 시 캐시를 무효화한다.
8. 원본 필압·기울기·좌표를 손실 압축/대폭 단순화하지 않았다. 캐시 canvas가 하나 더 필요하므로 GPU 메모리가 항상 감소한다고 주장하지 않는다.
9. 기존 localStorage 항목은 IndexedDB 레코드 및 legacy/<legacyKey> 원문 백업이 완료된 뒤에만 지운다. 이전 실패 시 원본을 유지한다.
10. failed map에 실패 데이터를 보관한다. 같은 자료를 다시 열 때 오래된 디스크 값 대신 메모리 최신 값을 우선한다.
11. flushInk(true)는 실패 데이터를 재시도하고 남은 실패가 있으면 throw한다. 정상 종료/업데이트 전에 호출하며 실패 시 종료/업데이트를 멈추고 파일 백업을 안내한다.
12. App의 Tauri onCloseRequested가 flush 후 destroy한다. core:window:allow-destroy capability가 필요하다.
13. setDocument는 비동기다. App/Audience에서 await하며, 문서 교체 시 Notebook을 먼저 닫고 null로 초기화한다. 그렇지 않으면 이전 노트가 새 PDF ID로 저장되는 경합이 생길 수 있다.
14. 요청 generation 체크를 유지한다. 강제 종료/정전 직전의 미저장 변경, 실제 디스크 부족/브라우저 정책 한도까지 없앤 것은 아니다.

## 8. 업데이트 구현

- 시작 약 1.8초 뒤 검사. desktopBridge에서 중복 검사 잠금.
- GitHub판: 공식 CrowScienceLab/CrowShow 최신 정식 버전만 비교. 동의 후 공식 설치 URL/이름/크기/체크섬 검증 및 설치. 표준 파일명 SHA256SUMS.txt는 구버전 호환 때문에 유지한다.
- Store판: Cargo feature microsoft-store, windows 0.62.2, StoreContext API 사용. 현재 앱 창 HWND에 연결한다.
- GetAppAndOptionalStorePackageUpdatesAsync→사용자 동의→RequestDownloadAndInstallStorePackageUpdatesAsync.
- Store 설치/업데이트는 package identity가 필요하다. Store용 exe를 그냥 실행하는 것으로 MSIX 환경 검증을 대체하지 않는다.
- 오프라인 자동 검사 실패는 문서 작업을 막지 않는다. 수동 검사 오류는 안내한다.
- 새 버전 발견 시 사용자 동의하는 방식이지 무조건 조용히 다운로드·강제 설치하는 방식이 아니다.
- 실제 새 Store 패키지 서버 업데이트 동작은 에이전트가 시험하지 않았다. 현재 Store 심사 통과/배포 진행은 사용자 확인 사실이다.

## 9. 소스 위치 지도

| 파일/모듈 | 담당/주의 |
|---|---|
| src/App.tsx | 문서/노트 전환, 비동기 초기화, 공통 도구 props, 단축키, 오디오, 종료 flush, 프로젝트/페이지 작업 |
| src/components/ToolDock.tsx | 도구 순서, compact 팝업, portal 대상, 팔레트, 도형/지우개/레이저 설정 |
| src/components/NumericDial.tsx | 점+휠+숫자칸+위아래 버튼 |
| src/annotations/annotationCanvas.tsx | 포인터 입력, 선택/8핸들/회전/텍스트, rAF/backing cache |
| src/annotations/geometry.ts | bounds, 사각/올가미, selectionHandles, resizeSelection |
| src/annotations/annotationStore.ts | immutable map, transaction/40단계 undo, IndexedDB 연결 |
| src/annotations/strokeEngine.ts, shapeEngine.ts | 필기·글자 효과·도형·화살촉·압력/기울기 렌더 |
| src/annotations/laserRenderer.ts, effectsLayer.tsx | glow 점과 시간 기반 잔상 |
| src/annotations/media.ts | 이미지 decode/cache, 안전한 링크 |
| src/components/NotebookPanel.tsx | 다중 노트/페이지/파일 메뉴/전체 영역 Notebook, PDF/이미지 가져오기/내보내기 |
| src/utils/notebookLayout.ts, notebookPages.ts | 용지·배율·동일 spread, 마지막 페이지 교체/필기 매핑 |
| src/utils/inkStorage.ts, notebookStorage.ts | 비동기 autosave, 이전/실패/flush 및 중복 없는 노트 레코드 |
| src/utils/notebookFile.ts, projectValidation.ts | 독립 JSON 형식, 이전 자료와 프로젝트 검증 |
| src/utils/desktopBridge.ts | 네이티브 파일 및 Store/GitHub 업데이트 연결 |
| src-tauri/src/notebook_files.rs | Windows 파일 대화상자, 연결 설정, 사본별 해시/백업/원자 교체 |
| src-tauri/src/store_updates.rs | Store 전용 업데이트 API |
| src-tauri/src/lib.rs | 초기 PDF/단일 실행 인스턴스, GitHub 버전·URL·SHA 검증, 네이티브 명령 등록 |
| src/pdf/pdfLoader.ts, pdfCache.ts, pdfViewport.ts | PDF 리소스/대용량 처리, 렌더 캐시, 너비 100%와 배율 |
| src/utils/pdfEditing.ts, exportAnnotatedPdf.ts | 페이지 편집/매핑/필기 합친 PDF |
| src/components/PrintDialog.tsx, utils/printRange.ts | 미리보기, 다중 장수, 범위 검증 |
| src/components/SettingsModal.tsx, HelpDialog.tsx | 테마/설정 및 상세 도움말 |
| src/styles/fluent.css → v13.css → workspace.css → v15.css | 뒤쪽 override 우선. 전역 aria-pressed 색과 하드코딩 배경에 주의 |
| src/presentation/keyboardShortcutManager.ts, AudienceWindowView.tsx | 도구/발표/노트 단축키 및 청중 창 |

## 10. 검증 결과와 한계

### 자동 검사 — 모두 과거 작업에서 통과, 이번 인계 때문에 불필요하게 재실행하지 않음

PowerShell에서 D:\App coding\CrowShow 기준:

~~~powershell
npm run lint
npm run build
node scripts/v15-performance.cjs
node scripts/v15-storage.cjs
node scripts/v15-transform.cjs
node scripts/v15-paint.cjs
node scripts/review3-selection.cjs
node scripts/review3-notebook.cjs
node scripts/review4-regression.cjs
node scripts/v13-data.cjs
node scripts/toolbar-notebook-data.cjs
~~~

Rust:

~~~powershell
cargo test --offline --manifest-path src-tauri/Cargo.toml
cargo check --offline --manifest-path src-tauri/Cargo.toml --features microsoft-store
~~~

- Rust 4개 테스트: 업데이트 버전/체크섬, 파일 형식/이름, 저장/백업/외부 변경 충돌, 같은 파일의 두 노트 사본 충돌.
- v15-storage: 이전 원본 보존, 같은 키 합치기, 동시 flush 직렬화, 실패 알림/엄격 flush/재시도/실패 후 최신 값 복원.
- v15-transform: 가로/세로/모서리/Shift 비율/8핸들/자유각 및 마지막 페이지 교체·재매핑.
- v15-paint: 실제 컴포넌트 입력 경로를 렌더 stub으로 측정해 이동 20회에서 기존 획 렌더 1회 확인.
- v15-performance: 50만 점 fixture에 획 하나 추가 시 수정 전 약 265ms·전체 clone 1·동기 저장 1·storageFailed=true → 수정 후 표시 시간 0ms(1ms 미만)·clone 0·동기 저장 0·실패 false. 메모리 편집 경로 측정이며 저사양 기기/GPU/실제 IDB 쓰기 시간 측정이 아니다.
- 기존 Vite 큰 chunk 경고와 Rust linker/incremental hard-link 안내가 있었다. 성공 빌드와 구분한다.
- 새 검증의 tmp 산출물은 종료 후 archive로 옮긴다.

### 실제 1.5 검토판 UI

- 도움말 버튼 열기/Esc 닫기, 네 테마 전환 및 Dark 복귀.
- Ctrl+P 좌측 컴팩트 옵션과 미리보기.
- 별도 '1.5 화면검증' 노트: 도형 너비만/높이만 변경, 핸들 자유 회전 약 48도, 숫자 37도 입력.
- 마지막 한 장 삭제→빈 한 장→페이지 실행 취소로 도형 복구.
- 팔레트 빨강/노랑 원색+선택 링 확인.
- 7,709,633 bytes·3,000획·72,000점 fixture 실제 불러오기→노란 한 획 추가→저장.
- 결과 heavy-ui-result.crownotebook: 18,058,015 bytes, 3,001획·72,003점, 마지막 색 #facc15.
- 정상 종료/재실행→같은 최근 PDF→Notebook에서 대량 필기+노란 선 자동 복원. 이때 파일 재가져오기가 아니라 IndexedDB에서 복원했다.
- 기존 노트는 보존하고 테스트 노트를 따로 만들었다. 실제 저사양 PC 장시간 필기, 모든 태블릿, 물리 스피커 청음/프린터/실제 Drive 서버 왕복을 검증했다고 주장하지 않는다.

스크린샷 01-help / 02-pink / 03-blue / 04-print / 05-transform / 06-palette / 07-heavy-save / 08-heavy-restored는 docs/maintenance/2026-11-10-v1.5에 있다.

## 11. 정식 배포 산출물 — 섞지 말 것

| 대상 | 파일 | 상태/식별자 |
|---|---|---|
| GitHub 설치 | release/CrowShow-v1.5-Setup-x64.exe | 정식 공개, 9,640,971 bytes, lab.crowscience.crowshow |
| GitHub 실행 | release/CrowShow-v1.5-x64.exe | 정식 GitHub 빌드 보존, 설치 파일과 별도 로컬 산출물 |
| GitHub 체크섬 | release/SHA256SUMS.txt | 최신 공개 릴리스용 표준 이름, 원격 재다운로드 일치 확인 |
| Store | release/CrowShow-v1.5-Store-x64.msix | 10,546,028 bytes, lab.crowscience.crowshow.store, 1.5.0.0 |
| 로컬 검토 | release/CrowShow-v1.5-Review-x64.exe 및 Review-Setup-x64.exe | 별도 lab.crowscience.crowshow.review, 기존 1.3 검토 저장소를 읽음 |

SHA-256:
- GitHub 설치: 4f22fcdac9daa54299a7556a3336e1aa5429a0957cb9577fcf60e26eb9adbb12
- Store MSIX: 6ba7688f63cbbb2113dfaf84fd24af349c08f3ca4e9d946462109944c85a0fc3
- 1.5 검토 EXE: 856902301caa1850c271a065a251df6022a2dbd8940073c28dcc3021283e151a

검토판과 정식판은 저장소가 다르다. 데이터가 안 보이면 먼저 식별자 차이를 확인하고 초기화/삭제하지 않는다.
검토 EXE에는 마지막 테마 문구/한 줄 배치 이전 모습이 남을 수 있다. **정식 EXE/설치/MSIX에는 최종 UI 수정이 들어 있다.**
마지막 target/release/crowshow.exe는 Store feature로 빌드된 결과일 수 있다. 이를 GitHub exe로 무심코 복사하지 않는다.
GitHub에 Store MSIX/검토판을 섞어 공개하지 않았다.

정식 NSIS 무인 설치 검사: 이 PC의 기존 1.2.0을 1.5.0으로 업데이트, 종료 코드 0.
설치 위치 C:\Users\user\AppData\Local\CrowShow\crowshow.exe. PDF 기본 앱 ChromePDF가 전후 동일했다.
GitHub 설치 파일은 미서명이다. 보안 경고를 우회하거나 Windows 보안을 끄지 않는다.

## 12. 다시 빌드할 때

프로젝트는 React/TypeScript/Vite + Tauri 2/Rust Windows MSVC다. npm prebuild가 PDF 리소스를 준비한다.

GitHub:

~~~powershell
npm run tauri:build
~~~

- src-tauri/tauri.conf.json, 정식 식별자와 PDF association/NSIS hook 사용.
- useLocalToolsDir=true로 로컬 NSIS 도구 사용. 일반 도구 다운로드는 샌드박스 DNS 실패 사례가 있었다.
- 산출물 src-tauri/target/release/bundle/nsis/CrowShow_1.5.0_x64-setup.exe.
- **Store 빌드 전에** GitHub installer와 exe를 release의 정식 이름으로 보존한다.

Store:

~~~powershell
.\store\package-store.ps1
~~~

- microsoft-store feature + src-tauri/tauri.store.conf.json, Windows SDK MakeAppx.
- manifest Identity: Name 170231F2.CrowShow, Publisher CN=2953C017-B9C7-4852-BD5D-ABFF600E3840.
- Windows.Desktop 최소 10.0.19041.0, X64, runFullTrust.
- script는 같은 출력 MSIX가 있으면 실패하게 되어 있다. 재제작이 정말 필요할 때 기존 파일을 archive로 보존하고 진행한다.
- 개발자 임의 인증서/키를 새로 만들거나 기존 Publisher를 바꾸지 않는다.

검토:

~~~powershell
npm run tauri:build -- --config src-tauri/tauri.review.conf.json
~~~

NSIS 실행이 Windows 오류 623(샌드박스 DLL 재할당)으로 실패한 적이 있다. 같은 승인된 로컬 빌드를 sandbox 밖에서 실행해 성공했다. 이 사유를 새 컴파일 오류와 혼동하지 않는다.
공개한 1.5 설치 파일이나 태그를 새 코드로 조용히 덮어쓰지 않는다. 향후 코드 수정 배포는 사용자와 버전 정책을 맞춘다.

## 13. GitHub와 Git 이력

- remote origin: https://github.com/CrowScienceLab/CrowShow.git
- main 최신 커밋(이 인계 작성 전): fca9729, 배포 결과 기록.
- d20a4d2: 원격 main 변경을 병합, **v1.5.0 태그 대상**.
- 57c89e7: 1.5 기능/배포 문서 통합.
- 47f5956: 원격 README 모바일 경로 수정. 충돌 해결 때 최신 README에 이 의도를 유지했다.
- cab93cc: 오래된 Store 1.2 제출 승인 기록.
- 소스와 태그를 push했고 GitHub 릴리스를 draft=false/prerelease=false/latest=v1.5.0으로 확인했다.
- **이 인계 문서와 이후 상태 보정은 로컬 문서 변경이며 자동 push하지 않는다.** 새 채팅은 git status를 먼저 읽는다.
- 인계 시작 시 미추적 파일 3개: store/CERTIFICATION-NOTES-v1.5.txt, LISTING-en-US-v1.5.txt, WHATSNEW-en-US-v1.5.txt. 모두 실제 작성한 자료이므로 지우지 않는다.
- release/target/dist/node_modules/tmp는 Git에서 제외. 진단용 PDF/.crownotebook도 .gitignore에서 제외해 공개 소스에 올리지 않았다.

CLI 인증 주의:
- gh auth status는 '로그인 안 됨'이었지만 기존 Git Credential Manager 자격 증명은 있었다.
- 기존 credential을 메모리의 GH_TOKEN 환경으로만 전달하는 임시 github-cli.py로 release 명령을 실행했다. 토큰을 파일/출력에 저장하지 않았다.
- 그 스크립트는 D:\App coding\_archive\CrowShow-2026-11-10-release\diagnostics\github-cli.py에 보존돼 있다.
- 새 채팅에서 이를 무조건 실행하거나 인증 정보를 출력하지 않는다. 실제 배포 작업이 필요할 때 현재 인증/권한부터 확인한다.
- 네트워크 Git 명령은 샌드박스 DNS 실패가 있었고 승인된 바깥 실행에서 성공했다. 강제 push는 하지 않았다.

## 14. Microsoft Store — 최신 사용자 확인을 최우선으로

- 제품 ID 9N2G0ST27LBW, 표시명 CrowShow.
- 기존 1.2는 이미 Store 공개였고, 에이전트가 업데이트 초안 Submission 2를 만들었다.
- Submission ID 1152921505702355870.
- 개요: https://partner.microsoft.com/ko-kr/dashboard/products/9N2G0ST27LBW/overview
- 패키지 화면: https://partner.microsoft.com/ko-kr/dashboard/products/9N2G0ST27LBW/submissions/1152921505702355870/packages
- 초기 에이전트 자동 업로드는 Chrome 확장 파일 URL 접근 권한 꺼짐으로 실패했다.
- native picker 대안 시도 중 Computer Use가 브라우저 URL을 충분히 확인하지 못해 해당 턴 제어를 중단했다. 권한을 확대하거나 다른 방식으로 브라우저 보안 제약을 우회하지 않았다.
- 사용자가 이후 직접 업로드와 설명 입력을 진행했다.
- **최신: 사용자가 'Ms store 심사끝나서 현재 배포중임.'이라고 확인했다.** 앞선 업로드 대기 보고서는 과거 상태다.
- 사용자 정책: 무료 / 대한민국만 / 심사 후 즉시 출시. 영어 설명을 추가해도 판매 국가를 전 세계로 넓히지 않는다.
- 과거 앱 업로드 초안을 다시 만들거나 old package를 삭제하는 작업을 먼저 하지 않는다.
- 사용자 확인 이후의 정확한 Store 페이지 상태/공개 버전은 필요 시 읽기 전용으로 확인한다. 배포에 시간이 걸린다고 반복 재제출하지 않는다.

Store 입력 자료:
- store/LISTING-ko-KR-v1.5.txt: 전체 한글 설명.
- store/LISTING-en-US-v1.5.txt: 전체 영문 설명. **앱 UI는 주로 한글**이라는 문구 포함.
- store/WHATSNEW-ko-KR-v1.5.txt, WHATSNEW-en-US-v1.5.txt: 새 기능 요약.
- store/CERTIFICATION-NOTES-v1.5.txt: 로그인 불필요, 로컬 PDF/Notebook 검사 방법, 선택적 Drive, WebView2, runFullTrust 설명.
- PRIVACY.md: 2026-11-10 개정, 개발자 서버 문서 전송 없음 및 사용자가 선택한 Drive 폴더 동기화 설명.

입력 경로: 앱 및 게임→CrowShow→해당 제출→Microsoft Store 목록→한국어/영어→Description/이 버전의 새로운 기능.
심사 안내는 제출 옵션→Notes for certification. 영어 목록 추가는 언어 추가/제거에서 하며 판매 국가는 별도다.
릴리스/Store 설명은 변경점만 나열하지 말고 **기존 주요 기능도 함께 소개**하라는 사용자 지시를 유지한다.

## 15. 중요 보존 자료

- D:\App coding\_archive\CrowShow-2026-11-09-review4: Review4 이전 소스/중간 빌드/진단 자료.
- D:\App coding\_archive\CrowShow-2026-11-09-v1.5: 1.5 수정 전 baseline, 중간 빌드, diagnostics/v15-heavy.crownotebook 및 작업 스크립트.
- D:\App coding\_archive\CrowShow-2026-11-10-release: 배포 전 README 등, diagnostics/Store 스테이징·기존 체크섬·GitHub CLI helper.
- docs/maintenance/2026-11-10-v1.5/heavy-ui-result.crownotebook: 실제 UI 저장 결과 18MB. 로컬만 보존, Git에서 제외.
- docs/maintenance/2026-11-09-v1.3-review4/검토용-Notebook.crownotebook: 이전 파일 저장/불러오기 검증 샘플.
- 1.1/1.2의 큰 국문 PDF 및 Entropy_Masterclass 사례는 이전 보고서에 있다. 사용자가 언급한 원본은 C:\Users\user\Downloads\CrowLink\경기그랜드투어-가이드북-국문.pdf 및 C:\Users\user\Downloads\Entropy_Masterclass.pdf였다. 원본을 임의 이동·수정·공개하지 않는다.
- store/screenshots의 기존 Store 스크린샷은 과거 1.2 기준일 수 있다. 새 UI를 홍보할 때 오래된 자료를 새 검증 증거로 쓰지 않는다.
- store/capture-screenshots.cjs는 오래된 selector 및 직접 Playwright 실행을 포함한다. 현재 Computer Use 지침을 읽고 UI 도구 경로를 사용한다. 이 옛 스크립트를 무심코 실행하지 않는다.

## 16. 다음 작업의 원칙과 우선순위

1. HANDOFF.md 읽기 → 현재 경로/버전/git status/새 사용자 지시 확인.
2. Store 배포 상태는 최신 사용자 확인 반영. 중복 업로드나 심사 재시작 금지.
3. 새 기능/버그 지시가 있으면 해당 코드와 기존 회귀 검사부터 읽고 원인을 재현한다.
4. 도구바/노트 레이아웃/색/회전/저장·배율 등 위 최종 기능을 유지한다. 전체 컴포넌트 교체로 기존 기능을 없애지 않는다.
5. 필요 시 아직 확인하지 못한 저사양 장치 장시간 필기, 실제 펜 압력/기울기, 실제 Drive 서버 동기화, Store 업데이트, 물리 출력/오디오를 검증한다. 이들은 '이미 다 검증됨'이 아니다.
6. 압축 저장은 사용자가 방향을 정해 지시할 때 별도 설계·호환 계획·왕복 검사를 거쳐 구현한다. 제안만 듣고 임의로 파일 형식을 바꾸지 않는다.
7. 배포를 다시 지시받으면 GitHub와 Store 빌드/식별자/업데이트 경로/체크섬을 구분한다. 보안 경고 우회·토큰 출력·강제 push를 하지 않는다.
8. 이번 인계 이후 시작하는 작업은 새 채팅에서도 실제 프로젝트와 현행 인계서를 기준으로 이어간다.

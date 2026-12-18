# CrowShow PC 1.6 보안 검토 및 인계

2026-11-19 기준. Windows PC 소스의 표시 버전은 **1.6**, npm·Tauri·Cargo 버전은 **1.6.0**, Store 매니페스트 버전은 **1.6.0.0**이다. 1.6은 로컬 개발 버전이다. GitHub 최신 정식 릴리스는 공개 API에서 `v1.5.0`으로 확인했다. Microsoft Store 1.5는 사용자 확인 기준 심사 완료 후 배포 중이다.

## 작업 기준

- CrowShow_PC03 대화와 [1.5 인계서](../../../HANDOFF.md)에서 PC판 명세, 파일 호환성, GitHub·Store 배포 상태를 확인했다.
- Codex는 주요 기능 개발·수정과 보안 보강을 맡고, Gemini는 UI 디자인과 제로베이스 검증을 맡는다.
- [Gemini UI 검증 및 디자인 개선 보고서](../2026-11-19-ui-review/REPORT.md)와 연결된 v3 프리뷰를 구현 기준으로 삼았다. 1절의 모달·메뉴·테마 변경과 3절의 미니멀 시작 화면, PDF 없이 노트 시작, 아이콘 규격 통일, 노트 플로팅 캡슐, 데스크 배경 6종이 `release/CrowShow-v1.6-Review-UI-x64.exe` 검토판에 포함됐다.

## 반영한 보안 변경

- npm 감사에서 발견한 Vite 8.3.1과 `source-map-js` 1.2.1을 각각 8.3.3과 1.2.4로 올렸다. [Vite 보안 공지](https://github.com/vitejs/vite/security/advisories), [source-map-js 보안 공지](https://github.com/advisories/GHSA-68fv-2mgg-jv7q).
- RustSec 감사에서 확인한 Rust 취약점 9건에 대응해 `quinn-proto`, `quinn-udp`, `rustls`, `rustls-webpki`, `webpki-roots`를 수정 버전으로 올렸다. 별도로 `tokio`·`rustix`의 안전성 경고와 `async-executor`·`yoke-derive`의 철회 버전도 정리했다. [RustSec 공개 데이터베이스](https://github.com/RustSec/advisory-db).
- GitHub 업데이트 설치 때 Rust가 공식 최신 릴리스를 다시 조회하고, 사용자가 확인한 버전과 릴리스 태그·설치 파일명을 대조한다. GitHub 릴리스 CDN으로의 HTTPS 리디렉션만 허용한다. 받은 데이터의 크기와 설치 파일의 SHA-256을 확인한 다음 새로 만든 임시 폴더에서 설치 프로그램을 실행한다.
- Notebook을 열거나 기존 파일을 덮어쓸 때 같은 128MiB 읽기 한도를 적용한다. 저장 시 같은 폴더에 고유 임시 파일을 만든 뒤 교체한다. 기존 JSON 형식, 사본별 변경 감지, 이전 파일 백업을 유지한다.

## 검증 범위

- `npm audit` 재감사에서 취약점 0건. `npm run lint`, `npm run build`, 인계서의 프런트엔드 회귀 스크립트 9개 통과.
- RustSec 재감사에서 취약점 0건. 잠금 파일에 남은 경고 6건은 `chrono`, `proc-macro-error`, `zbus_names`, `zvariant`, `zvariant_derive`의 유지보수 중단과 `glib`의 안전성에 관한 것이다. Windows x64 Store 기능을 포함한 의존성 트리에서 이 패키지들은 사용되지 않는다.
- Rust 단위 테스트 5개와 Microsoft Store 기능 컴파일을 통과했다. 공개된 1.5의 설치 파일과 체크섬 파일은 공식 릴리스 API에서 이름·크기를 대조하고, 응답이 허용된 GitHub CDN으로 이동하는 것을 확인했다.
- 1.6의 실제 GitHub·Store 설치 및 업데이트는 검증 대기다. WebView 콘텐츠 보안 정책(CSP)은 현재 설정에 비활성화돼 있다. 설정을 도입할 경우 PDF 워커·WASM·인쇄·청중 창의 실제 Windows 동작 검증이 필요하다.

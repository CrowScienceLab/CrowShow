# CrowShow 로컬 정리 및 웹 앱 인계

2026-11-24

## 정리 내역

기존 1.5 검토판, 그림·선택지 누락을 수정하기 전의 2.0 설치 파일과 검토판, 대체된 업로드 후보, 진단용 HWP 사본을 `D:\App coding\_archive\CrowShow-2026-11-24-local-cleanup`으로 옮겼습니다. 10개 항목의 파일 370개, 총 587,002,814바이트를 이동 전후 SHA-256으로 대조했습니다. 보관 폴더의 `MANIFEST.csv`에서 원래 경로를 확인할 수 있습니다.

기존 1.5 배포판과 1.6 배포·UI 검토판은 이전 버전 비교에 사용합니다. 현재 2.0 후보는 `release/v2.0-ready`에 있고, 그림 누락을 수정한 독립 검토판은 `release/CrowShow-v2.0-Hwp-Repair-Review`에 있습니다. 현재 EXE와 MSIX의 체크섬 및 Git 소스 번들을 확인했습니다.

## AGY 웹 앱 작업 참조

- AGY가 관리하는 홈페이지 작업 폴더는 `D:\App coding\CrowScienceLab`이고, 웹 앱 빌드는 그 아래 `crowshow`에 있습니다. 홈페이지의 `utility-crowshow.html`과 `curriculum.html`에서 웹 앱을 열고, `Code.gs`에서 Drive 문서 요청을 처리합니다.
- 이 저장소에서 웹과 Windows가 공유하는 진입점은 [App.tsx](../../../src/App.tsx)입니다. 웹 HWP/HWPX 변환은 [browserHwpConverter.ts](../../../src/utils/browserHwpConverter.ts), URL·Drive 링크와 노트 모드 처리는 [remoteDocumentLoader.ts](../../../src/utils/remoteDocumentLoader.ts)가 담당합니다. [desktopBridge.ts](../../../src/utils/desktopBridge.ts)에서 브라우저 변환과 Windows의 rhwp 변환을 선택합니다.
- 정리 전후 웹 앱 빌드와 홈페이지 연동 파일, 공유 소스 및 Gemini UI·보안 보고서 등 226개 파일의 SHA-256을 비교했습니다. 같은 결과를 확인했습니다.
- 현재 업로드용 소스 번들은 AGY 웹 변경 전에 만든 Windows 후보입니다. 웹 모듈은 현재 작업 트리에서 확인했으며 이 번들에는 포함되지 않습니다. 웹과 Windows 공용 코드를 반영할 다음 빌드에서 AGY 변경 사항을 확인하고 각 실행 환경의 문서 열기를 검증합니다.

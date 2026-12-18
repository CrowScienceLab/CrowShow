# CrowShow 1.6 업로드 준비

2026-11-20 기준. Windows PC판 1.6을 GitHub와 Microsoft Store에 올릴 수 있도록 로컬 패키지와 설명 자료를 준비했다. GitHub 업로드·태그 생성과 Partner Center 업로드·제출은 진행 전이다.

## GitHub

- 태그 이름은 `v1.6.0`이다. 발표 본문은 [1.6 릴리스 안내](../../RELEASE-v1.6.0.md)다. 변경 사항, 기존 주요 기능, 설치 방법과 파일 호환 범위를 한·영으로 정리했다.
- 업로드 대상은 `release/v1.6-github/CrowShow-v1.6-Setup-x64.exe`와 `release/v1.6-github/SHA256SUMS.txt`다. 설치 파일명과 체크섬 파일명은 기존 앱의 업데이트 경로에서 인식하는 형식을 유지한다.
- NSIS 설치 파일은 x64, 내부 버전 1.6.0, 식별자 `lab.crowscience.crowshow`, 9,865,459바이트다. 이전 공개 릴리스와 같은 미서명 배포 방식이다.
- SHA-256은 `bc04564f643d93bde413176ab73b35fd6400b411d8afc5bdcab58b5e50ac086a`다. 1.5 배포용 `release/SHA256SUMS.txt`는 보존했다.
- 게시할 때는 1.6 소스 커밋을 태그 대상으로 선택하고, 두 배포 파일을 같은 릴리스에 첨부한다.

## Microsoft Store

- 기존 제품 ID는 `9N2G0ST27LBW`다. 이 제품에서 1.6 업데이트를 준비한다. 기존 사용자 선택 기준은 무료, 대한민국, 심사 후 즉시 공개다.
- 업로드 파일은 `release/CrowShow-v1.6-Store-x64.msix`다. 패키지 이름 `170231F2.CrowShow`와 Publisher가 로컬 1.5 MSIX와 일치한다. 버전은 1.6.0.0, 아키텍처는 x64다. Store 기능과 식별자 `lab.crowscience.crowshow.store`를 사용한 별도 빌드다.
- MakeAppx 패키징과 매니페스트·PE 아키텍처·자산 확인을 통과했다. 패키지는 Microsoft Store 제출용 미서명 MSIX이며 10,554,142바이트다. SHA-256은 `c9847bbd853b3848e05b2b3541d1414c9523f3c3965122d2d44c9d95d309b0b8`이다.
- Microsoft Store 목록의 설명은 [한국어](../../../store/LISTING-ko-KR-v1.6.txt)와 [영어](../../../store/LISTING-en-US-v1.6.txt) 파일을 사용한다. 새 기능은 [한국어](../../../store/WHATSNEW-ko-KR-v1.6.txt)와 [영어](../../../store/WHATSNEW-en-US-v1.6.txt), 제출 옵션의 심사 참고는 [영문 심사 안내](../../../store/CERTIFICATION-NOTES-v1.6.txt)를 사용한다.
- 개인정보 처리방침은 [CrowShow 개인정보 처리방침](https://github.com/CrowScienceLab/CrowShow/blob/main/PRIVACY.md)을 사용한다. Store 검증은 1.6 패키지 등록·실제 업데이트와 Partner Center 심사 전이다.
- Store 목록용 이미지는 Store 빌드 실행 파일에서 공개용 데모 PDF로 촬영했다. 모두 1443×931 PNG이며 한·영 목록에 같은 이미지를 첨부할 수 있다. Windows App Certification Kit와 실제 MSIX 설치는 실행하지 않았다. [Microsoft 스크린샷 규격](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/screenshots-and-images)

| 화면 | 한국어 캡션 | English caption |
| --- | --- | --- |
| [PDF 작업 창](../../../store/screenshots/v1.6/01-pdf-workspace.png) | PDF 슬라이드, 썸네일, 발표·필기 도구 | PDF workspace with slide thumbnails and presentation tools |
| [필기 도구](../../../store/screenshots/v1.6/02-annotation-tools.png) | 펜 색상·두께와 필압·기울임 설정 | Pen color, thickness, pressure and tilt controls |
| [Notebook](../../../store/screenshots/v1.6/03-notebook-desk.png) | 노트 캡슐과 여섯 가지 데스크 배경 | Notebook toolbar and six desk backgrounds |
| [인쇄 미리보기](../../../store/screenshots/v1.6/04-print-preview.png) | 페이지 범위·용지·필기를 조절하는 인쇄 미리보기 | Print preview with page range, orientation and annotation options |

## 로컬 정리와 보존

- 프로젝트의 release·NSIS 빌드 폴더와 CrowShow PC 보관함에서 1.5 미만 실행 파일·설치 패키지와 배포 체크섬 40개, 남은 구형 패키징 폴더 2개를 Windows 휴지통으로 옮겼다. Codex 자동 테스트에서 생긴 Notebook 임시 폴더 8개도 옮겼다.
- 1.5·1.6 산출물, 과거 소스·작업 이력, 문서·노트 검증 샘플, Gemini 디자인 프리뷰 원본과 메타데이터를 보존했다. PC·모바일 분리 시점의 소스 기준 ZIP은 실행 파일이나 설치 패키지를 포함하지 않는 소스·문서 보존본이다.
- 구현·검증 근거는 [Gemini UI 보고서](../2026-11-19-ui-review/REPORT.md), [1.6 보안 검토](../2026-11-19-v1.6-security/REPORT.md)에 있다.

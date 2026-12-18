# CrowShow 2.0 배포 상태

2026-11-24

- GitHub에 [CrowShow 2.0](https://github.com/CrowScienceLab/CrowShow/releases/tag/v2.0.0)을 최신 정식 릴리스로 공개했습니다. `main`과 `v2.0.0`은 커밋 `05a4416e5defd8ea57f0165e1837cc7a48250ddb`를 가리킵니다. 설치 EXE와 체크섬 파일의 GitHub SHA-256이 로컬 파일과 일치했습니다.
- Microsoft Store 제품 `9N2G0ST27LBW`의 기존 제출 2 롤아웃을 사용자 승인으로 완료했습니다. 제출 3(`1152921505702487180`)에 x64 MSIX 2.0.0.0을 업로드했고, 패키지 상태 Validated와 한국어 업데이트 문안 저장을 확인한 뒤 인증 심사에 제출했습니다. Partner Center는 **인증 중**, 2/4단계이며 인증을 통과하면 자동으로 게시되도록 설정되어 있습니다. 가격과 가용성 설정은 변경하지 않았습니다.
- 두 패키지에서 추출한 Windows 앱에서 까마구 교사 아이콘 표시와 HWP 열기를 확인했습니다. 저장한 PDF는 그림과 선택지 누락을 수정한 검증본과 바이트 단위로 일치했습니다. 이 검증에서 Windows 설치는 수행하지 않았습니다.

## 패키지

현재 로컬 배포 자료는 `release/v2.0-toolbar-release`에 있습니다.

- `CrowShow-v2.0-Setup-x64.exe` SHA-256 `23df07ffe339206085edfe76bf80fc42a67dca07d0f3982bde2dfbe80cc30258`
- `CrowShow-v2.0-Store-x64.msix` SHA-256 `0d05ed642f1f6c3e219166187b588d04341fc5965b2dfa62df9413b6c285e0c4`

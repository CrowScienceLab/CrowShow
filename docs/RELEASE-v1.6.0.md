# CrowShow 1.6

CrowShow는 Windows에서 PDF 자료를 발표하고, 그 위에 필기하거나 별도의 Notebook에 풀이와 설명을 정리하는 앱입니다. PDF 열기·필기·발표는 오프라인에서 사용할 수 있습니다.

## 1.6에서 달라진 점

- 작은 시작 창에서 PDF를 열거나 PDF 없이 **노트 시작**을 선택합니다. 작업을 시작하면 창이 확대됩니다. 최근 PDF와 자동 저장된 독립 노트를 이어 열 수 있고, PDF·CrowShow 프로젝트·Notebook 파일을 끌어 놓을 수 있습니다.
- Notebook 캡슐 메뉴에서 노트·페이지, 용지 무늬·색, 이미지·링크, 한/두 페이지 보기, 파일·Drive·PDF 작업을 엽니다. 용지와 별도로 데스크 배경 6종을 선택합니다.
- 도구 아이콘 크기와 모양을 정리했습니다. 메뉴의 `Esc` 닫기, 링크 입력, 테마 색상, 슬라이드 드래그 표시를 개선했습니다.
- GitHub용 Windows 설치 마법사에서 바탕 화면 바로가기와 PDF ‘연결 프로그램’ 등록을 따로 선택할 수 있습니다. 바로가기에는 투명 모서리 아이콘을 사용합니다. PDF 기본 앱과 그 아이콘은 Windows의 현재 설정을 따릅니다.
- 의존성을 보안 패치 버전으로 올리고, GitHub 업데이트의 출처·버전·파일 크기·SHA-256 검증과 Notebook 파일 읽기·교체 처리를 보강했습니다.

## 주요 기능

- 전체화면 슬라이드쇼, 썸네일, 전환 효과와 소리, 타이머, 자동 재생, 발표자 메모, 별도 청중 창을 지원합니다. 한글·CJK 표시 리소스를 포함합니다.
- 펜·형광펜·텍스트·12종 도형, 선택·올가미, 객체·영역 지우기, 실행 취소·다시 실행을 지원합니다. 도형 크기와 회전을 조절하고 레이저 포인터와 화면 가리기를 활용할 수 있습니다.
- 여러 노트와 페이지를 관리하고 이미지를 추가하거나 PDF 페이지를 가져올 수 있습니다. 편집 원본은 `.crownotebook`이나 `.crowshow`로 저장하고, 공유하거나 인쇄할 때 PDF로 내보낼 수 있습니다. PC용 Google Drive 동기화 폴더 연결을 지원합니다.
- PDF 페이지를 삽입·복사·회전·삭제·재정렬하고, 인쇄 미리보기에서 범위·한 면에 넣을 장수·필기 포함 여부·용지 방향을 선택할 수 있습니다. 네 가지 테마와 상세 도움말을 제공합니다.

## 설치와 호환

- Windows 10 2004 이상 또는 Windows 11 x64와 Microsoft Edge WebView2 Runtime이 필요합니다.
- GitHub 설치 파일은 `CrowShow-v1.6-Setup-x64.exe`입니다. 미서명 파일이며 공개 릴리스의 `SHA256SUMS.txt`로 확인할 수 있습니다. Microsoft Store판은 Store에서 설치하고 업데이트합니다.
- 기존 `.crownotebook`과 `.crowshow` 저장 형식을 사용합니다. Notebook에서 내보낸 PDF는 페이지 이미지로 구성됩니다. 획과 객체를 다시 편집하려면 편집 원본을 보관하세요.

## English

CrowShow is a Windows app for presenting PDFs, annotating slides and writing in notebooks. Core document viewing, annotation and presentation features work offline. The interface is primarily in Korean.

- A compact launcher expands into the workspace when you open a PDF or start a standalone notebook. Resume recent PDFs and autosaved notebooks, or drop in a PDF, CrowShow project or notebook file.
- A floating Notebook toolbar brings pages, paper, images, links, files, PDF and Google Drive folder actions together. Six desk backgrounds are available independently of paper color and pattern.
- Version 1.6 refreshes tool icons and menu behavior, updates dependencies, and strengthens GitHub update checks and Notebook file handling. The GitHub installer offers separate options for a desktop shortcut and adding CrowShow to Open with for PDFs.
- Present with transitions, sound, controls for an audience window and a timer. Annotate with pens, highlighters, text and shapes, edit PDF pages, prepare handouts and keep editable notebooks.

[사용 방법](https://github.com/CrowScienceLab/CrowShow/blob/main/USER_GUIDE.md) · [개인정보 처리방침](https://github.com/CrowScienceLab/CrowShow/blob/main/PRIVACY.md) · [문의](https://github.com/CrowScienceLab/CrowShow/issues)

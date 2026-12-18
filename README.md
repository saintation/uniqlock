# UniQlock (Remake)

A modern desktop remake of the legendary [UNIQLOCK](https://www.uniqlo.com/hk/corp/media/projects/uniqlock/) widget, built with Tauri and web technologies. This app recreates the iconic time-synchronized dance videos and music that adapt to your local time (Day, Night, and Top of the Hour).

## Features
- **Accurate Time Sync**: Synchronizes seamlessly with your local clock.
- **Dynamic Media**: Plays different music and video sequences based on whether it is daytime (06:00 - 20:59) or nighttime (21:00 - 05:59).
- **Top of the Hour**: Special hour-mark sequences play exactly on the hour.
- **Background Downloads**: Downloads the 1.3GB high-quality media asset pack directly from the system tray menu.
- **Responsive Sizing**: Select between Small, Medium, or Large sizes dynamically from the tray menu while perfectly preserving the aspect ratio and font scaling.
- **Dynamic Colors**: Features an array of vibrant colors (including the classic UNIQLO Red) with flawlessly replicated wipe animations.
- **Idle Mode**: The widget gracefully hides itself (pausing background timers and playback) while you are active and smoothly appears after your configured idle time (default: 5 seconds).
- **Persistent Settings**: Your Volume, Size, Idle Time, and Always On preferences are automatically saved and restored across restarts.

## Tray Menu Options
Left-click the UniQlock icon in your system tray to toggle the widget on or off immediately, or right-click to access the following settings (active selections are marked with a checkmark):
- **Volume**: Adjust the playback volume (Mute, 25%, 50%, 75%, 100%).
- **Size**: Change the widget window size (Small, Medium, Large).
- **Idle Time**: Set how long the PC needs to be inactive before the widget appears (5 Seconds, 30 Seconds, 1 Minute, 5 Minutes).
- **Always On**: Check this option to keep the widget visible at all times, regardless of your keyboard/mouse activity.
- **Download Media Assets**: Triggers the background download of the required video and audio assets.
- **Quit**: Completely exit the application.

## How to Install & Use

### Option 1: Download the Release (Recommended)
1. Go to the [Releases](../../releases) page of this repository.
2. Download the latest installer for your operating system.
3. Install and run the application.
4. Right-click the system tray icon and click **Download Media Assets** to fetch the necessary video and audio files (approx. 1.3GB).
5. Enjoy the widget!

### Option 2: Build from Source
If you want to modify the code or build it yourself:
1. Clone this repository: `git clone https://github.com/saintation/uniqlock.git`
2. Ensure you have [Rust](https://rustup.rs/) and [Node.js](https://nodejs.org/) installed on your system.
3. Navigate to the `app` directory: `cd uniqlock/app`
4. Install dependencies: `npm install`
5. Run the app in development mode: `npm run tauri dev`
6. Build the app for release: `npm run tauri build`

## Acknowledgements 
Special thanks and full credit to the [megajerk/uniqlock](https://github.com/megajerk/uniqlock) repository. This project was heavily inspired by their incredible work preserving the original UNIQLOCK assets and logic. Their repository provided the foundational understanding and media archive necessary to bring this legendary widget back to the modern desktop.

## License
The source code for this remake project is released under the **[MIT License](./LICENSE)**.
However, all media assets (videos, music, fonts, and the UNIQLOCK concept) remain the property of UNIQLO and their respective copyright holders. This is a non-commercial tribute project and is not affiliated with or endorsed by UNIQLO.

---

# 유니클락 (리메이크)

Tauri와 최신 웹 기술로 다시 태어난 전설적인 바탕화면 위젯 [UNIQLOCK](https://www.uniqlo.com/hk/corp/media/projects/uniqlock/)의 현대판 리메이크입니다. 여러분의 로컬 시간에 맞춰 낮, 밤, 그리고 정각마다 변화하는 댄스 영상과 매력적인 시보 음악을 바탕화면에서 만나보세요.

## 주요 기능
- **정확한 시간 동기화**: 로컬 시계와 완벽하게 맞춰서 작동합니다.
- **다이내믹 미디어**: 시간대에 따라 낮(06:00 - 20:59)과 밤(21:00 - 05:59)에 어울리는 다른 음악과 영상이 재생됩니다.
- **정각 알림 (Top of the Hour)**: 매 시 정각마다 특별한 시보 영상이 재생됩니다.
- **백그라운드 미디어 다운로드**: 트레이 메뉴를 통해 1.3GB에 달하는 고화질 미디어 에셋 팩을 백그라운드에서 편리하게 다운로드할 수 있습니다.
- **반응형 크기 조절**: 트레이 메뉴에서 Small, Medium, Large 크기를 자유롭게 변경할 수 있으며, 비율과 폰트 크기가 완벽하게 자동 조정됩니다.
- **다이내믹 컬러 애니메이션**: 오리지널 유니클로 레드를 포함한 다채로운 색상 팔레트가 화면 전환 애니메이션과 함께 아름답게 교차됩니다.
- **자동 숨김 모드 (Idle Mode)**: PC를 사용하는 동안에는 위젯이 숨어 백그라운드 타이머와 재생을 완전히 멈추며, 설정한 대기 시간(기본 5초) 동안 입력이 없으면 바탕화면에 나타납니다.
- **설정 자동 저장**: 볼륨, 창 크기, 대기 시간, Always On 설정이 자동으로 저장되어 앱을 재시작해도 그대로 유지됩니다.

## 트레이 메뉴 사용법
시스템 트레이의 유니클락 아이콘을 **좌클릭**하면 위젯을 즉시 켜고 끌 수 있으며, **우클릭**하면 다음 메뉴들을 사용할 수 있습니다(현재 선택된 항목에는 체크 표시가 나타납니다):
- **Volume (볼륨)**: 재생 음량을 조절합니다 (음소거, 25%, 50%, 75%, 100%).
- **Size (크기)**: 위젯 창의 크기를 변경합니다 (Small, Medium, Large).
- **Idle Time (대기 시간)**: 마우스/키보드 입력이 멈춘 후 위젯이 나타나기까지의 대기 시간을 설정합니다 (5초, 30초, 1분, 5분).
- **Always On (항상 위젯 켜기)**: 이 항목을 체크하면 입력 상태와 관계없이 위젯을 항상 화면에 띄워둘 수 있습니다.
- **Download Media Assets (미디어 다운로드)**: 위젯 실행에 필요한 고화질 영상/오디오 에셋을 백그라운드에서 다운로드합니다.
- **Quit (종료)**: 애플리케이션을 완전히 종료합니다.

## 설치 및 사용 방법

### 방법 1: 릴리즈 버전 다운로드 (일반 사용자 권장)
1. 이 저장소의 [Releases](../../releases) 페이지로 이동합니다.
2. 사용 중인 운영체제에 맞는 최신 설치 파일을 다운로드하여 설치합니다.
3. 앱을 실행한 후, 우측 하단 시스템 트레이 아이콘을 우클릭하고 **Download Media Assets**를 클릭하여 필요한 영상과 음악 파일(약 1.3GB)을 다운로드합니다.
4. 다운로드가 완료되면 위젯을 자유롭게 사용하실 수 있습니다!

### 방법 2: 소스 코드 직접 빌드하기
코드를 수정하거나 직접 빌드하고 싶으신 경우 다음 절차를 따릅니다:
1. 저장소 클론: `git clone https://github.com/saintation/uniqlock.git`
2. PC에 [Rust](https://rustup.rs/)와 [Node.js](https://nodejs.org/)가 설치되어 있는지 확인합니다.
3. `app` 디렉토리로 이동: `cd uniqlock/app`
4. 패키지 설치: `npm install`
5. 개발 모드로 실행: `npm run tauri dev`
6. 릴리즈 빌드: `npm run tauri build`

## 감사의 글
이 프로젝트는 [megajerk/uniqlock](https://github.com/megajerk/uniqlock) 저장소의 훌륭한 작업물에서 큰 영감을 받아 제작되었습니다. 오리지널 유니클락의 방대한 미디어 에셋을 보존하고 복원해주신 그들의 헌신적인 노력이 없었다면 이 프로젝트는 불가능했을 것입니다. 유니클락을 현대 데스크톱으로 다시 불러올 수 있게 큰 도움을 준 megajerk 님께 깊은 감사를 전합니다.

## 라이선스
이 리메이크 프로젝트가 작성한 **소스 코드**는 **[MIT 라이선스](./LICENSE)**를 따릅니다.
단, 모든 미디어 에셋(영상, 오디오, 폰트) 및 UNIQLOCK의 원본 콘셉트에 대한 저작권은 UNIQLO 및 원저작권자에게 있습니다. 본 프로젝트는 어떠한 상업적 목적도 없는 비영리 팬 메이드(Tribute) 프로젝트이며, UNIQLO와 공식적인 관련이 없습니다.

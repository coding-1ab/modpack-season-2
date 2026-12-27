# 코딩랩 모드팩 시즌 2

**한국어** · [English](README_EN.md)

코딩랩 공식 마인크래프트 1.21.1 모드팩 서버의 모노리포입니다.

[설치와 초기 설정](#josh로-모드팩-작업하기) · [푸시](#작업-브랜치와-푸시-방법) · [빌드](#빌드-방법) · [개별 모드 작업](#개별-모드-작업) · [커밋 이동](#로컬-브랜치-간-커밋-이동)

## Josh로 모드팩 작업하기

코딩랩 모드팩은 여러 모드의 소스와 커밋 이력을 한 저장소에서 관리합니다.
[Josh](https://github.com/josh-project/josh)를 사용하면 모드팩 전체를 함께 빌드하면서도
필요할 때는 모드 하나만 원래 디렉터리 구조와 이력으로 꺼내 작업할 수 있습니다.

### 1. Josh 설치

**Josh 설치와 저장소의 Rust 스크립트 실행에는 [Rust 툴체인](https://rustup.rs/)이 필요합니다.**
Cargo로 Josh CLI를 설치하면 `josh`와 `josh-filter` 명령을 사용할 수 있습니다.

```sh
cargo install josh-cli --locked --git https://github.com/josh-project/josh.git
```

### 2. 모드팩 저장소 복제

```sh
JOSH_EXPERIMENTAL_FEATURES=1 josh clone https://github.com/coding-1ab/modpack-season-2.git -b josh-test :+filters/buildscript modpack-season-2
cd modpack-season-2
```

### 3. 스크립트로 원격 저장소와 브랜치 설정

복제한 모드팩 루트에서 [add_remotes.rs](add_remotes.rs)를 컴파일하고 실행합니다.
스크립트는 `raw`와 각 `mod-<이름>` 원격에서 이력을 가져온 뒤 로컬에 없는 브랜치를 만듭니다.
원본 저장소도 `upstream-<이름>`으로 등록합니다. 예를 들어 Create의 원본 이력을 가져오려면
`git fetch upstream-Create`를 실행하세요. 로컬 `Create` 브랜치는 계속 `mod-Create`를 추적합니다.

```sh
rustc add_remotes.rs
./add_remotes
```

`./add_remotes --ssh`를 실행하면 `raw`, `mod-*`, `upstream-*` 원격의 GitHub와 GitLab 주소에
SSH를 사용합니다. 나중에 옵션 없이 다시 실행하면
HTTPS로 돌아갑니다. 별도로 지정한 푸시 주소는 유지됩니다.

설정이 끝나면 다음 명령으로 확인합니다.

```sh
git remote -v
git branch -vv --list josh-test nofilter Create
```

`nofilter` 옆에 `[raw/josh-test]`, `Create` 옆에 `[mod-Create/mc1.21.1/dev]`가 표시되면
`git switch Create`로 바로 모드 작업을 시작할 수 있습니다. 모드팩을 빌드하려면
`josh-test`에 그대로 머무세요.

> [!IMPORTANT]
> 스크립트는 이 저장소의 모든 워크트리에 적용되는 `push.default`를 `upstream`으로 설정합니다.
> `nofilter`와 개별 모드 브랜치에서는 `git push`를 사용합니다.
> **`josh-test`에서는 반드시 `JOSH_EXPERIMENTAL_FEATURES=1 josh push`를 사용하세요.**

#### 설정을 다시 실행할 때

- 스크립트는 `raw`에서 이력을 가져온 뒤 `nofilter`가 없으면 `raw/josh-test`에서 만듭니다.
  기존 `nofilter`도 매번 `raw/josh-test`를 추적하도록 설정합니다.
- `add_remotes.rs` 자체가 바뀌었다면 먼저 `rustc add_remotes.rs`로 다시 컴파일합니다.
- 스크립트는 모드별 원격에서 지정한 브랜치를 가져오고, 로컬에 없는 모드 브랜치만
  **현재 로컬 `nofilter`의 이력**에서 추출합니다. 예를 들어 Create에는 `:/mods/Create` 필터를 적용합니다.
  새 모드가 원격에만 있다면 먼저 `nofilter`에서 `git pull --ff-only`로 가져온 뒤
  `josh-test`로 돌아와 스크립트를 실행하세요.
- 기존 브랜치의 커밋과 현재 작업 디렉터리는 유지됩니다. 모드별 추적 대상은 `upstreams`에 맞춰
  갱신하며, 별도로 설정한 `branch.<이름>.pushRemote`나 `remote.pushDefault`는 푸시 시 우선합니다.
  Josh의 `origin`은 그대로 두며, 등록하려는 원격 이름이 다른 저장소를 가리키면 중단합니다.

#### 모드별 저장소 기록 방법

[upstreams](upstreams)는 Git 설정 파일 형식을 사용합니다. 각 섹션의 이름은 `mods/` 아래의 디렉터리 이름입니다.

```ini
[mod "create-new-age"]
    url = https://github.com/coding-1ab/create-new-age.git
    branch = 1.21.1-network
    upstream = https://gitlab.com/antarcticgardens/create-new-age.git
    upstream-branch = 1.21.1
```

`url`과 `branch`는 변경 사항을 푸시할 저장소와 브랜치를 지정합니다. 원본 저장소 주소는
`upstream`에, 원본 브랜치는 `upstream-branch`에 적습니다. 생략하면 각각 `url`과 `branch` 값을 사용합니다.
`ignore-upstream = true`로 설정하면 원본 저장소의 업데이트 확인을 건너뜁니다. 원격 저장소는 그대로 등록됩니다.
오버레이 해시 검사는 로컬 파일을 `nofilter`와 비교하므로 모든 모드를 대상으로 합니다.

### Josh 복제 명령과 필터의 동작

| 인자 | 역할 |
| --- | --- |
| `JOSH_EXPERIMENTAL_FEATURES=1` | 해당 명령에서 Josh의 실험 기능을 활성화합니다. |
| `josh clone <URL>` | 지정한 저장소를 복제하고 원격 저장소를 `origin`으로 등록합니다. |
| `-b josh-test` | 원격 저장소의 `josh-test` 브랜치를 선택합니다. |
| `:+filters/buildscript` | 원격 저장소의 [filters/buildscript.josh](filters/buildscript.josh)에 정의된 필터를 적용합니다. 이 파일을 미리 내려받을 필요는 없습니다. |
| `modpack-season-2` | 로컬에 만들 디렉터리 이름입니다. |

#### 필터란 무엇인가요?

Josh의 **필터**는 원본 커밋 이력을 어떻게 변환할지 지정하는 규칙입니다.
Josh는 원본 이력을 그대로 두고 각 커밋에 필터를 적용해 새로운 이력을 만듭니다.
필터가 수정한 커밋은 그 해시가 (당연히) 변하겠지만, 그 필터의 역을 적용하면 원래 해시로 돌아갑니다.

예를 들어 Create 저장소에 `:prefix=mods/Create`를 적용하면 Josh는 모든 커밋을 수정해서 파일들이 전부
`mods/Create/` 아래에 오도록 이력을 재구성합니다. 파일 내용은 그대로인데도
처음부터 `mods/Create/`에서 개발한 것처럼 이력이 이어지고 커밋 해시도 달라집니다.
이렇게 경로만 옮긴 이력에 `:/mods/Create`를 적용하면 다시 프로젝트 루트를 맨 위로 올려 원본 트리와 같은 해시를 복원합니다.

이 저장소에서는 모드팩 전용 빌드 스크립트를 **오버레이**로 관리합니다. 오버레이는 `overlay/mods`에 배치된 파일을 `mods`로 옮겨 덮어 씌우는 것을 말합니다.
Josh는 한 파일을 두 경로에 동시에 배치할 수 없어 `:+filters/buildscript` 필터는 결과 트리에서 `overlay/mods/` 디렉터리를 보이지 않도록 제외합니다. 이 폴더의 내용을 보기 위해선 `nofilter` 브랜치로 전환해야 합니다.

| 필터를 적용한 작업 디렉터리 | 원본 저장소에서 대응하는 파일 |
| --- | --- |
| `mods/sable/neoforge/build.gradle` | `overlay/mods/sable/neoforge/build.gradle` |
| `mods/sable/neoforge/src/…` | `mods/sable/neoforge/src/…` |

오버레이가 덮어씌운 파일에 대한 커밋은 저장소에 다시 푸시하면서 오버레이 파일만 수정하도록 변환됩니다. 예를 들어 위의 `build.gradle`을 수정하고 `josh push`를 실행하면 Josh가 변경 사항을
원본 저장소의 오버레이 경로에 반영합니다. 모드 자체의 빌드 스크립트는 그대로 남아
나중에 업스트림에 다시 기여하기 쉽습니다.

## 작업 브랜치와 푸시 방법

| 로컬 브랜치 | 원격 | 대상 브랜치 | 용도 |
| --- | --- | --- | --- |
| `josh-test` | `origin` (Josh) | `josh-test` | 필터를 적용한 모드팩 개발 |
| `nofilter` | `raw` (Git) | `josh-test` | 원본 확인과 새 오버레이 추가 |
| `Create` | `mod-Create` (Git) | `mc1.21.1/dev` | Create 단독 개발 |

### `nofilter`에서 작업하고 기여하기

```sh
git switch nofilter
git pull --ff-only
# 원본이나 오버레이를 수정하고 커밋한 뒤 실행합니다.
git push
```

예를 들어 `nofilter`가 `raw/josh-test`를 추적하면 `git push`의 대상은
`git push raw nofilter:josh-test`와 같습니다. `git branch -vv`로 실제 추적 대상을 확인하세요.

`git pull --ff-only`가 실패하면 `git log --oneline --left-right 'HEAD...@{u}'`로
양쪽에만 있는 커밋을 확인한 뒤 병합 방법을 결정하세요.

### `josh-test`에서 작업하고 기여하기

> [!WARNING]
> **`josh push`를 실행할 때 반드시 `JOSH_EXPERIMENTAL_FEATURES=1`을 지정하세요.**
> 모드팩의 빌드 스크립트 필터는 Josh의 실험 기능을 사용합니다. 이 환경 변수를 생략하면
> Josh CLI 버그로 인해 오류 메시지 없이 커밋이 잘못 변환될 수 있습니다.
> 복제 명령 앞에 지정한 환경 변수는 그 명령에만 적용됩니다.

작업을 시작할 때 Josh로 최신 변경 사항을 가져오고, 수정 사항을 커밋한 뒤 Josh로 푸시합니다.

```sh
git switch josh-test
JOSH_EXPERIMENTAL_FEATURES=1 josh changes pull -R josh-test
# 파일을 수정하고 git add로 스테이징합니다.
git commit -m "모드팩 빌드 설정 수정"
JOSH_EXPERIMENTAL_FEATURES=1 josh push
```

## 빌드 방법

이 레포의 모드들을 빌드하기 위해선 아래 준비물들이 필요합니다:

1. Java 25 (Gradle 데몬 실행용)
2. Java 21 (마인크래프트 실행용)
3. 16GB+ 메모리

모드팩을 빌드할 때는 `git switch josh-test`로 필터를 적용한 브랜치로 돌아옵니다.

Gradle 데몬에는 Java 25가 필요합니다. Gradle 데몬을 실행하기 전 먼저 `JAVA_HOME`을 JDK 25 설치 경로로 지정해야 합니다.

### 클라이언트 실행
변경 사항을 만든 이후 클라이언트를 실행하려면 아래 명령을 사용합니다:

```sh
# 로그인 없이 실행
./gradlew runClient

# 로그인 후 실행
./gradlew runClientAuth
```

병렬 실행이 기본으로 활성화되어 있습니다. 메모리가 부족하면 `gradle.properties`에서 병렬 실행을 임시로 끌 수 있습니다.

## 개별 모드 작업

### 모노리포와 개별 모드 사이 전환하기

설정 스크립트가 만든 브랜치로 전환하면 모드 자체의 빌드 스크립트와 커밋 이력을 사용할 수 있습니다.

```sh
git switch Create     # Create 단독 개발
git switch josh-test  # 모드팩으로 복귀
```

모드 브랜치가 없다면 모드팩 루트에서 [설정 스크립트](#3-스크립트로-원격-저장소와-브랜치-설정)를 다시 실행하세요.
이미 있는 브랜치 사이에서 변경 사항을 옮기려면 [로컬 브랜치 간 커밋 이동](#로컬-브랜치-간-커밋-이동)을 참고하세요.

### Create 저장소에 기여하기

Create 브랜치에서는 일반 Git 명령으로 코딩랩의 Create 저장소와 커밋을 주고받습니다.

```sh
git switch Create
git pull --ff-only
# Create를 수정하고 커밋한 뒤 실행합니다.
git push  # mod-Create의 mc1.21.1/dev 브랜치로 푸시
```

`mod-Create`에 푸시한 커밋은 모드팩에 자동으로 반영되지 않습니다.
모드팩에도 반영하려면 아래의 Create → nofilter → josh-test 순서로 진행합니다.

### 원본 저장소의 업데이트 확인

`add_remotes`로 `upstream-*` 원격 저장소를 설정한 뒤 모드팩 루트에서 다음 명령을 실행합니다.

```sh
rustc check_update.rs
./check_update
```

모드 하나만 확인하려면 `./check_update Create`처럼 `upstreams`에 적힌 모드 이름을 대소문자까지
그대로 지정하세요. 직접 지정한 모드는 이번 실행에 한해 `ignore-upstream = true`여도 확인합니다.

스크립트는 확인 대상 모드마다 원본 브랜치의 이력을 가져오고, `josh-filter`로 로컬 `nofilter`에서
해당 모드의 이력을 추출합니다. 두 이력을 비교해 원본에만 있는 커밋을 출력합니다.
이미 포크에 반영한 커밋도 `nofilter`에 가져오기 전까지는 목록에 표시됩니다.
현재 작업 디렉터리와 로컬 브랜치는 그대로 유지됩니다.

### 모드 하나만 별도 디렉터리에 복제하기

모노리포를 받지 않고 AppleSkin만 작업하려면 처음부터 디렉터리 필터를 지정할 수 있습니다.

```sh
josh clone https://github.com/coding-1ab/modpack-season-2.git -b josh-test :/mods/AppleSkin ./AppleSkin
cd AppleSkin
josh changes pull -R josh-test
# 파일을 수정한 뒤 변경 사항을 확인하고 커밋합니다.
git add -p
git commit -m "AppleSkin 수정"
josh push
```

이 경우 원격은 모드팩 저장소이고 필터는 `:/mods/AppleSkin`입니다.
위에서 Create 저장소에 직접 푸시한 경우와 대상이 다릅니다.

## 로컬 브랜치 간 커밋 이동

GitHub에 푸시하지 않고도 세 브랜치 사이에서 변경 사항을 주고받을 수 있습니다.
예를 들어 Create에서 수정한 코드를 모드팩에서 테스트하려면 **Create → nofilter → josh-test**
순서로 진행합니다.

먼저 `git status`로 작업 디렉터리가 깨끗한지 확인합니다.
`FILTERED_HEAD`는 다음 `josh-filter` 실행 때 바뀔 수 있으므로 필터 실행에 성공한 직후
결과를 확인하고 병합하거나 리베이스합니다. 해시 검사와 diff 생성 스크립트도 내부에서
`josh-filter`를 실행하므로 두 명령 사이에 실행하지 마세요.

### josh-test → nofilter

모드팩에서 만든 커밋을 원본 경로로 되돌려 반영합니다.

```sh
git switch josh-test
JOSH_EXPERIMENTAL_FEATURES=1 josh-filter --reverse --update HEAD :+filters/buildscript nofilter
git log -1 --stat nofilter
```

정방향에서는 `nofilter`가 입력이고 `--update HEAD`로 지정한 `HEAD`가 출력입니다.
`--reverse`를 사용하면 Josh가 출력 쪽인 현재 `josh-test`의 변경 사항을 읽고
`:+filters/buildscript`의 경로 대응에 따라 **입력 쪽인 `nofilter` 브랜치를 갱신합니다.**
예를 들어 기존 오버레이를 수정했다면 `git log`에 `overlay/mods/` 아래의 파일이 표시됩니다.

### nofilter → josh-test

원본 소스를 변경했거나 `overlay/mods/`에 새 빌드 스크립트를 추가하고 커밋했다면
모드팩 브랜치에서 필터를 다시 적용합니다.

```sh
git switch josh-test
JOSH_EXPERIMENTAL_FEATURES=1 josh-filter :+filters/buildscript nofilter
git rebase FILTERED_HEAD
```

위의 Josh 명령은 필터링한 결과를 `FILTERED_HEAD`에 기록합니다.
`git rebase`는 그 결과 위에 현재 `josh-test`에만 있던 커밋을 다시 적용합니다.

### Create → nofilter

Create에서 만든 커밋을 모노리포에 반영할 때는 파일 경로 앞에 `mods/Create/`를 붙인 뒤
원본 브랜치에 병합합니다.

```sh
git switch nofilter
josh-filter :prefix=mods/Create Create
git merge FILTERED_HEAD
```

### nofilter → Create

원본 브랜치의 `mods/Create/`에서 직접 수정한 내용을 Create 브랜치로 가져옵니다.
처음 꺼낼 때와 같은 필터를 적용하고, 결과 위에 Create 브랜치의 로컬 커밋을 다시 적용합니다.

```sh
git switch Create
josh-filter :/mods/Create nofilter
git rebase FILTERED_HEAD
```

# 오버레이 파일 작성시 참고 사항

## 원본 파일 내용에서 크게 벗어나지 말아야 하는 이유
`overlay/mods`에 작성하는 모든 오버레이 파일들은 가능하면 원본 파일과 비슷해야 합니다. 그래야 나중에 리뷰하기 편합니다.
단순히 버전 숫자만 바꾸거나 종속성 선언문을 바꾸는 것은 비교하기 쉬워서 괜찮지만,
예를 들어 빌드스크립트가 사용하는 플러그인을 변경한다거나 indent 문자 및 개수를 바꾸는 것은 지양합니다.

## 오버레이 리뷰 방법
오버레이를 원본 파일과 리뷰하기 편하게 만들기 위해 generate_diffs.rs 스크립트를 만들어 두었습니다. `rustc generate_diffs.rs`를 실행한 이후 아래와 같이 사용할  수 있습니다:
```sh
# ./generate_diffs [--local] [path]
./generate_diffs # diffs 폴더에 커밋된 모든 오버레이 파일 내용과 원본을 비교한 diff 파일을 생성함.
./generate_diffs ./mods/AppleSkin # ./mods/AppleSkin에 적용된 오버레이와 원본을 비교하고 diff 파일을 생성함. 이때 파일 내용은 위와 똑같이 커밋된 것을 사용함.
./generate_diffs --local # diffs 폴더에 있는 로컬 파일 내용과 원본을 비교한 diff 파일을 생성함.
./generate_diffs --local ./mods/Create # ./mods/Create에 적용된 오버레이와 원본 파일을 비교함. 이때 파일 내용은 로컬 파일에서 가져옴.
```

## 작업 시 주의사항

### 새 오버레이가 보이지 않는 경우

처음 오버레이를 추가할 때는 `nofilter`에서 `overlay/mods/` 아래에 파일을 만들고 커밋합니다.
원본과 내용이 완전히 같으면 필터 적용 전후에 보이는 내용이 같아 Josh가 변경을 감지하지 못할 수 있습니다.
모드팩에 필요한 설정이나 오버레이의 용도를 설명하는 주석을 추가한 뒤 필터를 다시 적용하세요.

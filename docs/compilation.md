# Rust 컴파일/실행 파이프라인

`cargo run` 한 번을 눌렀을 때 내부적으로 어떤 단계를 거치는지, 그리고 그 과정에서 Rust
특유의 성질(소유권 검사, 제네릭 단형화, 매크로 확장)이 정확히 어느 시점에 개입하는지 정리한
문서입니다.

## 1. 큰 그림: cargo와 rustc의 역할 분담

- **cargo**: 프로젝트/의존성 관리자. 어떤 크레이트를 어떤 순서로, 어떤 플래그로 컴파일할지
  결정하고 `rustc`를 호출하는 오케스트레이터.
- **rustc**: 실제 컴파일러. 소스 코드 하나(크레이트)를 기계어로 바꾸는 진짜 작업 담당.

이 프로젝트에서 `cargo build --verbose`로 확인한 실제 호출 내용:

```
Running `rustc.exe --crate-name rust_study --edition=2024 src\main.rs
  --crate-type bin --emit=dep-info,link
  -C debuginfo=2
  --out-dir target\debug\deps
  -C incremental=target\debug\incremental
  -L dependency=target\debug\deps`
```

즉 `cargo build`는 결국 `rustc`를 이런 식으로 호출하는 wrapper입니다. `--edition=2024`는
[Cargo.toml](../Cargo.toml)의 `edition` 값에서, `-C debuginfo=2`는 기본이 dev 프로필이라
디버그 심볼을 포함하라는 뜻에서 온 옵션입니다 ([main.rs](../src/main.rs) 옆에 생겼던
`.pdb` 파일이 바로 이 옵션의 결과물이었습니다).

## 2. rustc 내부 파이프라인

한 크레이트가 컴파일될 때 거치는 단계를 순서대로:

```
소스 코드(.rs)
    │
    ▼
① 렉싱/파싱          텍스트 → 토큰 → AST(추상 구문 트리)
    │
    ▼
② 매크로 확장         macro_rules!, #[derive], 속성 매크로 등을 展開해서 AST에 삽입
    │
    ▼
③ 이름 해석 → HIR    변수/타입/함수 이름을 실제 정의에 연결 (High-level IR)
    │
    ▼
④ 타입 검사           모든 표현식의 타입을 추론하고 확정 (타입 에러가 나면 여기서 중단)
    │
    ▼
⑤ MIR 생성 + 빌림 검사  Mid-level IR로 낮춘 뒤, 소유권/빌림/라이프타임 규칙 검사
    │                  (컴파일 타임 메모리 안전성 검증의 핵심 단계)
    ▼
⑥ 단형화(Monomorphization)  제네릭 함수를 실제 사용된 타입별로 구체 코드로 복제
    │
    ▼
⑦ 코드 생성 (Codegen)  MIR → LLVM IR로 변환, LLVM에 최적화/기계어 생성 위임
    │
    ▼
⑧ 링킹                object 파일 + 의존 라이브러리를 링커(link.exe 등)로 묶어 최종 실행파일 생성
```

각 단계에서 Rust의 대표적인 특징이 실제로 "작동"하는 지점이 다릅니다.

## 3. 단계별 Rust의 특징

### ② 매크로 확장 — 타입 검사보다 먼저 일어남

매크로는 **값이 아니라 문법(토큰)을 다루는 컴파일 타임 코드 생성기**입니다. 그래서 타입
검사(④)보다 앞선 ②단계에서 이미 실제 코드로 펼쳐집니다. 즉 `println!("{}", x)`가 실행될
때가 아니라, **컴파일이 시작되자마자** `std::io::_print(format_args!(...))` 같은 일반
함수 호출 코드로 치환되고, 그 다음에야 타입 검사가 진행됩니다.

- **선언적 매크로 (`macro_rules!`)**: 패턴 매칭으로 토큰을 치환. 예:

  ```rust
  macro_rules! square {
      ($x:expr) => { $x * $x };
  }
  let a = square!(5);   // 컴파일 시점에 5 * 5 로 치환됨
  ```

- **절차적 매크로 (procedural macro)**: `#[derive(Debug)]`, `#[tokio::main]`처럼 별도로
  컴파일된 "매크로 전용 크레이트"가 컴파일러 안에서 플러그인처럼 실행되어 AST를 직접 조작.
  derive 매크로는 struct/enum 정의를 읽어서 `impl` 블록을 자동 생성합니다.

  ```rust
  #[derive(Debug)]           // 컴파일 시점에 impl Debug for Point {...} 코드가 생성됨
  struct Point { x: i32, y: i32 }
  ```

매크로가 값이 아닌 문법을 다룬다는 점 때문에, 매크로 확장 결과에 문법 오류가 있으면
"매크로가 생성한 코드"를 가리키는 다소 낯선 에러 메시지가 나오기도 합니다. 실제로 어떤
코드로 펼쳐지는지 보려면 `cargo install cargo-expand` 후 `cargo expand`로 확인 가능합니다.

### ⑤ 빌림 검사 — Rust가 GC 없이 메모리 안전한 이유

가비지 컬렉터도, 수동 free()도 없이 메모리 안전성을 보장하는 핵심이 바로 이 단계입니다.
MIR 레벨에서 모든 값의 소유자가 누구인지, 참조(`&`/`&mut`)의 생존 범위가 실제 값보다 길지
않은지를 정적으로 추적합니다. 여기서 규칙을 어기면 **런타임이 아니라 컴파일이 실패**합니다.

```rust
let s = String::from("hi");
let r = &s;
drop(s);        // s를 여기서 소유권 이동(사실상 해제)
println!("{}", r);   // 컴파일 에러: r이 가리키는 값이 이미 없어짐
```

이 검사가 통과된 코드는 런타임에 널 포인터 역참조, use-after-free, 데이터 레이스가
발생하지 않는다는 게 컴파일러 차원에서 증명된 것이라, 런타임 오버헤드가 전혀 없습니다
("zero-cost" — 비용은 전부 컴파일 타임에 지불됨).

### ⑥ 단형화 — 제네릭이 런타임 비용 없는 이유

Java/C#의 제네릭은 보통 타입 소거(type erasure)를 쓰지만, Rust는 제네릭 함수/타입이
**실제로 사용된 구체 타입 하나하나마다 별도의 기계어 코드**를 생성합니다.

```rust
fn identity<T>(x: T) -> T { x }

identity(5);       // 컴파일러가 identity::<i32> 버전을 생성
identity("hi");     // identity::<&str> 버전을 별도로 생성
```

장점은 런타임 타입 체크나 박싱 없이 일반 함수만큼 빠르다는 것(정적 디스패치). 단점은
사용된 타입 조합이 많을수록 바이너리 크기가 커지고 컴파일 시간이 늘어난다는 것 — 이게
Rust 컴파일이 느리다고 느껴지는 주된 원인 중 하나입니다.

### ⑦ 코드 생성 — LLVM에 위임

rustc는 스스로 기계어를 만들지 않고 LLVM IR로 변환한 뒤 최적화·기계어 생성을 LLVM에
맡깁니다. 이 프로젝트의 툴체인 기준:

```
$ rustc --version --verbose
rustc 1.97.1
host: x86_64-pc-windows-msvc
LLVM version: 22.1.6
```

Clang, Swift 등 다른 LLVM 기반 언어와 같은 최적화 인프라를 공유하는 셈입니다.

### ⑧ 링킹 — Windows에서 MSVC 링커가 필요한 이유

`x86_64-pc-windows-msvc` 타깃은 자체 링커가 없고 Visual Studio의 `link.exe`를 호출합니다
(이 환경에서는 VS2022 Community의 빌드 도구를 사용). 반대로 `x86_64-pc-windows-gnu`
타깃을 쓰면 MinGW 링커를 쓰기 때문에 Visual Studio 없이도 빌드가 가능합니다.

## 4. dev vs release 프로필의 차이

같은 파이프라인을 타지만 ⑦단계의 최적화 수준과 ⑤단계 이후 삽입되는 검사가 다릅니다.

| | `cargo build` (dev) | `cargo build --release` |
|---|---|---|
| 최적화 | 없음 (`-C opt-level=0`) | 최대 (`-C opt-level=3`) |
| 디버그 심볼 | 포함 (`.pdb` 생성) | 기본 제외 |
| 정수 오버플로우 | panic | wrapping (조용히 넘어감) |
| 빌드 속도 | 빠름 | 느림 |
| 실행 속도 | 느림 | 빠름 |

## 5. cargo가 여러 rustc 호출을 관리하는 방식

의존성이 있는 프로젝트라면 cargo는 의존성 그래프를 위상 정렬해서 **크레이트마다 별도의
rustc 프로세스**를 실행하고, 변경되지 않은 크레이트는 `target/debug/incremental`의
캐시를 이용해 재컴파일을 건너뜁니다. 이 프로젝트는 의존성이 없는 단일 바이너리 크레이트라
`rustc` 호출이 한 번뿐이지만, 의존성이 늘어나면 `cargo build -v`로 각 크레이트별 rustc
호출이 순서대로 찍히는 걸 볼 수 있습니다.

## 참고

- rustc 가이드 (컴파일러 내부 구조): https://rustc-dev-guide.rust-lang.org/
- The Book, 부록 매크로: https://doc.rust-lang.org/book/ch20-05-macros.html
- 매크로 확장 결과 확인 도구: https://github.com/dtolnay/cargo-expand

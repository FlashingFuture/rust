# Rust 포맷팅 & 린팅 (rustfmt / clippy)

Rust 툴체인은 코드 "스타일"을 잡아주는 `rustfmt`와 코드 "품질/관용구"를 잡아주는
`clippy`, 두 가지 정적 도구를 공식 제공합니다. 역할이 다르므로 함께 쓰는 것이 표준입니다.

- **rustfmt**: 들여쓰기·공백·줄바꿈처럼 "보기의 문제" 담당 (컴파일 여부와 무관)
- **clippy**: 컴파일은 되지만 더 관용적이거나 안전하거나 효율적인 대안이 있는 코드를 지적

# 1. rustfmt (Rust 코드 포맷터)

## 개요

`rustfmt`는 Rust 공식 코드 포맷터입니다. 들여쓰기, 공백, 줄바꿈, 괄호 위치 등 코드 스타일을
커뮤니티 표준에 맞춰 자동으로 정리해줍니다. JS의 Prettier, Go의 `gofmt`와 같은 역할입니다.

Rust 생태계는 스타일 논쟁을 없애기 위해 거의 모든 프로젝트가 rustfmt 기본 설정을 그대로
사용하는 것이 관례입니다.

`cargo fmt`는 이 `rustfmt`를 프로젝트 단위로 호출해주는 cargo의 서브커맨드입니다.

## 설치 확인

`rustup`으로 Rust를 설치하면 기본 포함되는 경우가 많지만, 없다면 아래로 추가:

```
rustup component add rustfmt
```

설치 여부 확인:

```
rustup component list --installed
```

## 명령어

| 명령어 | 설명 |
|---|---|
| `cargo fmt` | 프로젝트의 `.rs` 파일을 실제로 덮어써서 포맷 적용 |
| `cargo fmt -- --check` | 포맷이 필요한 부분을 diff로 보여주기만 하고 파일은 수정하지 않음 (CI/커밋 전 검증용) |
| `rustfmt src/main.rs` | 특정 파일 하나만 직접 포맷 (cargo 프로젝트가 아니어도 사용 가능) |

`--check`는 종료 코드로도 결과를 알려줍니다: 포맷이 이미 맞으면 `0`, 안 맞으면 `1`.
CI 파이프라인에서 "포맷 안 된 코드가 들어오면 빌드 실패" 같은 게이트로 흔히 씁니다.

## 실습: Before / After

일부러 스타일을 어긋나게 작성한 [main.rs](../src/main.rs):

```rust
fn main()
{
        let   x=5;
    let y = 10;
        if x<y {
    println!("x is smaller");
        }
   let v = vec![1,2,3,
       4,5];
    println!("{:?}",v);
}
```

`cargo fmt -- --check` 실행 결과 (exit code 1, diff 출력):

```diff
-fn main()
-{
-        let   x=5;
+fn main() {
+    let x = 5;
     let y = 10;
-        if x<y {
-    println!("x is smaller");
-        }
-   let v = vec![1,2,3,
-       4,5];
-    println!("{:?}",v);
+    if x < y {
+        println!("x is smaller");
+    }
+    let v = vec![1, 2, 3, 4, 5];
+    println!("{:?}", v);
 }
```

`cargo fmt` 실행 후 (실제로 파일이 수정됨, exit code 0):

```rust
fn main() {
    let x = 5;
    let y = 10;
    if x < y {
        println!("x is smaller");
    }
    let v = vec![1, 2, 3, 4, 5];
    println!("{:?}", v);
}
```

정리된 결과: `{`를 함수 선언과 같은 줄에 배치, 연산자 양옆 공백 통일 (`x<y` → `x < y`),
불필요한 공백 제거 (`let   x=5;` → `let x = 5;`), 여러 줄로 흩어진 `vec![]`를 한 줄로 정렬.
포맷팅 전후로 동작(`cargo run` 결과)은 동일하게 유지됩니다 — rustfmt는 스타일만 바꾸고
로직에는 관여하지 않습니다.

## 커스터마이징 (선택)

프로젝트 루트에 `rustfmt.toml`을 두면 일부 규칙을 조정할 수 있습니다.

```toml
max_width = 100
tab_spaces = 4
edition = "2024"
```

단, 커뮤니티 관례상 커스텀 설정은 최소화하고 기본값을 쓰는 것을 권장합니다 — 그래야
어떤 Rust 프로젝트를 봐도 스타일이 일관됩니다.

## 참고 (rustfmt)

- 공식 저장소: https://github.com/rust-lang/rustfmt
- 사용 가능한 전체 설정 옵션: `rustfmt --help=config`

# 2. clippy (Rust 린터)

## 개요

`clippy`는 Rust 공식 린터입니다. rustfmt와 달리 **코드가 컴파일은 되지만** 더 나은 대안이
있는 패턴을 감지합니다. 크게 네 그룹의 린트를 제공합니다.

| 그룹 | 예시 |
|---|---|
| `correctness` | 명백한 버그 가능성 (기본적으로 에러 처리됨) |
| `style` | 관용적이지 않은 코드 스타일 |
| `complexity` | 불필요하게 복잡한 코드 |
| `perf` | 성능상 손해가 있는 패턴 |

즉 rustfmt는 "예쁘게", clippy는 "제대로/관용적으로" 담당한다고 보면 됩니다.

## 설치 확인

```
rustup component add clippy
rustup component list --installed   # clippy-x86_64-... 항목 확인
```

## 명령어

| 명령어 | 설명 |
|---|---|
| `cargo clippy` | 프로젝트를 린트, 경고를 콘솔에 출력 (파일 수정 안 함) |
| `cargo clippy --fix` | 자동으로 고칠 수 있는 린트를 실제로 코드에 적용 |
| `cargo clippy -- -D warnings` | 경고를 에러로 취급 (CI에서 "린트 위반 시 빌드 실패" 게이트로 사용) |

## 실습: Before / After

[main.rs](../src/main.rs)에 일부러 비관용적인 함수를 추가:

```rust
fn is_empty(v: &Vec<i32>) -> bool {
    if v.len() == 0 {
        return true;
    } else {
        return false;
    }
}
```

`cargo clippy` 실행 결과 — 경고 4개:

```
warning: unneeded `return` statement
   --> return true;  (그리고 return false; 도 동일)
   = note: `#[warn(clippy::needless_return)]`

warning: this if-then-else expression returns a bool literal
   help: you can reduce it to: `return v.len() == 0`
   = note: `#[warn(clippy::needless_bool)]`

warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
   help: change this to `fn is_empty(v: &[i32]) -> bool`
   = note: `#[warn(clippy::ptr_arg)]`
```

`cargo clippy --fix --bin "rust_study" --allow-dirty` 실행 → `needless_return`과
`needless_bool` 2개는 자동으로 고쳐짐:

```rust
fn is_empty(v: &Vec<i32>) -> bool {
    v.len() == 0
}
```

`ptr_arg`(함수 시그니처 변경)는 자동 적용 대상이 아니라서 수동으로 반영:

```rust
fn is_empty(v: &[i32]) -> bool {
    v.len() == 0
}
```

이후 `cargo clippy`는 경고 0개, `cargo fmt -- --check`도 통과, `cargo run` 결과도 그대로
유지됩니다 — clippy 역시 rustfmt처럼 로직을 바꾸지 않고 더 나은 표현으로 다듬어 줄 뿐입니다.

### 어떤 린트가 왜 걸렸나

- `needless_return`: 함수의 마지막 표현식은 `return` 없이 값으로 취급되므로 불필요
- `needless_bool`: `if cond { true } else { false }`는 그냥 `cond`와 동일
- `ptr_arg`: `&Vec<T>`, `&String` 파라미터는 대부분 `&[T]`, `&str`로 받는 게 더 유연함
  (호출 측에서 배열, 슬라이스, `Vec` 등 다양한 타입을 그대로 넘길 수 있게 됨)

## 참고 (clippy)

- 공식 저장소: https://github.com/rust-lang/rust-clippy
- 전체 린트 목록/설명: https://rust-lang.github.io/rust-clippy/master/index.html

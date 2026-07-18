# Rust의 타입 시스템

Rust는 **정적 타입(static typing)** + **강타입(strong typing)** 언어입니다. 모든 값은
컴파일 타임에 타입이 결정되고, 암묵적인 타입 변환(implicit coercion)이 거의 없습니다.
다만 대부분의 경우 타입을 직접 안 써도 컴파일러가 추론(`let x = 5;` → `i32`)해주기 때문에
동적 타입 언어처럼 느껴질 때가 많습니다.

## 1. 스칼라 타입 (Scalar Types)

값 하나를 표현하는 가장 기본적인 타입.

### 정수 (Integer)

| 부호 있음 | 부호 없음 | 크기 |
|---|---|---|
| `i8` | `u8` | 8비트 |
| `i16` | `u16` | 16비트 |
| `i32` (기본값) | `u32` | 32비트 |
| `i64` | `u64` | 64비트 |
| `i128` | `u128` | 128비트 |
| `isize` | `usize` | 포인터 크기 (32/64비트, 아키텍처 따라감) |

- 타입 명시가 없으면 정수 리터럴은 기본적으로 `i32`로 추론됩니다.
- `usize`는 배열 인덱싱, 컬렉션 길이(`len()`)의 반환 타입으로 쓰입니다 — 포인터 크기와 맞춰야
  메모리 상의 모든 위치를 표현할 수 있기 때문입니다.
- 디버그 빌드에서는 정수 오버플로우 시 **panic**하고, 릴리즈 빌드에서는 wrapping(2의 보수
  래핑) 됩니다. 명시적으로 다루고 싶으면 `checked_add`, `wrapping_add`, `saturating_add` 등을 사용.

### 부동소수점 (Floating-Point)

- `f32`, `f64` (기본값은 `f64`, IEEE-754 표준)

### 불리언 (Boolean)

- `bool` → `true` / `false`, 1바이트

### 문자 (Character)

- `char` → **4바이트**, 유니코드 스칼라 값 하나 (단순 ASCII 1바이트가 아님)
- `'a'`, `'한'`, `'😻'` 모두 유효한 `char`

```rust
let i: i32 = 42;
let f: f64 = 3.14;
let b: bool = true;
let c: char = '가';
```

## 2. 복합 타입 (Compound Types)

여러 값을 하나로 묶는 타입.

### 튜플 (Tuple)

고정 길이, 서로 다른 타입을 섞어서 담을 수 있음.

```rust
let t: (i32, f64, bool) = (500, 6.4, true);
let (x, y, z) = t;       // 구조 분해(destructuring)
println!("{}", t.0);     // 인덱스로 접근
```

### 배열 (Array)

고정 길이, **같은 타입만** 담음, 스택에 저장.

```rust
let a: [i32; 5] = [1, 2, 3, 4, 5];
let zeros = [0; 3];       // [0, 0, 0]
```

크기가 컴파일 타임에 고정되어야 해서, 가변 길이가 필요하면 `Vec<T>`를 씁니다.

### 슬라이스 (Slice)

배열이나 `Vec`의 **일부를 빌려온 뷰(view)**. 소유권 없이 참조만.

```rust
let a = [1, 2, 3, 4, 5];
let s: &[i32] = &a[1..3]; // [2, 3]
```

앞서 [fmt_lint.md](fmt_lint.md) 실습에서 `&Vec<i32>` 대신 `&[i32]`(슬라이스)를 쓰라는
clippy 경고(`ptr_arg`)가 바로 이 타입입니다 — 배열, `Vec`, 슬라이스 어떤 걸 넘겨도 받을 수
있어 더 유연합니다.

## 3. 문자열 타입

Rust는 문자열 타입이 두 가지로 나뉘는 게 특징입니다.

| 타입 | 소유권 | 위치 | 가변성 |
|---|---|---|---|
| `String` | 소유(owned) | 힙 | 가변 (`push_str` 등으로 늘릴 수 있음) |
| `&str` | 빌림(borrowed) | 어디든 (보통 힙의 String을 가리키거나 바이너리에 내장) | 불변 |

```rust
let s1: String = String::from("hello");   // 소유하는 문자열
let s2: &str = "hello";                    // 문자열 리터럴, &'static str
let s3: &str = &s1;                        // String을 빌려서 &str로

fn greet(name: &str) { println!("Hi, {name}"); }
greet(&s1);  // String도 &str로 자동 변환(Deref coercion)되어 넘어감
```

함수 인자는 대부분 `&str`을 받도록 설계하는 게 관용적입니다 (마치 `&[T]`처럼, 더 다양한
호출자를 받을 수 있어서).

## 4. 컬렉션 타입 (`std::collections`)

힙에 저장되는 가변 길이 컬렉션.

| 타입 | 설명 |
|---|---|
| `Vec<T>` | 가변 길이 배열 |
| `HashMap<K, V>` | 해시맵 |
| `HashSet<T>` | 해시셋 |
| `VecDeque<T>` | 양방향 큐 |
| `BTreeMap<K, V>` | 정렬된 맵 |

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
let v2 = vec![1, 2, 3];  // 매크로로 간편 생성
```

## 5. 커스텀 타입

### 구조체 (`struct`)

```rust
struct Point { x: i32, y: i32 }              // 필드 구조체
struct Pair(i32, i32);                        // 튜플 구조체
struct Marker;                                 // 유닛 구조체 (필드 없음)
```

### 열거형 (`enum`)

Rust의 `enum`은 각 variant가 서로 다른 데이터를 가질 수 있어 다른 언어의 enum보다 강력합니다
(대수적 데이터 타입, ADT에 해당).

```rust
enum Shape {
    Circle(f64),           // 반지름 하나
    Rectangle(f64, f64),   // 너비, 높이
    Point,                 // 데이터 없음
}
```

### `Option<T>` — null이 없는 이유

Rust에는 `null`이 없습니다. "값이 없을 수도 있음"은 표준 라이브러리의 열거형으로 표현합니다.

```rust
enum Option<T> {
    Some(T),
    None,
}

let found: Option<i32> = Some(5);
let missing: Option<i32> = None;
```

값을 쓰려면 반드시 `match`나 `if let` 등으로 `Some`/`None`을 처리해야 하므로, **컴파일 타임에
"null 체크 누락"이 원천 차단**됩니다.

### `Result<T, E>` — 예외가 없는 이유

Rust에는 예외(exception)도 없습니다. 실패할 수 있는 연산은 반환 타입으로 성공/실패를 표현합니다.

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}

fn parse(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.parse::<i32>()
}
```

## 6. 참조와 스마트 포인터

| 타입 | 의미 |
|---|---|
| `&T` | 불변 참조 (빌림) |
| `&mut T` | 가변 참조 (빌림) |
| `Box<T>` | 힙에 값 하나를 할당하는 단순 스마트 포인터 |
| `Rc<T>` | 참조 카운팅 (단일 스레드 공유 소유권) |
| `Arc<T>` | `Rc`의 스레드 안전 버전 (Atomic Reference Counted) |
| `RefCell<T>` | 런타임에 borrow 규칙을 검사하는 내부 가변성(interior mutability) |

이건 Rust의 소유권(ownership)/빌림(borrowing) 시스템과 맞물려 있는 주제라 별도 문서에서
더 다룰 가치가 있습니다.

## 7. 기타 특수 타입

- **유닛 타입 `()`**: 값도 의미도 없는 "빈 튜플". `fn main()`처럼 반환값이 없는 함수의 실제
  반환 타입이 바로 이겁니다.
- **never 타입 `!`**: 절대 반환하지 않는 함수/표현식의 타입 (`panic!()`, 무한 루프 등). `match`
  분기에서 한쪽이 `!`이면 다른 쪽 타입에 자유롭게 맞춰집니다.

## 8. 타입 변환

Rust는 암묵적 형변환이 없어서 명시적으로 변환해야 합니다.

```rust
let x: i32 = 10;
let y: f64 = x as f64;         // as: 원시 타입 간 캐스팅

let n: i32 = "42".parse().unwrap();   // From/Into 트레잇 기반 변환
let s: String = 42.to_string();
```

- `as` 캐스팅은 손실 변환(예: `f64 as i32`로 소수점 버림, 큰 정수 캐스팅 시 오버플로우)도 조용히
  허용하므로 주의가 필요합니다.
- 실패할 수 있는 변환은 보통 `TryFrom`/`TryInto`를 써서 `Result`로 받습니다.

## 9. 제네릭 타입 (맛보기)

타입을 매개변수화해서 여러 타입에 재사용 가능한 코드를 작성.

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut result = &list[0];
    for item in list {
        if item > result { result = item; }
    }
    result
}
```

`Vec<T>`, `Option<T>`, `Result<T, E>` 전부 이미 제네릭 타입입니다.

## 정리: 타입 카테고리 한눈에

```
스칼라        정수(i32...), 부동소수점(f64...), bool, char
복합          튜플, 배열, 슬라이스
문자열        String(소유), &str(빌림)
컬렉션        Vec, HashMap, HashSet, VecDeque, BTreeMap
커스텀        struct, enum
없음 표현     Option<T> (null 대체), Result<T, E> (예외 대체)
참조/포인터   &T, &mut T, Box, Rc, Arc, RefCell
특수          () 유닛, ! never
```

## 참고

- 공식 문서 (The Book) 3장 Data Types: https://doc.rust-lang.org/book/ch03-02-data-types.html
- 표준 라이브러리 타입 색인: https://doc.rust-lang.org/std/index.html

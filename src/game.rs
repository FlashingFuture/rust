use crate::difficulty::Difficulty;
use std::cmp::Ordering;
use std::io;

// 한 판의 상태(비밀번호, 난이도, 시도횟수)를 소유하는 구조체.
pub struct Game {
    secret_number: u32,
    difficulty: Difficulty,
    attempts: u32,
}

pub struct GameResult {
    pub difficulty: Difficulty,
    pub attempts: u32,
}

impl Game {
    pub fn new(difficulty: Difficulty) -> Self {
        let secret_number = rand::random_range(difficulty.range());
        Game {
            secret_number,
            difficulty,
            attempts: 0,
        }
    }

    // 시도 횟수 증가는 Game의 책임이라 여기서만 attempts를 건드림.
    fn check(&mut self, guess: u32) -> Ordering {
        self.attempts += 1;
        guess.cmp(&self.secret_number)
    }
}

pub fn play(difficulty: Difficulty) -> GameResult {
    let mut game = Game::new(difficulty);
    println!("난이도: {difficulty} — 숫자를 맞혀보세요!");

    loop {
        println!("추측을 입력하세요.");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("입력을 읽지 못했습니다");

        let guess: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("숫자를 입력해주세요.");
                continue;
            }
        };

        match game.check(guess) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("정답입니다! {}번 만에 맞히셨습니다.", game.attempts);
                break;
            }
        }
    }

    GameResult {
        difficulty: game.difficulty,
        attempts: game.attempts,
    }
}

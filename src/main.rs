mod difficulty;
mod game;
mod ranking;

use difficulty::Difficulty;
use ranking::{RankEntry, Ranking};
use std::io;

fn main() {
    let mut ranking = Ranking::load();

    loop {
        println!("\n=== 숫자 맞추기 게임 ===");
        println!("1. 게임 시작");
        println!("9. 랭킹 보기");
        println!("0. 종료");

        match read_line().trim() {
            "1" => start_game(&mut ranking),
            "9" => ranking.print_top(),
            "0" => break,
            _ => println!("올바른 메뉴 번호를 입력해주세요."),
        }
    }
}

fn start_game(ranking: &mut Ranking) {
    println!("난이도를 선택하세요. 1) Easy  2) Normal  3) Hard");

    let difficulty = loop {
        match Difficulty::from_input(&read_line()) {
            Some(d) => break d,
            None => println!("1, 2, 3 중 하나를 입력해주세요."),
        }
    };

    let result = game::play(difficulty);
    ranking.add(RankEntry {
        difficulty: result.difficulty,
        attempts: result.attempts,
    });
}

fn read_line() -> String {
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .expect("입력을 읽지 못했습니다");
    buf
}

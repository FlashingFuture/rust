use crate::difficulty::Difficulty;
use std::fs;
use std::io;
use std::path::Path;

const RANKING_FILE: &str = "scores.csv";
const TOP_N: usize = 10;

pub struct RankEntry {
    pub difficulty: Difficulty,
    pub attempts: u32,
}

// 상위 TOP_N개만 유지하는 랭킹 저장소. 파일 입출력 책임을 여기에 캡슐화.
pub struct Ranking {
    entries: Vec<RankEntry>,
}

impl Ranking {
    pub fn load() -> Self {
        let entries = Self::read_from_disk().unwrap_or_else(|err| {
            eprintln!("랭킹 파일을 불러오지 못해 새로 시작합니다: {err}");
            Vec::new()
        });
        Ranking { entries }
    }

    fn read_from_disk() -> io::Result<Vec<RankEntry>> {
        let path = Path::new(RANKING_FILE);
        if !path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(path)?;
        let entries = content
            .lines()
            .filter_map(|line| {
                let (code, attempts) = line.split_once(',')?;
                let difficulty = Difficulty::from_code(code)?;
                let attempts = attempts.trim().parse().ok()?;
                Some(RankEntry {
                    difficulty,
                    attempts,
                })
            })
            .collect();

        Ok(entries)
    }

    pub fn add(&mut self, entry: RankEntry) {
        self.entries.push(entry);
        self.entries.sort_by_key(|e| e.attempts);
        self.entries.truncate(TOP_N);

        if let Err(err) = self.save() {
            eprintln!("랭킹 저장에 실패했습니다: {err}");
        }
    }

    fn save(&self) -> io::Result<()> {
        let content = self
            .entries
            .iter()
            .map(|e| format!("{},{}", e.difficulty.code(), e.attempts))
            .collect::<Vec<_>>()
            .join("\n");

        fs::write(RANKING_FILE, content)
    }

    pub fn print_top(&self) {
        println!("=== 상위 {TOP_N} 랭킹 ===");
        if self.entries.is_empty() {
            println!("아직 기록이 없습니다.");
            return;
        }

        for (rank, entry) in self.entries.iter().enumerate() {
            println!(
                "{}. [{}] {}번 만에 성공",
                rank + 1,
                entry.difficulty,
                entry.attempts
            );
        }
    }
}

use std::fmt;
use std::ops::Range;

#[derive(Debug, Clone, Copy)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub fn from_input(input: &str) -> Option<Self> {
        match input.trim() {
            "1" => Some(Self::Easy),
            "2" => Some(Self::Normal),
            "3" => Some(Self::Hard),
            _ => None,
        }
    }

    pub fn range(self) -> Range<u32> {
        match self {
            Self::Easy => 1..50,
            Self::Normal => 1..200,
            Self::Hard => 1..1000,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy (1~49)",
            Self::Normal => "Normal (1~199)",
            Self::Hard => "Hard (1~999)",
        }
    }

    // 랭킹 파일에 저장할 안정적인 식별자. label()은 사람이 보는 문구라 바뀔 수 있어 분리.
    pub fn code(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Normal => "normal",
            Self::Hard => "hard",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "easy" => Some(Self::Easy),
            "normal" => Some(Self::Normal),
            "hard" => Some(Self::Hard),
            _ => None,
        }
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label())
    }
}

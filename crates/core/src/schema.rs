use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    Pinyin,
    Chinese,
    English,
    Math,
}

impl Subject {
    pub fn display_name(self) -> &'static str {
        match self {
            Subject::Pinyin => "拼音",
            Subject::Chinese => "语文",
            Subject::English => "英语",
            Subject::Math => "数学",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Subject::Pinyin => "拼",
            Subject::Chinese => "文",
            Subject::English => "A",
            Subject::Math => "÷",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MathVisual {
    #[serde(rename = "leftEmoji", default)]
    pub left_emoji: String,
    #[serde(rename = "leftCount", default)]
    pub left_count: usize,
    #[serde(default)]
    pub op: String,
    #[serde(rename = "rightEmoji", default)]
    pub right_emoji: String,
    #[serde(rename = "rightCount", default)]
    pub right_count: usize,
    /// 规律题用：按顺序展示每组实物的数量，例如 [2, 4, 6, 8]
    #[serde(default)]
    pub pattern: Option<Vec<usize>>,
}

impl MathVisual {
    /// 是否为「按顺序展示每组数量」的规律图
    pub fn pattern_counts(&self) -> Option<&[usize]> {
        self.pattern
            .as_deref()
            .filter(|counts| !counts.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QuestionPayload {
    MultipleChoice {
        prompt: String,
        #[serde(default)]
        hint_emoji: Option<String>,
        #[serde(default)]
        hint_visual: Option<MathVisual>,
        options: Vec<String>,
        correct_index: usize,
    },
    PinyinBuild {
        prompt: String,
        target_syllable: String,
        #[serde(default)]
        hint_emoji: Option<String>,
        initials: Vec<String>,
        finals: Vec<String>,
        tones: Vec<u8>,
        answer_initial: String,
        answer_final: String,
        answer_tone: u8,
    },
    WordOrder {
        prompt: String,
        tokens: Vec<String>,
        correct_order: Vec<usize>,
    },
    MathInput {
        prompt: String,
        #[serde(default)]
        hint_visual: Option<MathVisual>,
        choices: Vec<i32>,
        answer: i32,
    },
    /// 听力选择题：音频本身就是题目，作答前播放音频。
    ListeningChoice {
        prompt: String,
        #[serde(default)]
        hint_emoji: Option<String>,
        options: Vec<String>,
        correct_index: usize,
    },
    /// 跟读题：朗读 target_text，用语音识别评分。
    ReadAloud {
        prompt: String,
        target_text: String,
        #[serde(default = "default_min_score")]
        min_score: u8,
    },
}

impl QuestionPayload {
    pub fn prompt(&self) -> &str {
        match self {
            QuestionPayload::MultipleChoice { prompt, .. }
            | QuestionPayload::PinyinBuild { prompt, .. }
            | QuestionPayload::WordOrder { prompt, .. }
            | QuestionPayload::MathInput { prompt, .. }
            | QuestionPayload::ListeningChoice { prompt, .. }
            | QuestionPayload::ReadAloud { prompt, .. } => prompt,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub node_id: String,
    #[serde(default)]
    pub speak_text: Option<String>,
    #[serde(default = "default_lang")]
    pub speak_lang: String,
    #[serde(default)]
    pub phonetic: Option<String>,
    #[serde(default)]
    pub audio_key: Option<String>,
    /// 题干朗读音频：非 audio_only 题作答前播放，只读题干、不泄露答案。
    #[serde(default)]
    pub prompt_audio_key: Option<String>,
    /// 音频是否就是题目本身（如拼音听音题、听力选择题）：true 时作答前播放，
    /// false 时音频包含答案，提交答案后才揭示。
    pub audio_only: bool,
    /// phonetic 提示是否只在作答后展示，避免作答前剧透答案。
    pub hint_after_answer: bool,
    /// 作答后是否自动播放答案音频/speak_text；数学题设为 false，避免把题干再念一遍。
    pub play_after_answer: bool,
    pub payload: QuestionPayload,
    /// 作答后展示的讲解：为什么是这个答案、怎么一步步得出，并带一句记忆小窍门。
    pub explanation: String,
    /// 常见错因提示（可选）：答错后与 explanation 一起显示，例如「很多同学分不清 b 和 d」。
    #[serde(default)]
    pub mistake_hint: Option<String>,
    /// 本题对应的目标汉字（汉字森林动态生成题目使用），如 ["日"]。
    #[serde(default)]
    pub hanzi: Option<Vec<String>>,
    /// 描红目标字（显式字段，避免从题干猜字）。
    #[serde(default)]
    pub trace_char: Option<String>,
}

fn default_lang() -> String {
    "zh-CN".to_string()
}

fn default_min_score() -> u8 {
    60
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub subject: Subject,
    pub grade: u8,
    pub semester: u8,
    pub title: String,
    pub subtitle: String,
    pub xp: u32,
    pub questions: Vec<Question>,
}

/// 合成带声调的拼音展示文本，例如 ("b", "a", 1) -> "bā"
pub fn compose_pinyin(initial: Option<&str>, final_vowel: Option<&str>, tone: Option<u8>) -> String {
    if initial.is_none() && final_vowel.is_none() {
        return "___".to_string();
    }
    let marked = match (final_vowel, tone) {
        (Some(f), Some(t @ 1..=4)) => apply_tone(f, t),
        (Some(f), _) => f.to_string(),
        (None, _) => "_".to_string(),
    };
    format!("{}{}", initial.unwrap_or("_"), marked)
}

fn apply_tone(vowel: &str, tone: u8) -> String {
    let idx = tone as usize;
    let table = match vowel {
        "a" => ["a", "ā", "á", "ǎ", "à"],
        "o" => ["o", "ō", "ó", "ǒ", "ò"],
        "e" => ["e", "ē", "é", "ě", "è"],
        "i" => ["i", "ī", "í", "ǐ", "ì"],
        "u" => ["u", "ū", "ú", "ǔ", "ù"],
        other => return other.to_string(),
    };
    table.get(idx).copied().unwrap_or(vowel).to_string()
}

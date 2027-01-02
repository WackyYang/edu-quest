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

/// 注音短文中的一句：汉字与逐字对齐的拼音。
/// 部分注音短文用 `-` 占位表示这个字不显示拼音（空出位置让孩子自己读）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassageLine {
    pub hanzi: String,
    pub pinyin: String,
    #[serde(default)]
    pub audio_key: Option<String>,
}

/// 一篇全注音短文：标题 + 若干句。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingPassage {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub audio_key: Option<String>,
    pub lines: Vec<PassageLine>,
}

/// 短文阅读理解的一句：汉字 + 可选拼音（空串表示这句不注音）+ 逐句音频 + 是否段首。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingLine {
    pub hanzi: String,
    #[serde(default)]
    pub pinyin: String,
    #[serde(default)]
    pub audio_key: Option<String>,
    #[serde(default)]
    pub paragraph_break: bool,
}

/// 分级绘本的一页：一句英文 + 配图 emoji + 这一句的朗读音频。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryPage {
    pub text: String,
    #[serde(default)]
    pub emoji: Option<String>,
    #[serde(default)]
    pub audio_key: Option<String>,
    /// 是否在朗读前留出段落间隔（Level C 长绘本分 2–3 段用）。
    #[serde(default)]
    pub paragraph_break: bool,
}

/// 读完短文后作答的小题（选择题结构）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingQuestion {
    pub prompt: String,
    pub options: Vec<String>,
    pub correct_index: usize,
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
        /// 选项图标：听音选图用 emoji，听音选字母用大字母卡。
        #[serde(default)]
        option_icons: Option<Vec<String>>,
        /// 高频词闪卡：作答前先闪现这个词，再让小朋友从 4 选 1 里找出它。
        #[serde(default)]
        sight_word: Option<String>,
        /// 闪卡停留毫秒数（默认 1500ms）。
        #[serde(default)]
        flash_ms: Option<u32>,
        /// 对话补全题：按顺序展示的气泡对话（如 ["A: Hello!", "B: ______"]）。
        #[serde(default)]
        dialogue: Option<Vec<String>>,
        /// 阅读理解题：题目上方展示的短文。
        #[serde(default)]
        passage: Option<String>,
        options: Vec<String>,
        correct_index: usize,
    },
    PinyinBuild {
        prompt: String,
        target_syllable: String,
        #[serde(default)]
        hint_emoji: Option<String>,
        initials: Vec<String>,
        /// 三拼音节的介母候选（i / u / ü），两拼音节留空。
        #[serde(default)]
        medial: Option<Vec<String>>,
        finals: Vec<String>,
        tones: Vec<u8>,
        answer_initial: String,
        /// 三拼音节的正确介母；两拼音节留空。
        #[serde(default)]
        answer_medial: Option<String>,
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
        #[serde(default)]
        option_icons: Option<Vec<String>>,
        options: Vec<String>,
        correct_index: usize,
    },
    /// 拼词题：听目标词，把字母磁贴按顺序放进空格拼出单词（也兼容听写模式）。
    WordBuild {
        prompt: String,
        audio_word: String,
        tiles: Vec<String>,
        answer: Vec<String>,
        #[serde(default)]
        picture_emoji: Option<String>,
    },
    /// 跟读题：朗读 target_text，用语音识别评分。
    ReadAloud {
        prompt: String,
        target_text: String,
        #[serde(default = "default_min_score")]
        min_score: u8,
    },
    /// 分级绘本阅读：逐句图文 + 逐句点读 + 整篇播放，读完后作答 question。
    StoryRead {
        prompt: String,
        title: String,
        #[serde(default)]
        audio_key: Option<String>,
        pages: Vec<StoryPage>,
        question: ReadingQuestion,
    },
    /// 注音短文阅读：汉字在上、拼音在下的逐句短文，读完作答 question。
    PinyinReading {
        prompt: String,
        passages: Vec<ReadingPassage>,
        question: ReadingQuestion,
    },
    /// 短文阅读理解：中文短文逐句显示（可带全文拼音或生字注音，可逐句朗读与听整篇），
    /// 读完后作答 question。
    PassageReading {
        prompt: String,
        title: String,
        #[serde(default)]
        audio_key: Option<String>,
        lines: Vec<ReadingLine>,
        question: ReadingQuestion,
    },
    /// 描红题：照着笔顺描写 trace_char 对应的汉字，描红得分达到 min_score 即过关。
    TraceWrite {
        prompt: String,
        #[serde(default)]
        hint_emoji: Option<String>,
        #[serde(default = "default_trace_score")]
        min_score: u8,
    },
    /// 数轴题：在数轴上点出答案；start 给定时表示从起点跳到答案。
    NumberLine {
        prompt: String,
        #[serde(default)]
        hint_visual: Option<MathVisual>,
        min: i32,
        max: i32,
        #[serde(default = "default_number_line_step")]
        step: i32,
        answer: i32,
        #[serde(default)]
        start: Option<i32>,
    },
    /// 凑十法：从右边点选一些图形移到左边，使左边凑成 10 个。
    MakeTen {
        prompt: String,
        left: i32,
        right: i32,
        #[serde(default)]
        emoji: Option<String>,
    },
    /// 图形题：展示一张内联 SVG 图，从选项里选出图形数量或名称。
    ShapeChoice {
        prompt: String,
        svg: String,
        #[serde(default)]
        option_icons: Option<Vec<String>>,
        options: Vec<String>,
        correct_index: usize,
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
            | QuestionPayload::WordBuild { prompt, .. }
            | QuestionPayload::ReadAloud { prompt, .. }
            | QuestionPayload::StoryRead { prompt, .. }
            | QuestionPayload::PinyinReading { prompt, .. }
            | QuestionPayload::PassageReading { prompt, .. }
            | QuestionPayload::TraceWrite { prompt, .. }
            | QuestionPayload::NumberLine { prompt, .. }
            | QuestionPayload::MakeTen { prompt, .. }
            | QuestionPayload::ShapeChoice { prompt, .. } => prompt,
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
    /// 拼音技能标签，如 ["pinyin:final:ang", "pinyin:tone:3"]；用于掌握度聚合与缺口审计。
    #[serde(default)]
    pub skill: Vec<String>,
}

fn default_lang() -> String {
    "zh-CN".to_string()
}

fn default_min_score() -> u8 {
    60
}

fn default_trace_score() -> u8 {
    80
}

fn default_number_line_step() -> i32 {
    1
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
    /// 数学王国新课标学习路径中的顺序（1 起）；缺省时按 grade/semester 排序。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_order: Option<u32>,
    pub questions: Vec<Question>,
}

/// 合成带声调的拼音展示文本，例如 ("b", "a", 1) -> "bā"
pub fn compose_pinyin(initial: Option<&str>, final_vowel: Option<&str>, tone: Option<u8>) -> String {
    compose_pinyin_with_medial(initial, None, final_vowel, tone)
}

/// 合成带介母的拼音展示文本，例如 ("h", Some("u"), "a", 1) -> "huā"
pub fn compose_pinyin_with_medial(
    initial: Option<&str>,
    medial: Option<&str>,
    final_vowel: Option<&str>,
    tone: Option<u8>,
) -> String {
    if initial.is_none() && medial.is_none() && final_vowel.is_none() {
        return "___".to_string();
    }
    let marked = match (final_vowel, tone) {
        (Some(f), Some(t @ 1..=4)) => apply_tone(f, t),
        (Some(f), _) => f.to_string(),
        (None, _) => "_".to_string(),
    };
    format!(
        "{}{}{}",
        initial.unwrap_or("_"),
        medial.unwrap_or(""),
        marked
    )
}

fn tone_char(base: char, tone: u8) -> Option<char> {
    let table: [char; 5] = match base {
        'a' => ['a', 'ā', 'á', 'ǎ', 'à'],
        'o' => ['o', 'ō', 'ó', 'ǒ', 'ò'],
        'e' => ['e', 'ē', 'é', 'ě', 'è'],
        'i' => ['i', 'ī', 'í', 'ǐ', 'ì'],
        'u' => ['u', 'ū', 'ú', 'ǔ', 'ù'],
        'ü' => ['ü', 'ǖ', 'ǘ', 'ǚ', 'ǜ'],
        _ => return None,
    };
    table.get(tone as usize).copied()
}

/// 按《汉语拼音方案》标调规则给韵母标调：
/// 有 a 标 a；无 a 找 o、e；i u 并列标在后；i 标调去点；ü 也支持。
fn apply_tone(vowel: &str, tone: u8) -> String {
    if !(1..=4).contains(&tone) {
        return vowel.to_string();
    }
    let chars: Vec<char> = vowel.chars().collect();
    let lower: String = chars.iter().flat_map(|c| c.to_lowercase()).collect();
    let find = |target: char| chars.iter().position(|&c| c == target);

    let position = if let Some(pos) = find('a') {
        Some(pos)
    } else if let Some(pos) = find('o') {
        Some(pos)
    } else if let Some(pos) = find('e') {
        Some(pos)
    } else if let Some(pos) = lower.find("iu") {
        Some(pos + 1)
    } else if let Some(pos) = lower.find("ui") {
        Some(pos + 1)
    } else if let Some(pos) = find('i') {
        Some(pos)
    } else if let Some(pos) = find('u') {
        Some(pos)
    } else {
        find('ü')
    };

    let Some(pos) = position else {
        return vowel.to_string();
    };
    let marked = tone_char(chars[pos].to_ascii_lowercase(), tone)
        .or_else(|| tone_char(chars[pos], tone));
    let Some(marked) = marked else {
        return vowel.to_string();
    };
    let mut out = String::with_capacity(vowel.len() + 2);
    for (i, c) in chars.iter().enumerate() {
        if i == pos {
            out.push(marked);
        } else {
            out.push(*c);
        }
    }
    out
}

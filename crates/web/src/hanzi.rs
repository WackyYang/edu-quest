use std::collections::BTreeMap;

use edu_quest_core::{Lesson, Question, QuestionPayload, Subject};
use gloo_net::http::Request;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

/// 按字记录的识字 / 写字进度（与题库掌握度、世界地图进度分开保存）。
pub const HANZI_KEY: &str = "starsprout_hanzi_v1";
/// 描红得分达到此分数记为「会写」。
pub const TRACE_PASS_SCORE: u32 = 80;
/// 第一学段第 1 单元：10 关 × 10 字 = 100 字。
pub const UNIT1_LEVEL_COUNT: usize = 10;
pub const UNIT1_CHARS: usize = 100;
pub const CHARS_PER_LEVEL: usize = 10;

/// 第一学段第 1 单元 10 关的主题（与 stage1.json 前 100 字对应）。
pub const UNIT1_THEMES: [(&str, &str); UNIT1_LEVEL_COUNT] = [
    ("数字与一画", "从一二三开始，认识构形最简单的独体字"),
    ("动手做一做", "刀、力、工、土……学习常见动作与工具字"),
    ("上下大小", "认方位、比大小，积累生活中最常见的字"),
    ("门窗与家人", "门、子、女、马……身边的人和事物"),
    ("天空与大地", "天、云、木、车，认识自然与出行"),
    ("身体与自然", "日、月、目、贝，认识身体和自然物"),
    ("水火与手脚", "水、火、手、牛，边认字边想画面"),
    ("父母与时间", "父、母、今、月，学习家人与时间"),
    ("方向与文具", "方、心、书、玉，认识方向和文具"),
    ("左右与田野", "左、右、田、电，完成首批 100 字"),
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HanziEntry {
    pub c: String,
    #[serde(default)]
    pub py: String,
    #[serde(default)]
    pub py_all: Vec<String>,
    #[serde(default)]
    pub rank: u32,
    #[serde(default)]
    pub stage_r: u8,
    #[serde(default)]
    pub stage_w: u8,
    #[serde(default)]
    pub strokes: u32,
    #[serde(default)]
    pub words: Vec<String>,
    #[serde(default)]
    pub hint: Option<String>,
}

/// 按需从静态资源加载某个学段的字表（不编进 Wasm）。
pub async fn load_stage(stage: u8) -> Result<Vec<HanziEntry>, String> {
    let url = format!("hanzi/stage{}.json", stage);
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|err| format!("字表加载失败：{err}"))?;
    if !resp.ok() {
        return Err(format!("字表加载失败：HTTP {}", resp.status()));
    }
    resp.json::<Vec<HanziEntry>>()
        .await
        .map_err(|err| format!("字表解析失败：{err}"))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HanziState {
    #[serde(default)]
    pub stage_r: u8,
    #[serde(default)]
    pub stage_w: u8,
    #[serde(default)]
    pub recognized: bool,
    #[serde(default)]
    pub written: bool,
    #[serde(default)]
    pub rec_right: u16,
    #[serde(default)]
    pub rec_wrong: u16,
    #[serde(default)]
    pub write_right: u16,
    #[serde(default)]
    pub write_wrong: u16,
    #[serde(default)]
    pub trace_score: u8,
    #[serde(default)]
    pub last_correct: bool,
    #[serde(default)]
    pub srs_stage: u32,
    #[serde(default)]
    pub next_due: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HanziStore {
    #[serde(default)]
    pub chars: BTreeMap<String, HanziState>,
}

impl HanziStore {
    pub fn load() -> Self {
        LocalStorage::get(HANZI_KEY).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = LocalStorage::set(HANZI_KEY, self);
    }

    fn entry(&mut self, c: &str, stage_r: u8, stage_w: u8) -> &mut HanziState {
        let state = self.chars.entry(c.to_string()).or_default();
        if stage_r > 0 {
            state.stage_r = stage_r;
        }
        state.stage_w = stage_w;
        state
    }

    /// 记录一次认字题（听音选字 / 看拼音选字）的结果。
    pub fn record_recognition(
        &mut self,
        c: &str,
        stage_r: u8,
        stage_w: u8,
        ok: bool,
        day: &str,
    ) {
        let state = self.entry(c, stage_r, stage_w);
        state.last_correct = ok;
        if ok {
            state.rec_right = state.rec_right.saturating_add(1);
            state.recognized = true;
            let next = crate::srs::next_stage(state.srs_stage).unwrap_or(state.srs_stage);
            state.srs_stage = next;
            state.next_due = crate::srs::add_days(day, crate::srs::interval_for_stage(next));
        } else {
            state.rec_wrong = state.rec_wrong.saturating_add(1);
            state.srs_stage = 0;
            state.next_due = day.to_string();
        }
    }

    /// 记录一次描红得分；≥80 分记为「会写」。
    pub fn record_trace(
        &mut self,
        c: &str,
        stage_r: u8,
        stage_w: u8,
        score: u32,
        day: &str,
    ) {
        let state = self.entry(c, stage_r, stage_w);
        state.trace_score = score.min(100) as u8;
        if score >= TRACE_PASS_SCORE {
            state.written = true;
            state.write_right = state.write_right.saturating_add(1);
            let next = crate::srs::next_stage(state.srs_stage).unwrap_or(state.srs_stage);
            state.srs_stage = next;
            state.next_due = crate::srs::add_days(day, crate::srs::interval_for_stage(next));
        } else {
            state.write_wrong = state.write_wrong.saturating_add(1);
        }
    }

    /// 某学段累计的（已认识，会写）字数。
    pub fn counts(&self, stage: u8) -> (usize, usize) {
        let recognized = self
            .chars
            .values()
            .filter(|s| s.recognized && s.stage_r > 0 && s.stage_r <= stage)
            .count();
        let written = self
            .chars
            .values()
            .filter(|s| s.written && s.stage_w > 0 && s.stage_w <= stage)
            .count();
        (recognized, written)
    }

    /// 给定一组字，返回其中（已认识，会写）的数量。
    pub fn progress_of(&self, chars: &[String]) -> (usize, usize) {
        let mut recognized = 0;
        let mut written = 0;
        for c in chars {
            if let Some(state) = self.chars.get(c) {
                if state.recognized {
                    recognized += 1;
                }
                if state.written {
                    written += 1;
                }
            }
        }
        (recognized, written)
    }
}

fn audio_slug(c: &str) -> String {
    c.chars()
        .next()
        .map(|ch| format!("u{:x}", ch as u32))
        .unwrap_or_else(|| "unknown".to_string())
}

fn option_indexes(seed: usize) -> usize {
    seed % 4
}

fn pick_distractors(entry: &HanziEntry, pool: &[HanziEntry], seed: usize) -> Vec<String> {
    let initial = entry.py.chars().next();
    let mut others: Vec<(u8, usize, &HanziEntry)> = pool
        .iter()
        .filter(|e| e.c != entry.c)
        .enumerate()
        .map(|(i, e)| {
            let same = if e.py.chars().next() == initial { 0 } else { 1 };
            let spread = (i * 31 + seed * 17) % 97;
            (same, spread, e)
        })
        .collect();
    others.sort_by_key(|(same, spread, _)| (*same, *spread));
    others
        .into_iter()
        .take(3)
        .map(|(_, _, e)| e.c.clone())
        .collect()
}

fn build_options(target: &str, distractors: &[String], seed: usize) -> (Vec<String>, usize) {
    let pos = option_indexes(seed);
    let mut options = Vec::with_capacity(4);
    let mut d_iter = distractors.iter();
    for i in 0..4 {
        if i == pos {
            options.push(target.to_string());
        } else if let Some(d) = d_iter.next() {
            options.push(d.clone());
        }
    }
    while options.len() < 4 {
        options.push(target.to_string());
    }
    (options, pos)
}

fn word_text(entry: &HanziEntry) -> String {
    entry
        .words
        .first()
        .cloned()
        .unwrap_or_else(|| entry.c.clone())
}

fn listening_question(
    lesson_id: &str,
    qid: usize,
    entry: &HanziEntry,
    pool: &[HanziEntry],
) -> Question {
    let distractors = pick_distractors(entry, pool, qid);
    let (options, correct_index) = build_options(&entry.c, &distractors, qid);
    let py = entry.py.clone();
    let c = entry.c.clone();
    let word = word_text(entry);
    Question {
        id: format!("{lesson_id}_q{qid:02}"),
        node_id: lesson_id.to_string(),
        speak_text: Some(c.clone()),
        speak_lang: "zh-CN".to_string(),
        phonetic: Some(format!("听力提示：{py}")),
        audio_key: Some(format!("audio/hanzi/{}.mp3", audio_slug(&c))),
        prompt_audio_key: None,
        audio_only: true,
        hint_after_answer: true,
        play_after_answer: true,
        payload: QuestionPayload::ListeningChoice {
            prompt: "听一听，选出你听到的字。".to_string(),
            hint_emoji: Some("🎧".to_string()),
            option_icons: None,
            options,
            correct_index,
        },
        explanation: format!(
            "听到的读音是“{py}”，对应的汉字是「{c}」。可以组词“{word}”，边读边记，下次听到这个音就能马上认出它了。"
        ),
        mistake_hint: Some(format!("注意“{c}”读 {py}，别和同音字或形近字弄混。")),
        hanzi: Some(vec![c.clone()]),
        trace_char: None,
        skill: Vec::new(),
    }
}

fn pinyin_question(
    lesson_id: &str,
    qid: usize,
    entry: &HanziEntry,
    pool: &[HanziEntry],
) -> Question {
    let distractors = pick_distractors(entry, pool, qid + 5);
    let (options, correct_index) = build_options(&entry.c, &distractors, qid + 5);
    let py = entry.py.clone();
    let c = entry.c.clone();
    let word = word_text(entry);
    Question {
        id: format!("{lesson_id}_q{qid:02}"),
        node_id: lesson_id.to_string(),
        speak_text: Some(c.clone()),
        speak_lang: "zh-CN".to_string(),
        phonetic: Some(format!("拼音：{py}")),
        audio_key: Some(format!("audio/hanzi/{}.mp3", audio_slug(&c))),
        prompt_audio_key: None,
        audio_only: false,
        hint_after_answer: false,
        play_after_answer: true,
        payload: QuestionPayload::MultipleChoice {
            prompt: format!("看拼音「{py}」，选出正确的字。"),
            hint_emoji: Some("🔤".to_string()),
            hint_visual: None,
            option_icons: None,
            sight_word: None,
            flash_ms: None,
            options,
            correct_index,
        },
        explanation: format!(
            "拼音“{py}”对应的汉字是「{c}」，可以组词“{word}”。看清字形和笔画，把读音和意思连在一起，认字又快又牢。"
        ),
        mistake_hint: Some(format!("“{c}”读 {py}，想一想它在哪个词语里出现过。")),
        hanzi: Some(vec![c.clone()]),
        trace_char: Some(c),
        skill: Vec::new(),
    }
}

/// 从 stage1.json 的前 100 字现场生成第一学段第 1 单元的 10 关。
pub fn build_unit1_lessons(stage1: &[HanziEntry]) -> Vec<Lesson> {
    let pool = &stage1[..stage1.len().min(UNIT1_CHARS)];
    if pool.len() < CHARS_PER_LEVEL {
        return Vec::new();
    }
    let mut lessons = Vec::new();
    for level in 0..UNIT1_LEVEL_COUNT {
        let start = level * CHARS_PER_LEVEL;
        let end = (start + CHARS_PER_LEVEL).min(pool.len());
        let chunk = &pool[start..end];
        if chunk.len() < CHARS_PER_LEVEL {
            break;
        }
        let lesson_id = format!("hanzi_s1_u1_l{}", level + 1);
        let mut questions = Vec::new();
        for (i, entry) in chunk.iter().enumerate() {
            let base_qid = i * 2 + 1;
            questions.push(listening_question(&lesson_id, base_qid, entry, pool));
            questions.push(pinyin_question(&lesson_id, base_qid + 1, entry, pool));
        }
        let (title, subtitle) = UNIT1_THEMES[level.min(UNIT1_LEVEL_COUNT - 1)];
        lessons.push(Lesson {
            id: lesson_id,
            subject: Subject::Chinese,
            grade: if level < 5 { 1 } else { 2 },
            semester: if level % 2 == 0 { 1 } else { 2 },
            title: format!("第 {} 关 · {}", level + 1, title),
            subtitle: format!("{subtitle} · 10 字 20 题"),
            xp: 20,
            questions,
        });
    }
    lessons
}

/// 某一关的字列表，用于关卡卡片展示「本关 10 字」。
pub fn level_chars(lesson: &Lesson) -> Vec<String> {
    lesson
        .questions
        .iter()
        .filter_map(|q| q.hanzi.as_ref())
        .flatten()
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

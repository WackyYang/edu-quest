use std::collections::BTreeMap;

use edu_quest_core::{Lesson, Question, QuestionPayload, Subject};
use gloo_net::http::Request;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

/// 按字记录的识字 / 写字进度（与题库掌握度、世界地图进度分开保存）。
pub const HANZI_KEY: &str = "starsprout_hanzi_v1";
/// 描红得分达到此分数记为「会写」。
pub const TRACE_PASS_SCORE: u32 = 80;
/// 第一学段：16 个认字单元（1600 字）+ 8 个写字单元（800 字）。
pub const STAGE1_RECOGNITION_CHARS: usize = 1600;
pub const STAGE1_WRITING_CHARS: usize = 800;
pub const RECOGNITION_UNITS: usize = 16;
pub const WRITING_UNITS: usize = 8;
/// 第二学段：新增 9 个认字单元（900 字）+ 8 个写字单元（800 字），累计认 2500 / 写 1600。
pub const STAGE2_RECOGNITION_CHARS: usize = 900;
pub const STAGE2_WRITING_CHARS: usize = 800;
pub const STAGE2_RECOGNITION_UNITS: usize = 9;
pub const STAGE2_WRITING_UNITS: usize = 8;
/// 第三学段：新增 5 个认字单元（500 字）+ 9 个写字单元（900 字），累计认 3000 / 写 2500。
pub const STAGE3_RECOGNITION_CHARS: usize = 500;
pub const STAGE3_WRITING_CHARS: usize = 900;
pub const STAGE3_RECOGNITION_UNITS: usize = 5;
pub const STAGE3_WRITING_UNITS: usize = 9;
pub const LEVELS_PER_UNIT: usize = 10;
pub const CHARS_PER_LEVEL: usize = 10;

/// 16 个认字单元的主题（与 stage1.json 中每 100 字对应）。
pub const RECOGNITION_UNIT_THEMES: [(&str, &str); RECOGNITION_UNITS] = [
    ("象形独体字", "一二三、日月水火，先认识构形最简单的基本字"),
    ("家人与生活", "爸妈爷奶、吃穿住行，身边最常用的字"),
    ("自然与校园", "花草虫鱼、校园文具，边认字边想画面"),
    ("阅读高频字（一）", "这、为、要、能……读书看报最常遇到的词"),
    ("阅读高频字（二）", "认、命、真、员，学新知识时常见的高频字"),
    ("学习与表达", "记、言、报、听，学习和表达离不开的字"),
    ("行动与品格", "讲、告、练、勇，做事和成长中的常用字"),
    ("生活与观察", "请、看、听、找，日常生活里的动作和观察"),
    ("情感与变化", "欢、静、奇、爱，表达心情和变化的字"),
    ("想象与分享", "烟、绿、唱、笑，生活想象与分享的字"),
    ("工具与器物", "镜、刀、车、书，认识身边的工具与物品"),
    ("成长与探索", "校、桥、海、梦，校园、旅行与梦想的字"),
    ("自然与情感", "梅、竹、茶、暖，自然景物与细腻情感"),
    ("探索与意志", "博、探、坚、勇，探索世界与锻炼意志"),
    ("万物与精神", "山、水、光、仁，自然万物与美好品格"),
    ("综合巩固", "前 15 个单元高频字的综合复习与巩固"),
];

/// 8 个写字单元的主题（与 stage_w = 1 的 800 字顺序对应）。
pub const WRITING_UNIT_THEMES: [(&str, &str); WRITING_UNITS] = [
    ("基本笔画与独体字", "从一、二、三开始，按笔顺写好简单独体字"),
    ("身体、家人与自然", "口耳目手足、爸妈爷奶，写身边熟悉的字"),
    ("自然与校园生活", "花草、鱼虫、校车，写好生活里的字"),
    ("阅读高频字书写", "练写阅读中最常遇到的高频字"),
    ("学习与表达书写", "写好记录、表达想法时会用到的字"),
    ("生活与情感书写", "写出生活与心情，把每个字写端正"),
    ("事物与自然书写", "描写身边事物和自然景物的字"),
    ("综合巩固书写", "把前面写过的字再练一遍，越写越漂亮"),
];

/// 第二学段 9 个认字单元的主题（stage2.json 的 900 字，每 100 字一个单元）。
pub const STAGE2_RECOGNITION_UNIT_THEMES: [(&str, &str); STAGE2_RECOGNITION_UNITS] = [
    ("阅读进阶字（一）", "稻、毁、帽、详，认笔画更多的阅读常用字"),
    ("阅读进阶字（二）", "债、肺、甜、阅，练习阅读和表达里的高频字"),
    ("自然与生活字", "蛇、株、泼、跨，把身边的事物和动作写成字"),
    ("动物与自然字", "兔、鸭、藻、柏，认识动物、植物和身边的事物"),
    ("自然与生活字（二）", "蚕、菊、鹿、雀，认识动物、植物和自然事物"),
    ("品格与情感字", "慈、孝、羞、惧，认识描写心情和品格的字"),
    ("故事与叙事字", "傲、廉、贼、赌，认识故事和叙事里常见的字"),
    ("科普与探索字", "虹、蚊、鸽、轿，认识科普阅读里的新字"),
    ("综合巩固字", "前 8 个单元高频字的综合复习与巩固"),
];

/// 第二学段 8 个写字单元的主题（stage1.json 中 stage_w = 2 的 800 字）。
pub const STAGE2_WRITING_UNIT_THEMES: [(&str, &str); STAGE2_WRITING_UNITS] = [
    ("常用字书写（一）", "要、就、能、得、种，把最常用的字写端正"),
    ("常用字书写（二）", "律、望、群、德，练习笔画较多的常用字"),
    ("学习与生活书写", "简、省、喜、游，写好学习和生活里常用的字"),
    ("观察与表达书写", "顺、婚、临、圆，把观察到的词语写清楚"),
    ("自然与事物书写", "盐、径、浪、潮、枝，写好自然和身边事物的字"),
    ("故事与生活书写", "梦、鬼、茶、腿，写好故事和生活里的字"),
    ("探索与自然书写", "煤、岩、湾、旗，写好自然和探索相关的字"),
    ("综合巩固书写", "把前面写过的字再练一遍，越写越漂亮"),
];

/// 第三学段 5 个认字单元的主题（stage3.json 的 500 字，每 100 字一个单元）。
pub const STAGE3_RECOGNITION_UNIT_THEMES: [(&str, &str); STAGE3_RECOGNITION_UNITS] = [
    ("字表二高频字（一）", "贷、姻、沈、肖，认识常用字表里的高频字"),
    ("字表二高频字（二）", "窜、饵、骚、蹦，继续认读生活中的常用字"),
    ("字表二高频字（三）", "胧、辫、丫、甸，认识描写和表达时会用到的字"),
    ("字表二高频字（四）", "溯、踱、沦、锄，认读阅读中遇到的进阶字"),
    ("字表二综合巩固", "酱、颓、渺、揽，把字表二高频字综合复习一遍"),
];

/// 第三学段 9 个写字单元的主题（stage2.json + stage3.json 中 stage_w = 3 的 900 字）。
pub const STAGE3_WRITING_UNIT_THEMES: [(&str, &str); STAGE3_WRITING_UNITS] = [
    ("补写常用字（一）", "稻、纲、役、勃，把已经认识的常用字写端正"),
    ("补写常用字（二）", "颇、债、肺、逼，练习笔画较多的常用字"),
    ("补写常用字（三）", "筹、幽、渗、蛇，写好阅读中常见的字"),
    ("补写常用字（四）", "脾、哼、柜、兔，把认识和会写的字连起来"),
    ("补写常用字（五）", "蔡、扔、硝、裕，练习左右结构的字"),
    ("补写常用字（六）", "瞬、砍、敦、浆，把笔画写清楚写端正"),
    ("补写常用字（七）", "艇、罩、裸、岳，写好结构复杂的字"),
    ("补写常用字（八）", "蕴、骄、煌、瞎，继续巩固常用字书写"),
    ("补写常用字（九）", "姻、沈、肖、祭，把学段三的新字写一写"),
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

/// 加载学段一 + 学段二 + 学段三字表，并生成三段全部汉字关（240 + 170 + 140 关）与按字查 stage 用的合并字表。
pub async fn load_world() -> Result<(Vec<HanziEntry>, Vec<Lesson>), String> {
    let stage1 = load_stage(1).await?;
    let stage2 = load_stage(2).await?;
    let stage3 = load_stage(3).await?;
    let mut entries = stage1.clone();
    entries.extend(stage2.iter().cloned());
    entries.extend(stage3.iter().cloned());
    let mut lessons = build_stage1_lessons(&stage1);
    lessons.extend(build_stage2_lessons(&stage1, &stage2));
    lessons.extend(build_stage3_lessons(&stage2, &stage3));
    Ok((entries, lessons))
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HanziState {
    #[serde(default)]
    pub stage_r: u8,
    #[serde(default)]
    pub stage_w: u8,
    #[serde(default)]
    pub recognized: bool,
    #[serde(default)]
    pub written: bool,
    /// 第一次认识这个字的日期（家长周报统计「本周新认识」用）。
    #[serde(default)]
    pub recognized_on: String,
    /// 第一次会写这个字的日期（家长周报统计「本周新学写」用）。
    #[serde(default)]
    pub written_on: String,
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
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
            if !state.recognized {
                state.recognized = true;
                state.recognized_on = day.to_string();
            }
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
            if !state.written {
                state.written = true;
                state.written_on = day.to_string();
            }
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

    /// 清掉一组字的认/写状态（重置汉字关卡用）。
    pub fn clear_chars(&mut self, chars: &[String]) {
        for c in chars {
            self.chars.remove(c);
        }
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

fn shares_reading(a: &HanziEntry, b: &HanziEntry) -> bool {
    let mut readings: Vec<&str> = Vec::new();
    readings.push(a.py.as_str());
    readings.extend(a.py_all.iter().map(|s| s.as_str()));
    readings.iter().any(|r| {
        !r.is_empty() && (b.py == *r || b.py_all.iter().any(|p| p == r))
    })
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
    // 同音字不能作干扰项，否则「听音选字 / 看拼音选字」会有两个正确答案。
    let distinct: Vec<(u8, usize, &HanziEntry)> = others
        .iter()
        .filter(|(_, _, e)| !shares_reading(entry, e))
        .cloned()
        .collect();
    let chosen = if distinct.len() >= 3 { distinct } else { others };
    chosen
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
            dialogue: None,
            passage: None,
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

fn trace_question(lesson_id: &str, qid: usize, entry: &HanziEntry) -> Question {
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
        payload: QuestionPayload::TraceWrite {
            prompt: format!("按笔顺描一描「{c}」。"),
            hint_emoji: Some("✍️".to_string()),
            min_score: TRACE_PASS_SCORE as u8,
        },
        explanation: format!(
            "「{c}」读 {py}，可以组词“{word}”。先跟着笔顺描一描，再自己写一遍，字形就记住啦。"
        ),
        mistake_hint: Some(format!(
            "描红时看清“{c}”的笔顺和每一笔的位置，尽量压在虚线上。"
        )),
        hanzi: Some(vec![c.clone()]),
        trace_char: Some(c),
        skill: Vec::new(),
    }
}

/// 从 stage1.json 现场生成第一学段的 16 个认字单元（160 关）+ 8 个写字单元（80 关）。
/// 第 1 单元 10 关的 lesson id 保持 hanzi_s1_u1_l1..l10。
pub fn build_stage1_lessons(stage1: &[HanziEntry]) -> Vec<Lesson> {
    let recognition = build_recognition_lessons(
        stage1,
        STAGE1_RECOGNITION_CHARS,
        RECOGNITION_UNITS,
        "hanzi_s1_u",
        "认字单元",
        &RECOGNITION_UNIT_THEMES,
        1,
    );
    let writing = build_writing_lessons(
        stage1,
        1,
        STAGE1_WRITING_CHARS,
        WRITING_UNITS,
        "hanzi_s1_w",
        "写字单元",
        &WRITING_UNIT_THEMES,
        1,
    );
    let expected_recognition = RECOGNITION_UNITS * LEVELS_PER_UNIT;
    let expected_writing = WRITING_UNITS * LEVELS_PER_UNIT;
    if recognition.len() != expected_recognition || writing.len() != expected_writing {
        let mut lessons = recognition;
        lessons.extend(writing);
        return lessons;
    }
    let mut lessons = Vec::with_capacity(expected_recognition + expected_writing);
    for unit in 0..WRITING_UNITS {
        let rec_start = unit * 2 * LEVELS_PER_UNIT;
        lessons.extend_from_slice(&recognition[rec_start..rec_start + 2 * LEVELS_PER_UNIT]);
        let write_start = unit * LEVELS_PER_UNIT;
        lessons.extend_from_slice(&writing[write_start..write_start + LEVELS_PER_UNIT]);
    }
    lessons
}

/// 从 stage2.json（900 个新认识字）+ stage1.json（800 个 stage_w = 2 的会写字）
/// 现场生成第二学段的 9 个认字单元（90 关）+ 8 个写字单元（80 关）。
pub fn build_stage2_lessons(stage1: &[HanziEntry], stage2: &[HanziEntry]) -> Vec<Lesson> {
    let mut lessons = build_recognition_lessons(
        stage2,
        STAGE2_RECOGNITION_CHARS,
        STAGE2_RECOGNITION_UNITS,
        "hanzi_s2_u",
        "学段二 · 认字单元",
        &STAGE2_RECOGNITION_UNIT_THEMES,
        3,
    );
    lessons.extend(build_writing_lessons(
        stage1,
        2,
        STAGE2_WRITING_CHARS,
        STAGE2_WRITING_UNITS,
        "hanzi_s2_w",
        "学段二 · 写字单元",
        &STAGE2_WRITING_UNIT_THEMES,
        3,
    ));
    lessons
}

/// 从 stage3.json（500 个新认识字）+ stage2.json / stage3.json 中 stage_w = 3 的 900 个会写字
/// 现场生成第三学段的 5 个认字单元（50 关）+ 9 个写字单元（90 关）。
pub fn build_stage3_lessons(stage2: &[HanziEntry], stage3: &[HanziEntry]) -> Vec<Lesson> {
    let mut lessons = build_recognition_lessons(
        stage3,
        STAGE3_RECOGNITION_CHARS,
        STAGE3_RECOGNITION_UNITS,
        "hanzi_s3_u",
        "学段三 · 认字单元",
        &STAGE3_RECOGNITION_UNIT_THEMES,
        5,
    );
    let mut write_pool = stage2.to_vec();
    write_pool.extend(stage3.iter().cloned());
    lessons.extend(build_writing_lessons(
        &write_pool,
        3,
        STAGE3_WRITING_CHARS,
        STAGE3_WRITING_UNITS,
        "hanzi_s3_w",
        "学段三 · 写字单元",
        &STAGE3_WRITING_UNIT_THEMES,
        5,
    ));
    lessons
}

#[allow(clippy::too_many_arguments)]
fn build_recognition_lessons(
    pool: &[HanziEntry],
    max_chars: usize,
    max_units: usize,
    id_prefix: &str,
    unit_label: &str,
    themes: &[(&str, &str)],
    grade_base: u8,
) -> Vec<Lesson> {
    let total = pool.len().min(max_chars);
    let unit_size = LEVELS_PER_UNIT * CHARS_PER_LEVEL;
    let units = (total / unit_size).min(max_units);
    let mut lessons = Vec::new();
    for unit in 0..units {
        let unit_start = unit * unit_size;
        let unit_end = (unit_start + unit_size).min(total);
        let unit_pool = &pool[unit_start..unit_end];
        let (theme, theme_sub) = themes[unit];
        for level in 0..LEVELS_PER_UNIT {
            let start = level * CHARS_PER_LEVEL;
            let end = (start + CHARS_PER_LEVEL).min(unit_pool.len());
            let chunk = &unit_pool[start..end];
            if chunk.len() < CHARS_PER_LEVEL {
                break;
            }
            let lesson_id = format!("{id_prefix}{}_l{}", unit + 1, level + 1);
            let mut questions = Vec::new();
            for (i, entry) in chunk.iter().enumerate() {
                let base_qid = i * 2 + 1;
                questions.push(listening_question(&lesson_id, base_qid, entry, unit_pool));
                questions.push(pinyin_question(&lesson_id, base_qid + 1, entry, unit_pool));
            }
            lessons.push(Lesson {
                id: lesson_id,
                subject: Subject::Chinese,
                grade: if unit < max_units / 2 {
                    grade_base
                } else {
                    grade_base + 1
                },
                semester: if unit % 2 == 0 { 1 } else { 2 },
                title: format!("{unit_label} {} · {theme} · 第 {} 关", unit + 1, level + 1),
                subtitle: format!("{theme_sub} · 10 字 20 题"),
                xp: 20,
                path_order: None,
                questions,
            });
        }
    }
    lessons
}

#[allow(clippy::too_many_arguments)]
fn build_writing_lessons(
    stage: &[HanziEntry],
    write_stage: u8,
    max_chars: usize,
    max_units: usize,
    id_prefix: &str,
    unit_label: &str,
    themes: &[(&str, &str)],
    grade_base: u8,
) -> Vec<Lesson> {
    let write_pool: Vec<HanziEntry> = stage
        .iter()
        .filter(|entry| entry.stage_w == write_stage)
        .cloned()
        .collect();
    let total = write_pool.len().min(max_chars);
    let unit_size = LEVELS_PER_UNIT * CHARS_PER_LEVEL;
    let units = (total / unit_size).min(max_units);
    let mut lessons = Vec::new();
    for unit in 0..units {
        let unit_start = unit * unit_size;
        let unit_end = (unit_start + unit_size).min(total);
        let unit_pool = &write_pool[unit_start..unit_end];
        let (theme, theme_sub) = themes[unit];
        for level in 0..LEVELS_PER_UNIT {
            let start = level * CHARS_PER_LEVEL;
            let end = (start + CHARS_PER_LEVEL).min(unit_pool.len());
            let chunk = &unit_pool[start..end];
            if chunk.len() < CHARS_PER_LEVEL {
                break;
            }
            let lesson_id = format!("{id_prefix}{}_l{}", unit + 1, level + 1);
            let mut questions = Vec::new();
            for (i, entry) in chunk.iter().enumerate() {
                questions.push(trace_question(&lesson_id, i + 1, entry));
            }
            questions.push(pinyin_question(
                &lesson_id,
                chunk.len() + 1,
                &chunk[0],
                unit_pool,
            ));
            lessons.push(Lesson {
                id: lesson_id,
                subject: Subject::Chinese,
                grade: if unit < max_units / 2 {
                    grade_base
                } else {
                    grade_base + 1
                },
                semester: if unit % 2 == 0 { 1 } else { 2 },
                title: format!(
                    "{unit_label} {} · {theme} · 第 {} 关",
                    unit + 1,
                    level + 1
                ),
                subtitle: format!("{theme_sub} · 10 字描红 11 题"),
                xp: 20,
                path_order: None,
                questions,
            });
        }
    }
    lessons
}

/// 是否为动态生成的学段一汉字关（认字/写字）。
pub fn is_stage1_lesson(lesson_id: &str) -> bool {
    lesson_id.starts_with("hanzi_s1_")
}

/// 是否为动态生成的学段二汉字关（认字/写字）。
pub fn is_stage2_lesson(lesson_id: &str) -> bool {
    lesson_id.starts_with("hanzi_s2_")
}

/// 是否为动态生成的学段三汉字关（认字/写字）。
pub fn is_stage3_lesson(lesson_id: &str) -> bool {
    lesson_id.starts_with("hanzi_s3_")
}

/// 是否为动态生成的汉字关（学段一、学段二或学段三）。
pub fn is_hanzi_lesson(lesson_id: &str) -> bool {
    is_stage1_lesson(lesson_id) || is_stage2_lesson(lesson_id) || is_stage3_lesson(lesson_id)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn stage1() -> Vec<HanziEntry> {
        let raw = include_str!("../../../assets/hanzi/stage1.json");
        serde_json::from_str(raw).unwrap()
    }

    #[test]
    fn builds_stage1_full_lessons() {
        let entries = stage1();
        let lessons = build_stage1_lessons(&entries);
        assert_eq!(lessons.len(), 240);
        assert_eq!(lessons[0].id, "hanzi_s1_u1_l1");
        assert_eq!(lessons[9].id, "hanzi_s1_u1_l10");
        assert_eq!(lessons[10].id, "hanzi_s1_u2_l1");
        assert_eq!(lessons[20].id, "hanzi_s1_w1_l1");
        assert_eq!(lessons[29].id, "hanzi_s1_w1_l10");
        assert_eq!(lessons[30].id, "hanzi_s1_u3_l1");
        assert_eq!(lessons[239].id, "hanzi_s1_w8_l10");

        let ids: std::collections::BTreeSet<_> =
            lessons.iter().map(|l| l.id.clone()).collect();
        assert_eq!(ids.len(), 240);

        let mut chars = std::collections::BTreeSet::new();
        let mut write_chars = std::collections::BTreeSet::new();
        for lesson in &lessons {
            if lesson.id.contains("_u") {
                assert_eq!(lesson.questions.len(), 20);
                chars.extend(level_chars(lesson));
            } else {
                assert_eq!(lesson.questions.len(), 11);
                write_chars.extend(level_chars(lesson));
            }
        }
        assert_eq!(chars.len(), 1600);
        assert_eq!(write_chars.len(), 800);
    }

    fn stage2() -> Vec<HanziEntry> {
        let raw = include_str!("../../../assets/hanzi/stage2.json");
        serde_json::from_str(raw).unwrap()
    }

    #[test]
    fn builds_stage2_full_lessons() {
        let s1 = stage1();
        let s2 = stage2();
        assert_eq!(s2.len(), 900);
        let lessons = build_stage2_lessons(&s1, &s2);
        assert_eq!(lessons.len(), 170);
        assert_eq!(lessons[0].id, "hanzi_s2_u1_l1");
        assert_eq!(lessons[9].id, "hanzi_s2_u1_l10");
        assert_eq!(lessons[10].id, "hanzi_s2_u2_l1");
        assert_eq!(lessons[89].id, "hanzi_s2_u9_l10");
        assert_eq!(lessons[90].id, "hanzi_s2_w1_l1");
        assert_eq!(lessons[99].id, "hanzi_s2_w1_l10");
        assert_eq!(lessons[169].id, "hanzi_s2_w8_l10");

        let ids: std::collections::BTreeSet<_> = lessons.iter().map(|l| l.id.clone()).collect();
        assert_eq!(ids.len(), 170);

        let mut rec_chars = std::collections::BTreeSet::new();
        let mut write_chars = std::collections::BTreeSet::new();
        for lesson in &lessons {
            if lesson.id.contains("_u") {
                assert_eq!(lesson.questions.len(), 20);
                rec_chars.extend(level_chars(lesson));
            } else {
                assert_eq!(lesson.questions.len(), 11);
                write_chars.extend(level_chars(lesson));
            }
        }
        assert_eq!(rec_chars.len(), 900);
        assert_eq!(write_chars.len(), 800);
        assert!(rec_chars.is_disjoint(&write_chars));
        // 学段二认字 = stage_r 2 的新字；学段二写字 = stage_w 2 的旧字。
        assert!(rec_chars.iter().all(|c| s2
            .iter()
            .any(|e| &e.c == c && e.stage_r == 2)));
        assert!(write_chars.iter().all(|c| s1
            .iter()
            .any(|e| &e.c == c && e.stage_w == 2)));
    }

    #[test]
    fn stage2_options_never_share_target_reading() {
        let s1 = stage1();
        let s2 = stage2();
        let lessons = build_stage2_lessons(&s1, &s2);
        let mut checked = 0;
        for lesson in &lessons {
            let entries = if lesson.id.contains("_u") {
                &s2
            } else {
                &s1
            };
            for q in &lesson.questions {
                if let QuestionPayload::MultipleChoice {
                    options,
                    correct_index,
                    ..
                }
                | QuestionPayload::ListeningChoice {
                    options,
                    correct_index,
                    ..
                } = &q.payload
                {
                    let answer = &options[*correct_index];
                    let answer_entry = entries.iter().find(|e| &e.c == answer).unwrap();
                    for (i, option) in options.iter().enumerate() {
                        if i == *correct_index {
                            continue;
                        }
                        let entry = entries.iter().find(|e| &e.c == option).unwrap();
                        assert!(
                            !shares_reading(answer_entry, entry),
                            "题目 {} 的选项 {} 与答案 {} 同音",
                            q.id,
                            option,
                            answer
                        );
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked > 0);
    }

    #[test]
    fn generated_options_never_share_target_reading() {
        let entries = stage1();
        let lessons = build_stage1_lessons(&entries);
        let mut checked = 0;
        for lesson in &lessons {
            for q in &lesson.questions {
                if let QuestionPayload::MultipleChoice {
                    options,
                    correct_index,
                    ..
                }
                | QuestionPayload::ListeningChoice {
                    options,
                    correct_index,
                    ..
                } = &q.payload
                {
                    let answer = &options[*correct_index];
                    let answer_entry = entries.iter().find(|e| &e.c == answer).unwrap();
                    for (i, option) in options.iter().enumerate() {
                        if i == *correct_index {
                            continue;
                        }
                        let entry = entries.iter().find(|e| &e.c == option).unwrap();
                        assert!(
                            !shares_reading(answer_entry, entry),
                            "题目 {} 的选项 {} 与答案 {} 同音",
                            q.id,
                            option,
                            answer
                        );
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked > 0);
    }

    fn stage3() -> Vec<HanziEntry> {
        let raw = include_str!("../../../assets/hanzi/stage3.json");
        serde_json::from_str(raw).unwrap()
    }

    #[test]
    fn builds_stage3_full_lessons() {
        let s2 = stage2();
        let s3 = stage3();
        assert_eq!(s3.len(), 500);
        let lessons = build_stage3_lessons(&s2, &s3);
        assert_eq!(lessons.len(), 140);
        assert_eq!(lessons[0].id, "hanzi_s3_u1_l1");
        assert_eq!(lessons[9].id, "hanzi_s3_u1_l10");
        assert_eq!(lessons[10].id, "hanzi_s3_u2_l1");
        assert_eq!(lessons[49].id, "hanzi_s3_u5_l10");
        assert_eq!(lessons[50].id, "hanzi_s3_w1_l1");
        assert_eq!(lessons[59].id, "hanzi_s3_w1_l10");
        assert_eq!(lessons[139].id, "hanzi_s3_w9_l10");

        let ids: std::collections::BTreeSet<_> = lessons.iter().map(|l| l.id.clone()).collect();
        assert_eq!(ids.len(), 140);

        let mut rec_chars = std::collections::BTreeSet::new();
        let mut write_chars = std::collections::BTreeSet::new();
        for lesson in &lessons {
            if lesson.id.contains("_u") {
                assert_eq!(lesson.questions.len(), 20);
                rec_chars.extend(level_chars(lesson));
            } else {
                assert_eq!(lesson.questions.len(), 11);
                write_chars.extend(level_chars(lesson));
            }
        }
        assert_eq!(rec_chars.len(), 500);
        assert_eq!(write_chars.len(), 900);
        assert!(rec_chars.iter().all(|c| s3
            .iter()
            .any(|e| &e.c == c && e.stage_r == 3)));
        assert!(write_chars.iter().all(|c| s2
            .iter()
            .chain(s3.iter())
            .any(|e| &e.c == c && e.stage_w == 3)));
    }

    #[test]
    fn stage3_options_never_share_target_reading() {
        let s2 = stage2();
        let s3 = stage3();
        let lessons = build_stage3_lessons(&s2, &s3);
        let mut combined: Vec<HanziEntry> = s2.clone();
        combined.extend(s3.iter().cloned());
        let mut checked = 0;
        for lesson in &lessons {
            let entries: &[HanziEntry] = if lesson.id.contains("_u") {
                &s3
            } else {
                &combined
            };
            for q in &lesson.questions {
                if let QuestionPayload::MultipleChoice {
                    options,
                    correct_index,
                    ..
                }
                | QuestionPayload::ListeningChoice {
                    options,
                    correct_index,
                    ..
                } = &q.payload
                {
                    let answer = &options[*correct_index];
                    let answer_entry = entries.iter().find(|e| &e.c == answer).unwrap();
                    for (i, option) in options.iter().enumerate() {
                        if i == *correct_index {
                            continue;
                        }
                        let entry = entries.iter().find(|e| &e.c == option).unwrap();
                        assert!(
                            !shares_reading(answer_entry, entry),
                            "题目 {} 的选项 {} 与答案 {} 同音",
                            q.id,
                            option,
                            answer
                        );
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked > 0);
    }
}

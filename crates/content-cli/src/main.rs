use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use edu_quest_core::{load_lessons_from_json, Lesson, MathVisual, QuestionPayload};
use serde::Deserialize;
use serde_json::Value;

fn validate_math_visual(qid: &str, visual: &MathVisual, errors: &mut Vec<String>) {
    if let Some(counts) = visual.pattern_counts() {
        if visual.left_emoji.trim().is_empty() {
            errors.push(format!("题目 `{}` 的规律图示缺少 emoji", qid));
        }
        if counts.iter().any(|&c| c == 0 || c > 30) {
            errors.push(format!("题目 `{}` 的规律图示数量应在 1..=30", qid));
        }
    } else {
        if !matches!(visual.op.as_str(), "+" | "-" | "?") {
            errors.push(format!(
                "题目 `{}` 的数学图示运算符 `{}` 不受支持",
                qid, visual.op
            ));
        }
        if visual.left_emoji.trim().is_empty()
            || visual.right_emoji.trim().is_empty()
            || visual.left_count == 0
            || visual.right_count == 0
            || visual.left_count > 30
            || visual.right_count > 30
        {
            errors.push(format!("题目 `{}` 的数学图示分组不合法", qid));
        }
    }
}

#[derive(Default)]
struct Args {
    paths: Vec<PathBuf>,
    all_dir: Option<PathBuf>,
    skeleton: Option<PathBuf>,
    audio_dir: Option<PathBuf>,
    hanzi_dir: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args::default();
    let mut iter = env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--all" => {
                let dir = iter.next().ok_or("--all 需要一个目录参数")?;
                args.all_dir = Some(PathBuf::from(dir));
            }
            "--skeleton" => {
                let path = iter.next().ok_or("--skeleton 需要一个文件参数")?;
                args.skeleton = Some(PathBuf::from(path));
            }
            "--audio-dir" => {
                let dir = iter.next().ok_or("--audio-dir 需要一个目录参数")?;
                args.audio_dir = Some(PathBuf::from(dir));
            }
            "--hanzi" => {
                let dir = iter.next().ok_or("--hanzi 需要一个目录参数")?;
                args.hanzi_dir = Some(PathBuf::from(dir));
            }
            "-h" | "--help" => {
                println!(
                    "用法：\n  edu-quest-content-cli [题库.json ...]\n  edu-quest-content-cli --all <curriculum 目录> [--skeleton <骨架.json>] [--audio-dir <音频目录>]\n  edu-quest-content-cli --hanzi <assets/hanzi 目录>"
                );
                process::exit(0);
            }
            other => args.paths.push(PathBuf::from(other)),
        }
    }
    if args.paths.is_empty() && args.all_dir.is_none() && args.hanzi_dir.is_none() {
        args.paths.push(PathBuf::from("assets/curriculum/g1_s1.json"));
    }
    Ok(args)
}

fn collect_json_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|err| format!("无法读取目录 `{}`: {}", dir.display(), err))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_json_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
            out.push(path);
        }
    }
    Ok(())
}

fn looks_like_metadata(path: &Path, value: &Value) -> bool {
    let Some(items) = value.as_array() else {
        return false;
    };
    let first_has_questions = items
        .first()
        .map(|item| item.get("questions").is_some())
        .unwrap_or(false);
    if first_has_questions {
        return false;
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    name.starts_with("kg_") || name.starts_with("outline_") || items.is_empty()
}

struct Validator {
    errors: Vec<String>,
    warnings: Vec<String>,
    lesson_ids: HashSet<String>,
    question_ids: HashSet<String>,
    audio_keys: HashSet<String>,
    prompt_audio_keys: HashSet<String>,
    total_lessons: usize,
    total_questions: usize,
}

impl Validator {
    fn new() -> Self {
        Self {
            errors: Vec::new(),
            warnings: Vec::new(),
            lesson_ids: HashSet::new(),
            question_ids: HashSet::new(),
            audio_keys: HashSet::new(),
            prompt_audio_keys: HashSet::new(),
            total_lessons: 0,
            total_questions: 0,
        }
    }

    fn validate_lesson(
        &mut self,
        file: &Path,
        lesson: &Lesson,
        audio_dir: &Path,
        missing_audio: &mut Vec<String>,
    ) {
        let file_name = file.display();
        self.total_lessons += 1;
        if !self.lesson_ids.insert(lesson.id.clone()) {
            self.errors
                .push(format!("重复的关卡 ID: {}（{}）", lesson.id, file_name));
        }
        if let Some(stem) = file.file_stem().and_then(|s| s.to_str()) {
            let expected_prefix = format!("{}_", stem);
            if !lesson.id.starts_with(&expected_prefix) {
                self.errors.push(format!(
                    "关卡 `{}` 的 ID 必须以所在文件名 `{}.json` 的前缀 `{}` 开头",
                    lesson.id, stem, expected_prefix
                ));
            }
        }
        if lesson.questions.is_empty() {
            self.errors.push(format!("关卡 `{}` 没有题目", lesson.id));
        }
        if !(1..=6).contains(&lesson.grade) {
            self.errors
                .push(format!("关卡 `{}` 的 grade ({}) 不在 1–6 范围内", lesson.id, lesson.grade));
        }
        if !(1..=2).contains(&lesson.semester) {
            self.errors.push(format!(
                "关卡 `{}` 的 semester ({}) 不在 1–2 范围内",
                lesson.id, lesson.semester
            ));
        }

        for q in &lesson.questions {
            self.total_questions += 1;
            if !self.question_ids.insert(q.id.clone()) {
                self.errors
                    .push(format!("重复的题目 ID: {}（{}）", q.id, file_name));
            }
            if q.node_id != lesson.id {
                self.errors.push(format!(
                    "题目 `{}` 的 node_id ({}) 与所属关卡 ({}) 不一致",
                    q.id, q.node_id, lesson.id
                ));
            }
            if q.phonetic.as_deref().unwrap_or("").trim().is_empty() {
                self.errors
                    .push(format!("题目 `{}` 缺少 phonetic 发音提示", q.id));
            }
            if q.speak_text.as_deref().unwrap_or("").trim().is_empty() {
                self.errors.push(format!("题目 `{}` 缺少 speak_text", q.id));
            }
            if q.speak_lang.trim().is_empty() {
                self.errors.push(format!("题目 `{}` 缺少 speak_lang", q.id));
            }
            match q.audio_key.as_deref() {
                Some(key) if !key.trim().is_empty() => {
                    if !self.audio_keys.insert(key.to_string()) {
                        self.errors
                            .push(format!("重复的 audio_key: {}（题目 `{}`）", key, q.id));
                    }
                    let file_part = key.strip_prefix("audio/").unwrap_or(key);
                    let audio_path = audio_dir.join(file_part);
                    if !audio_path.exists() {
                        missing_audio.push(format!("{} -> {}", q.id, audio_path.display()));
                    }
                }
                _ => self.errors.push(format!("题目 `{}` 缺少 audio_key", q.id)),
            }
            match q.prompt_audio_key.as_deref().filter(|k| !k.trim().is_empty()) {
                Some(key) => {
                    if !self.prompt_audio_keys.insert(key.to_string()) {
                        self.errors.push(format!(
                            "重复的 prompt_audio_key: {}（题目 `{}`）",
                            key, q.id
                        ));
                    }
                    let file_part = key.strip_prefix("audio/").unwrap_or(key);
                    let audio_path = audio_dir.join(file_part);
                    if !audio_path.exists() {
                        missing_audio.push(format!("{} -> {}", q.id, audio_path.display()));
                    }
                }
                None if !q.audio_only => {
                    missing_audio.push(format!("{} -> 缺少 prompt_audio_key（题干朗读音频）", q.id));
                }
                None => {}
            }
            let is_math = lesson.subject == edu_quest_core::Subject::Math;
            if is_math && !q.audio_only && q.play_after_answer {
                self.errors.push(format!(
                    "数学题 `{}` 的 play_after_answer 应为 false（作答后不再自动重念题干）",
                    q.id
                ));
            }
            if !is_math && !q.play_after_answer {
                self.errors.push(format!(
                    "非数学题 `{}` 的 play_after_answer 应为 true（保留作答后的标准发音）",
                    q.id
                ));
            }
            self.validate_explanation(q);
            self.validate_skill(lesson, q);
            self.validate_payload(q, audio_dir, missing_audio);
        }
    }

    fn validate_skill(&mut self, lesson: &Lesson, q: &edu_quest_core::Question) {
        if lesson.subject == edu_quest_core::Subject::Pinyin && q.skill.is_empty() {
            self.errors.push(format!(
                "拼音题 `{}` 缺少 skill 技能标签（如 pinyin:final:ang）",
                q.id
            ));
        }
        let mut seen = HashSet::new();
        for tag in &q.skill {
            if !seen.insert(tag.as_str()) {
                self.errors
                    .push(format!("题目 `{}` 的 skill 标签 `{}` 重复", q.id, tag));
            }
            if tag.trim().is_empty() || !tag.starts_with("pinyin:") {
                self.errors.push(format!(
                    "题目 `{}` 的 skill 标签 `{}` 应以 pinyin: 开头",
                    q.id, tag
                ));
                continue;
            }
            if !skill_tag_is_valid(tag) {
                self.errors
                    .push(format!("题目 `{}` 的 skill 标签 `{}` 不在词表内", q.id, tag));
            }
        }
    }

    fn validate_explanation(&mut self, q: &edu_quest_core::Question) {
        let explanation = q.explanation.trim();
        if explanation.is_empty() {
            self.errors
                .push(format!("题目 `{}` 缺少 explanation 讲解", q.id));
        } else {
            let len = explanation.chars().count();
            if !(40..=120).contains(&len) {
                self.errors.push(format!(
                    "题目 `{}` 的 explanation 长度 {} 字，应在 40–120 字之间",
                    q.id, len
                ));
            }
            let normalized = normalize_answer_text(explanation);
            if answer_texts(q)
                .iter()
                .any(|text| normalize_answer_text(text) == normalized)
            {
                self.errors.push(format!(
                    "题目 `{}` 的 explanation 不能只是重复选项或答案，需要讲清为什么",
                    q.id
                ));
            }
        }
        if let Some(hint) = q
            .mistake_hint
            .as_deref()
            .map(str::trim)
            .filter(|hint| !hint.is_empty())
        {
            let len = hint.chars().count();
            if len > 80 {
                self.errors.push(format!(
                    "题目 `{}` 的 mistake_hint 长度 {} 字，不宜超过 80 字",
                    q.id, len
                ));
            }
            if hint == explanation {
                self.errors.push(format!(
                    "题目 `{}` 的 mistake_hint 不应与 explanation 完全相同",
                    q.id
                ));
            }
        }
    }

    fn check_extra_audio_key(
        &mut self,
        qid: &str,
        key: &str,
        audio_dir: &Path,
        missing_audio: &mut Vec<String>,
    ) {
        let key = key.trim();
        if key.is_empty() {
            return;
        }
        if !self.audio_keys.insert(key.to_string()) {
            self.errors
                .push(format!("重复的 audio_key: {}（题目 `{}`）", key, qid));
        }
        let file_part = key.strip_prefix("audio/").unwrap_or(key);
        let audio_path = audio_dir.join(file_part);
        if !audio_path.exists() {
            missing_audio.push(format!("{} -> {}", qid, audio_path.display()));
        }
    }

    fn validate_payload(
        &mut self,
        q: &edu_quest_core::Question,
        audio_dir: &Path,
        missing_audio: &mut Vec<String>,
    ) {
        match &q.payload {
            QuestionPayload::MultipleChoice {
                options,
                correct_index,
                hint_visual,
                option_icons,
                sight_word,
                flash_ms,
                ..
            } => {
                if let Some(visual) = hint_visual {
                    validate_math_visual(&q.id, visual, &mut self.errors);
                }
                validate_option_icons(&q.id, options, option_icons.as_deref(), &mut self.errors);
                if let Some(word) = sight_word.as_deref() {
                    if word.trim().is_empty() {
                        self.errors
                            .push(format!("闪卡题 `{}` 的 sight_word 不能为空", q.id));
                    } else if options.get(*correct_index).map(String::as_str) != Some(word) {
                        self.errors.push(format!(
                            "闪卡题 `{}` 的 sight_word 必须等于正确选项",
                            q.id
                        ));
                    }
                    let ms = flash_ms.unwrap_or(1500);
                    if !(500..=5000).contains(&ms) {
                        self.errors.push(format!(
                            "闪卡题 `{}` 的 flash_ms ({}) 应在 500–5000 之间",
                            q.id, ms
                        ));
                    }
                } else if flash_ms.is_some() {
                    self.errors.push(format!(
                        "题目 `{}` 设置了 flash_ms 但缺少 sight_word",
                        q.id
                    ));
                }
                if options.len() < 2 {
                    self.errors
                        .push(format!("题目 `{}` 的选择题至少需要 2 个选项", q.id));
                }
                if *correct_index >= options.len() {
                    self.errors
                        .push(format!("题目 `{}` 的 correct_index 越界", q.id));
                }
                if has_duplicates(options) {
                    self.errors
                        .push(format!("题目 `{}` 的选项有重复", q.id));
                }
                if options.iter().any(|o| o.trim().is_empty()) {
                    self.errors
                        .push(format!("题目 `{}` 存在空选项", q.id));
                }
            }
            QuestionPayload::PinyinBuild {
                target_syllable,
                initials,
                medial,
                finals,
                tones,
                answer_initial,
                answer_medial,
                answer_final,
                answer_tone,
                ..
            } => {
                if target_syllable.trim().is_empty() {
                    self.errors
                        .push(format!("题目 `{}` 缺少 target_syllable", q.id));
                }
                if initials.is_empty() || finals.is_empty() || tones.is_empty() {
                    self.errors
                        .push(format!("题目 `{}` 的拼音候选项为空", q.id));
                }
                if has_duplicates(initials) || has_duplicates(finals) || has_duplicates(tones) {
                    self.errors
                        .push(format!("题目 `{}` 的拼音候选项有重复", q.id));
                }
                if !initials.contains(answer_initial)
                    || !finals.contains(answer_final)
                    || !tones.contains(answer_tone)
                {
                    self.errors
                        .push(format!("题目 `{}` 的拼音答案不在候选项中", q.id));
                }
                match (medial, answer_medial) {
                    (Some(options), Some(answer)) => {
                        if options.is_empty() {
                            self.errors
                                .push(format!("题目 `{}` 的介母候选项为空", q.id));
                        }
                        if has_duplicates(options) {
                            self.errors
                                .push(format!("题目 `{}` 的介母候选项有重复", q.id));
                        }
                        if !options.contains(answer) {
                            self.errors.push(format!(
                                "题目 `{}` 的介母答案 `{}` 不在候选项中",
                                q.id, answer
                            ));
                        }
                    }
                    (None, None) => {}
                    (Some(_), None) => self.errors.push(format!(
                        "题目 `{}` 设置了三拼介母候选项但缺少 answer_medial",
                        q.id
                    )),
                    (None, Some(_)) => self.errors.push(format!(
                        "题目 `{}` 设置了 answer_medial 但缺少 medial 候选项",
                        q.id
                    )),
                }
            }
            QuestionPayload::WordOrder {
                tokens,
                correct_order,
                ..
            } => {
                let unique: HashSet<_> = correct_order.iter().collect();
                if tokens.is_empty()
                    || correct_order.len() != tokens.len()
                    || unique.len() != tokens.len()
                    || correct_order.iter().any(|&i| i >= tokens.len())
                {
                    self.errors
                        .push(format!("题目 `{}` 的词块顺序答案不合法", q.id));
                }
            }
            QuestionPayload::MathInput {
                choices,
                answer,
                hint_visual,
                ..
            } => {
                if let Some(visual) = hint_visual {
                    validate_math_visual(&q.id, visual, &mut self.errors);
                }
                if choices.len() < 2 {
                    self.errors
                        .push(format!("题目 `{}` 的数学题至少需要 2 个选项", q.id));
                }
                if !choices.contains(answer) {
                    self.errors
                        .push(format!("题目 `{}` 的数学答案不在选项中", q.id));
                }
                if has_duplicates(choices) {
                    self.errors
                        .push(format!("题目 `{}` 的数学选项有重复", q.id));
                }
            }
            QuestionPayload::NumberLine {
                hint_visual,
                min,
                max,
                step,
                answer,
                start,
                ..
            } => {
                if let Some(visual) = hint_visual {
                    validate_math_visual(&q.id, visual, &mut self.errors);
                }
                if *min >= *max {
                    self.errors.push(format!(
                        "数轴题 `{}` 的 min ({}) 应小于 max ({})",
                        q.id, min, max
                    ));
                }
                if *step <= 0 {
                    self.errors
                        .push(format!("数轴题 `{}` 的 step ({}) 必须为正整数", q.id, step));
                } else {
                    let ticks = (*max - *min) / *step;
                    if (*max - *min) % *step != 0 || ticks > 25 {
                        self.errors.push(format!(
                            "数轴题 `{}` 的刻度不合法：应在 min..=max 内以 step={} 均分且不超过 26 个刻度",
                            q.id, step
                        ));
                    }
                }
                if *answer < *min || *answer > *max || (*answer - *min) % (*step).max(1) != 0 {
                    self.errors
                        .push(format!("数轴题 `{}` 的 answer ({}) 不在刻度上", q.id, answer));
                }
                if let Some(s) = start {
                    if *s < *min || *s > *max || (*s - *min) % (*step).max(1) != 0 {
                        self.errors
                            .push(format!("数轴题 `{}` 的 start ({}) 不在刻度上", q.id, s));
                    }
                }
            }
            QuestionPayload::MakeTen { left, right, .. } => {
                if *left < 5 || *left > 9 {
                    self.errors
                        .push(format!("凑十题 `{}` 的 left ({}) 应在 5..=9", q.id, left));
                }
                if *right < 2 || *right > 9 {
                    self.errors
                        .push(format!("凑十题 `{}` 的 right ({}) 应在 2..=9", q.id, right));
                }
                if *left + *right <= 10 || *left + *right >= 20 {
                    self.errors.push(format!(
                        "凑十题 `{}` 的 left + right ({}) 应在 11..=19 之间",
                        q.id,
                        left + right
                    ));
                }
                if 10 - *left >= *right {
                    self.errors.push(format!(
                        "凑十题 `{}` 需要从右边移走的数量必须小于 right",
                        q.id
                    ));
                }
            }
            QuestionPayload::ShapeChoice {
                svg,
                options,
                correct_index,
                option_icons,
                ..
            } => {
                if svg.len() > 8000 || !svg.contains("<svg") || !svg.contains("</svg>") {
                    self.errors.push(format!(
                        "图形题 `{}` 的 svg 必须是完整的内联 <svg>…</svg>（不超过 8000 字符）",
                        q.id
                    ));
                }
                validate_option_icons(&q.id, options, option_icons.as_deref(), &mut self.errors);
                if options.len() < 2 {
                    self.errors
                        .push(format!("图形题 `{}` 至少需要 2 个选项", q.id));
                }
                if *correct_index >= options.len() {
                    self.errors
                        .push(format!("图形题 `{}` 的 correct_index 越界", q.id));
                }
                if has_duplicates(options) {
                    self.errors.push(format!("图形题 `{}` 的选项有重复", q.id));
                }
                if options.iter().any(|o| o.trim().is_empty()) {
                    self.errors.push(format!("图形题 `{}` 存在空选项", q.id));
                }
            }
            QuestionPayload::ListeningChoice {
                options,
                correct_index,
                option_icons,
                ..
            } => {
                validate_option_icons(&q.id, options, option_icons.as_deref(), &mut self.errors);
                if !q.audio_only {
                    self.errors.push(format!(
                        "听力选择题 `{}` 必须设置 audio_only = true，否则作答前不会播放题目音频",
                        q.id
                    ));
                }
                if options.len() < 2 {
                    self.errors
                        .push(format!("题目 `{}` 的听力选择题至少需要 2 个选项", q.id));
                }
                if *correct_index >= options.len() {
                    self.errors
                        .push(format!("题目 `{}` 的 correct_index 越界", q.id));
                }
                if has_duplicates(options) {
                    self.errors
                        .push(format!("题目 `{}` 的选项有重复", q.id));
                }
                if options.iter().any(|o| o.trim().is_empty()) {
                    self.errors
                        .push(format!("题目 `{}` 存在空选项", q.id));
                }
            }
            QuestionPayload::ReadAloud {
                target_text,
                min_score,
                ..
            } => {
                if target_text.trim().is_empty() {
                    self.errors
                        .push(format!("跟读题 `{}` 缺少 target_text", q.id));
                }
                if q.speak_text.as_deref().map(str::trim) != Some(target_text.trim()) {
                    self.errors.push(format!(
                        "跟读题 `{}` 的 speak_text 必须与 target_text 一致",
                        q.id
                    ));
                }
                if !(1..=100).contains(min_score) {
                    self.errors.push(format!(
                        "跟读题 `{}` 的 min_score ({}) 必须在 1–100 之间",
                        q.id, min_score
                    ));
                }
                if q.audio_only {
                    self.errors.push(format!(
                        "跟读题 `{}` 的音频是示范朗读，不是题目本身，audio_only 应为 false",
                        q.id
                    ));
                }
            }
            QuestionPayload::StoryRead {
                title,
                audio_key,
                pages,
                question,
                ..
            } => {
                if title.trim().is_empty() {
                    self.errors
                        .push(format!("绘本题 `{}` 缺少 title", q.id));
                }
                if let Some(key) = audio_key.as_deref() {
                    self.check_extra_audio_key(&q.id, key, audio_dir, missing_audio);
                }
                if pages.is_empty() {
                    self.errors
                        .push(format!("绘本题 `{}` 至少需要一页", q.id));
                }
                for (pi, page) in pages.iter().enumerate() {
                    if page.text.trim().is_empty() {
                        self.errors.push(format!(
                            "绘本题 `{}` 的第 {} 页缺少 text",
                            q.id,
                            pi + 1
                        ));
                    }
                    if let Some(key) = page.audio_key.as_deref() {
                        self.check_extra_audio_key(&q.id, key, audio_dir, missing_audio);
                    }
                }
                if question.prompt.trim().is_empty() {
                    self.errors
                        .push(format!("绘本题 `{}` 缺少读后问题题干", q.id));
                }
                if question.options.len() < 2 {
                    self.errors.push(format!(
                        "绘本题 `{}` 的读后问题至少需要 2 个选项",
                        q.id
                    ));
                }
                if question.correct_index >= question.options.len() {
                    self.errors.push(format!(
                        "绘本题 `{}` 的读后问题答案越界",
                        q.id
                    ));
                }
                if has_duplicates(&question.options) {
                    self.errors.push(format!(
                        "绘本题 `{}` 的读后问题选项有重复",
                        q.id
                    ));
                }
                if question.options.iter().any(|o| o.trim().is_empty()) {
                    self.errors.push(format!(
                        "绘本题 `{}` 的读后问题存在空选项",
                        q.id
                    ));
                }
            }
            QuestionPayload::PinyinReading {
                passages,
                question,
                ..
            } => {
                if passages.is_empty() {
                    self.errors
                        .push(format!("注音短文题 `{}` 至少需要一篇短文", q.id));
                }
                for (pi, passage) in passages.iter().enumerate() {
                    if passage.lines.is_empty() {
                        self.errors.push(format!(
                            "注音短文题 `{}` 的第 {} 篇短文没有句子",
                            q.id,
                            pi + 1
                        ));
                    }
                    if let Some(key) = passage.audio_key.as_deref() {
                        self.check_extra_audio_key(&q.id, key, audio_dir, missing_audio);
                    }
                    for (li, line) in passage.lines.iter().enumerate() {
                        if line.hanzi.trim().is_empty() || line.pinyin.trim().is_empty() {
                            self.errors.push(format!(
                                "注音短文题 `{}` 第 {} 篇第 {} 句缺少汉字或拼音",
                                q.id,
                                pi + 1,
                                li + 1
                            ));
                        }
                        if let Some(key) = line.audio_key.as_deref() {
                            self.check_extra_audio_key(&q.id, key, audio_dir, missing_audio);
                        }
                    }
                }
                if question.prompt.trim().is_empty() {
                    self.errors
                        .push(format!("注音短文题 `{}` 缺少读后问题题干", q.id));
                }
                if question.options.len() < 2 {
                    self.errors.push(format!(
                        "注音短文题 `{}` 的读后问题至少需要 2 个选项",
                        q.id
                    ));
                }
                if question.correct_index >= question.options.len() {
                    self.errors
                        .push(format!("注音短文题 `{}` 的读后问题答案越界", q.id));
                }
                if has_duplicates(&question.options) {
                    self.errors
                        .push(format!("注音短文题 `{}` 的读后问题选项有重复", q.id));
                }
                if question.options.iter().any(|o| o.trim().is_empty()) {
                    self.errors
                        .push(format!("注音短文题 `{}` 的读后问题存在空选项", q.id));
                }
            }
            QuestionPayload::PassageReading {
                title,
                audio_key,
                lines,
                question,
                ..
            } => {
                if title.trim().is_empty() {
                    self.errors
                        .push(format!("短文阅读题 `{}` 缺少 title", q.id));
                }
                if let Some(key) = audio_key.as_deref() {
                    self.check_extra_audio_key(&q.id, key, audio_dir, missing_audio);
                }
                if lines.is_empty() {
                    self.errors
                        .push(format!("短文阅读题 `{}` 至少需要一句短文", q.id));
                }
                for (li, line) in lines.iter().enumerate() {
                    if line.hanzi.trim().is_empty() {
                        self.errors.push(format!(
                            "短文阅读题 `{}` 的第 {} 句缺少汉字",
                            q.id,
                            li + 1
                        ));
                    }
                    let pinyin = line.pinyin.trim();
                    if !pinyin.is_empty() {
                        let tokens: Vec<&str> = pinyin.split_whitespace().collect();
                        let hanzi_count = line
                            .hanzi
                            .chars()
                            .filter(|c| is_cjk_char(*c))
                            .count();
                        if tokens.len() != hanzi_count {
                            self.errors.push(format!(
                                "短文阅读题 `{}` 第 {} 句的拼音音节数（{}）与汉字字数（{}）不一致",
                                q.id,
                                li + 1,
                                tokens.len(),
                                hanzi_count
                            ));
                        }
                    }
                    if let Some(key) = line.audio_key.as_deref() {
                        self.check_extra_audio_key(&q.id, key, audio_dir, missing_audio);
                    }
                }
                if question.prompt.trim().is_empty() {
                    self.errors
                        .push(format!("短文阅读题 `{}` 缺少读后问题题干", q.id));
                }
                if question.options.len() < 2 {
                    self.errors.push(format!(
                        "短文阅读题 `{}` 的读后问题至少需要 2 个选项",
                        q.id
                    ));
                }
                if question.correct_index >= question.options.len() {
                    self.errors
                        .push(format!("短文阅读题 `{}` 的读后问题答案越界", q.id));
                }
                if has_duplicates(&question.options) {
                    self.errors
                        .push(format!("短文阅读题 `{}` 的读后问题选项有重复", q.id));
                }
                if question.options.iter().any(|o| o.trim().is_empty()) {
                    self.errors
                        .push(format!("短文阅读题 `{}` 的读后问题存在空选项", q.id));
                }
            }
            QuestionPayload::WordBuild {
                audio_word,
                tiles,
                answer,
                ..
            } => {
                if audio_word.trim().is_empty() {
                    self.errors
                        .push(format!("拼词题 `{}` 缺少 audio_word", q.id));
                }
                if tiles.is_empty() {
                    self.errors
                        .push(format!("拼词题 `{}` 没有字母磁贴", q.id));
                }
                if tiles.iter().any(|t| t.trim().is_empty()) {
                    self.errors
                        .push(format!("拼词题 `{}` 的字母磁贴有空项", q.id));
                }
                if answer.is_empty() {
                    self.errors
                        .push(format!("拼词题 `{}` 缺少 answer", q.id));
                }
                if answer.iter().any(|a| a.trim().is_empty()) {
                    self.errors
                        .push(format!("拼词题 `{}` 的 answer 有空项", q.id));
                }
                let available = multiset_counts(tiles);
                let need = multiset_counts(answer);
                for (tile, count) in &need {
                    if available.get(tile).copied().unwrap_or(0) < *count {
                        self.errors.push(format!(
                            "拼词题 `{}` 的 answer 含磁贴里没有（或数量不够）的字母 `{}`",
                            q.id, tile
                        ));
                    }
                }
            }
            QuestionPayload::TraceWrite {
                prompt,
                min_score,
                ..
            } => {
                if prompt.trim().is_empty() {
                    self.errors
                        .push(format!("描红题 `{}` 缺少 prompt", q.id));
                }
                if q.trace_char
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or("")
                    .is_empty()
                {
                    self.errors
                        .push(format!("描红题 `{}` 缺少 trace_char", q.id));
                }
                if !(1..=100).contains(min_score) {
                    self.errors.push(format!(
                        "描红题 `{}` 的 min_score ({}) 必须在 1–100 之间",
                        q.id, min_score
                    ));
                }
            }
        }
    }
}

const PINYIN_INITIALS: [&str; 23] = [
    "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "zh", "ch", "sh",
    "r", "z", "c", "s", "y", "w",
];

const PINYIN_FINALS: [&str; 24] = [
    "a", "o", "e", "i", "u", "ü", "ai", "ei", "ui", "ao", "ou", "iu", "ie", "üe", "er", "an",
    "en", "in", "un", "ün", "ang", "eng", "ing", "ong",
];

const PINYIN_WHOLES: [&str; 16] = [
    "zhi", "chi", "shi", "ri", "zi", "ci", "si", "yi", "wu", "yu", "ye", "yue", "yuan", "yin",
    "yun", "ying",
];

fn skill_tag_is_valid(tag: &str) -> bool {
    if matches!(
        tag,
        "pinyin:decode" | "pinyin:build" | "pinyin:listen" | "pinyin:read" | "pinyin:classify"
    ) {
        return true;
    }
    let parts: Vec<&str> = tag.split(':').collect();
    if parts.len() != 3 {
        return false;
    }
    match parts[1] {
        "initial" => PINYIN_INITIALS.contains(&parts[2]),
        "final" => PINYIN_FINALS.contains(&parts[2]),
        "whole" => PINYIN_WHOLES.contains(&parts[2]),
        "tone" => matches!(parts[2], "0" | "1" | "2" | "3" | "4"),
        "rule" => !parts[2].is_empty()
            && parts[2]
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        _ => false,
    }
}

fn multiset_counts(items: &[String]) -> BTreeMap<&str, usize> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for item in items {
        *counts.entry(item.as_str()).or_insert(0) += 1;
    }
    counts
}

fn validate_option_icons(
    qid: &str,
    options: &[String],
    icons: Option<&[String]>,
    errors: &mut Vec<String>,
) {
    if let Some(icons) = icons {
        if icons.len() != options.len() {
            errors.push(format!(
                "题目 `{}` 的 option_icons 数量（{}）与选项数量（{}）不一致",
                qid,
                icons.len(),
                options.len()
            ));
        }
        if icons.iter().any(|icon| icon.trim().is_empty()) {
            errors.push(format!("题目 `{}` 的 option_icons 有空项", qid));
        }
    }
}

fn is_cjk_char(ch: char) -> bool {
    matches!(ch, '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}')
}

fn has_duplicates<T: Eq + std::hash::Hash + Clone>(items: &[T]) -> bool {
    let mut seen = HashSet::new();
    items.iter().any(|item| !seen.insert(item.clone()))
}

fn normalize_answer_text(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !"，。！？!?、：:；;（）()“”\"'’‘".contains(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

fn answer_texts(q: &edu_quest_core::Question) -> Vec<String> {
    match &q.payload {
        QuestionPayload::MultipleChoice {
            options,
            correct_index,
            ..
        } => {
            let mut texts = options.clone();
            if let Some(answer) = options.get(*correct_index) {
                texts.push(answer.clone());
            }
            texts
        }
        QuestionPayload::ListeningChoice {
            options,
            correct_index,
            ..
        } => {
            let mut texts = options.clone();
            if let Some(answer) = options.get(*correct_index) {
                texts.push(answer.clone());
            }
            texts
        }
        QuestionPayload::PinyinBuild {
            target_syllable,
            answer_initial,
            answer_final,
            ..
        } => vec![
            target_syllable.clone(),
            answer_initial.clone(),
            answer_final.clone(),
        ],
        QuestionPayload::WordOrder {
            tokens,
            correct_order,
            ..
        } => {
            let ordered: Vec<&str> = correct_order
                .iter()
                .filter_map(|&i| tokens.get(i).map(String::as_str))
                .collect();
            let mut texts = tokens.clone();
            if !ordered.is_empty() {
                texts.push(ordered.join(""));
                texts.push(ordered.join(" "));
            }
            texts
        }
        QuestionPayload::MathInput {
            choices, answer, ..
        } => {
            let mut texts: Vec<String> = choices.iter().map(|c| c.to_string()).collect();
            texts.push(answer.to_string());
            texts
        }
        QuestionPayload::WordBuild { answer, .. } => {
            let mut texts = answer.clone();
            texts.push(answer.join(""));
            texts
        }
        QuestionPayload::ReadAloud { target_text, .. } => vec![target_text.clone()],
        QuestionPayload::PinyinReading { question, .. }
        | QuestionPayload::PassageReading { question, .. }
        | QuestionPayload::StoryRead { question, .. } => {
            let mut texts = question.options.clone();
            if let Some(answer) = question.options.get(question.correct_index) {
                texts.push(answer.clone());
            }
            texts
        }
        QuestionPayload::TraceWrite { .. } => q.trace_char.clone().into_iter().collect(),
        QuestionPayload::NumberLine { answer, .. } => vec![answer.to_string()],
        QuestionPayload::MakeTen { left, right, .. } => vec![
            (left + right).to_string(),
            "10".to_string(),
            right.to_string(),
        ],
        QuestionPayload::ShapeChoice {
            options,
            correct_index,
            ..
        } => {
            let mut texts = options.clone();
            if let Some(answer) = options.get(*correct_index) {
                texts.push(answer.clone());
            }
            texts
        }
    }
}

#[derive(Debug, Deserialize)]
struct SkeletonNode {
    id: String,
    subject: String,
    grade: u8,
    semester: u8,
    #[serde(default)]
    title: String,
    #[serde(default)]
    knowledge_points: Vec<String>,
}

fn subject_label(raw: &str) -> String {
    match raw {
        "pinyin" => "拼音".to_string(),
        "chinese" => "语文".to_string(),
        "english" => "英语".to_string(),
        "math" => "数学".to_string(),
        other => other.to_string(),
    }
}

fn load_skeleton(path: &Path) -> Result<Vec<SkeletonNode>, String> {
    let raw = fs::read_to_string(path)
        .map_err(|err| format!("无法读取骨架文件 `{}`: {}", path.display(), err))?;
    serde_json::from_str(&raw)
        .map_err(|err| format!("骨架文件 `{}` 解析失败: {}", path.display(), err))
}

fn print_coverage(
    skeleton: &[SkeletonNode],
    bank_lessons: &BTreeMap<String, usize>,
    warnings: &mut Vec<String>,
) {
    if skeleton.is_empty() {
        return;
    }
    let mut groups: BTreeMap<(u8, u8, String), (usize, usize)> = BTreeMap::new();
    let mut missing: Vec<&SkeletonNode> = Vec::new();
    let mut covered = 0usize;
    for node in skeleton {
        let key = (node.grade, node.semester, subject_label(&node.subject));
        let entry = groups.entry(key).or_insert((0, 0));
        entry.1 += 1;
        if bank_lessons.contains_key(&node.id) {
            entry.0 += 1;
            covered += 1;
        } else {
            missing.push(node);
        }
    }

    println!(
        "骨架覆盖率：{}/{} 个单元已有题目（骨架 {} 个单元）",
        covered,
        skeleton.len(),
        skeleton.len()
    );
    for ((grade, semester, subject), (done, total)) in &groups {
        println!(
            "  {}年级{}学期 {:<2}：{}/{}",
            grade,
            if *semester == 1 { "上" } else { "下" },
            subject,
            done,
            total
        );
    }
    if !missing.is_empty() {
        println!("骨架漏项（{} 个单元暂无题目）：", missing.len());
        for node in &missing {
            let kp_note = if node.knowledge_points.is_empty() {
                String::new()
            } else {
                format!("（知识点：{}）", node.knowledge_points.join("、"))
            };
            println!(
                "  - {} {}年级{}学期 {} {} {}",
                node.id,
                node.grade,
                if node.semester == 1 { "上" } else { "下" },
                subject_label(&node.subject),
                node.title,
                kp_note
            );
        }
        warnings.push(format!("骨架中有 {} 个单元尚未出题", missing.len()));
    }

    let skeleton_ids: HashSet<&str> = skeleton.iter().map(|n| n.id.as_str()).collect();
    let extra: Vec<&String> = bank_lessons
        .keys()
        .filter(|id| !skeleton_ids.contains(id.as_str()))
        .collect();
    if !extra.is_empty() {
        println!("题库中不在骨架内的关卡（{} 个）：", extra.len());
        for id in extra {
            println!("  - {}", id);
        }
    }
}

fn validate_hanzi(dir: &Path) -> Result<String, Vec<String>> {
    let expected_stage = [(1u8, 1600usize), (2, 900), (3, 500)];
    let expected_cum_r = [1600usize, 2500, 3000];
    let expected_cum_w = [800usize, 1600, 2500];
    let mut errors: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut all: Vec<(String, u8, u8)> = Vec::new();

    for (stage, expected) in expected_stage {
        let path = dir.join(format!("stage{stage}.json"));
        let raw = match fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(err) => {
                errors.push(format!("无法读取字表 `{}`: {}", path.display(), err));
                continue;
            }
        };
        let value: Value = match serde_json::from_str(&raw) {
            Ok(value) => value,
            Err(err) => {
                errors.push(format!("字表 `{}` JSON 解析失败: {}", path.display(), err));
                continue;
            }
        };
        let items = match value.as_array() {
            Some(items) => items,
            None => {
                errors.push(format!("字表 `{}` 顶层必须是数组", path.display()));
                continue;
            }
        };
        if items.len() != expected {
            errors.push(format!(
                "学段 {} 字数 {}，应为 {}",
                stage,
                items.len(),
                expected
            ));
        }
        for item in items {
            let c = item.get("c").and_then(|v| v.as_str()).unwrap_or("");
            if c.chars().count() != 1 || !('一'..='鿿').contains(&c.chars().next().unwrap_or(' ')) {
                errors.push(format!("学段 {} 存在非法汉字 `{}`", stage, c));
            }
            if !seen.insert(c.to_string()) {
                errors.push(format!("汉字 `{}` 重复出现", c));
            }
            let py = item.get("py").and_then(|v| v.as_str()).unwrap_or("").trim();
            if py.is_empty() {
                errors.push(format!("汉字 `{}` 缺少拼音 py", c));
            }
            let strokes = item.get("strokes").and_then(|v| v.as_u64()).unwrap_or(0);
            if !(1..=30).contains(&strokes) {
                errors.push(format!("汉字 `{}` 笔画数异常: {}", c, strokes));
            }
            let words = item.get("words").and_then(|v| v.as_array());
            match words {
                Some(words) if !words.is_empty() => {
                    for w in words {
                        let word = w.as_str().unwrap_or("");
                        if word.chars().count() != 2 || !word.contains(c) {
                            errors.push(format!("汉字 `{}` 的组词 `{}` 必须是含本字的二字词", c, word));
                        }
                    }
                }
                _ => errors.push(format!("汉字 `{}` 缺少 words 组词", c)),
            }
            let sr = item.get("stage_r").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
            let sw = item.get("stage_w").and_then(|v| v.as_u64()).unwrap_or(255) as u8;
            if sr != stage {
                errors.push(format!("汉字 `{}` 的 stage_r ({}) 与所在学段 {} 不一致", c, sr, stage));
            }
            if sw > 3 || (sw > 0 && sw < sr) {
                errors.push(format!("汉字 `{}` 的 stage_w ({}) 不合法（会写必须不早于认识）", c, sw));
            }
            all.push((c.to_string(), sr, sw));
        }
    }

    if errors.is_empty() {
        for i in 0..3 {
            let stage = (i + 1) as u8;
            let r = all.iter().filter(|(_, sr, _)| *sr <= stage).count();
            let w = all
                .iter()
                .filter(|(_, _, sw)| *sw > 0 && *sw <= stage)
                .count();
            if r != expected_cum_r[i] {
                errors.push(format!(
                    "学段 {} 累计认识 {} 字，应为 {}",
                    stage, r, expected_cum_r[i]
                ));
            }
            if w != expected_cum_w[i] {
                errors.push(format!(
                    "学段 {} 累计会写 {} 字，应为 {}",
                    stage, w, expected_cum_w[i]
                ));
            }
        }
        // 会写 ⊆ 认识：不认识的字不可能出现会写阶段。
        if all.iter().any(|(_, sr, sw)| *sw > 0 && *sw < *sr) {
            errors.push("存在会写阶段早于认识阶段的字".to_string());
        }
    }

    if errors.is_empty() {
        Ok(format!(
            "汉字字表校验通过：学段一/二/三 = 1600/2500/3000 认识，800/1600/2500 会写，无重复字"
        ))
    } else {
        Err(errors)
    }
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(err) => {
            eprintln!("参数错误: {}", err);
            process::exit(1);
        }
    };

    let audio_dir = args
        .audio_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from("assets/audio"));

    let mut bank_files: Vec<PathBuf> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut skeleton_path = args.skeleton.clone();

    if let Some(dir) = &args.all_dir {
        let mut found = Vec::new();
        if let Err(err) = collect_json_files(dir, &mut found) {
            eprintln!("{}", err);
            process::exit(1);
        }
        for path in found {
            let raw = match fs::read_to_string(&path) {
                Ok(raw) => raw,
                Err(err) => {
                    errors.push(format!("无法读取 `{}`: {}", path.display(), err));
                    continue;
                }
            };
            let value: Value = match serde_json::from_str(&raw) {
                Ok(value) => value,
                Err(err) => {
                    errors.push(format!("JSON 解析失败 `{}`: {}", path.display(), err));
                    continue;
                }
            };
            if looks_like_metadata(&path, &value) {
                if path.file_name().and_then(|n| n.to_str()) == Some("kg_skeleton.json")
                    && skeleton_path.is_none()
                {
                    skeleton_path = Some(path);
                }
                continue;
            }
            bank_files.push(path);
        }
        if skeleton_path.is_none() {
            let candidate = dir.join("kg_skeleton.json");
            if candidate.exists() {
                skeleton_path = Some(candidate);
            }
        }
    }
    bank_files.extend(args.paths.iter().cloned());

    let mut validator = Validator::new();
    let mut missing_audio: Vec<String> = Vec::new();
    let mut bank_lessons: BTreeMap<String, usize> = BTreeMap::new();
    let mut parsed_files = 0usize;

    for path in &bank_files {
        let raw = match fs::read_to_string(path) {
            Ok(raw) => raw,
            Err(err) => {
                errors.push(format!("无法读取题库文件 `{}`: {}", path.display(), err));
                continue;
            }
        };
        let lessons = match load_lessons_from_json(&raw) {
            Ok(lessons) => lessons,
            Err(err) => {
                errors.push(format!("题库 `{}` 解析失败: {}", path.display(), err));
                continue;
            }
        };
        parsed_files += 1;
        for lesson in &lessons {
            bank_lessons.insert(lesson.id.clone(), lesson.questions.len());
            validator.validate_lesson(path, lesson, &audio_dir, &mut missing_audio);
        }
    }

    errors.extend(validator.errors.drain(..));

    if !missing_audio.is_empty() {
        let preview: Vec<&String> = missing_audio.iter().take(3).collect();
        eprintln!(
            "警告：{} 道题的音频文件暂缺（缺失仅告警，可用 scripts/generate_audio.py 后补），例如：{}",
            missing_audio.len(),
            preview
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("；")
        );
    }

    let mut coverage_warnings = Vec::new();
    if let Some(path) = &skeleton_path {
        match load_skeleton(path) {
            Ok(skeleton) => {
                println!("已加载骨架：{}（{} 个单元）", path.display(), skeleton.len());
                print_coverage(&skeleton, &bank_lessons, &mut coverage_warnings);
            }
            Err(err) => errors.push(err),
        }
    } else if args.all_dir.is_some() {
        println!("提示：未找到课程骨架 JSON，跳过覆盖率报告（可传入 --skeleton）");
    }

    if let Some(dir) = &args.hanzi_dir {
        match validate_hanzi(dir) {
            Ok(summary) => println!("{}", summary),
            Err(hanzi_errors) => errors.extend(hanzi_errors),
        }
    }

    if !errors.is_empty() {
        eprintln!("校验发现 {} 个错误：", errors.len());
        for err in &errors {
            eprintln!("  - {}", err);
        }
        for warn in &validator.warnings {
            eprintln!("警告：{}", warn);
        }
        process::exit(1);
    }

    println!(
        "校验通过：{} 个题库文件，{} 个微关卡，共 {} 道题；{} 条告警（音频暂缺 {} 道）",
        parsed_files,
        validator.total_lessons,
        validator.total_questions,
        missing_audio.len() + coverage_warnings.len(),
        missing_audio.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use edu_quest_core::{Question, Subject};

    fn sample_question(id: &str, payload: QuestionPayload) -> Question {
        Question {
            id: id.to_string(),
            node_id: "g1_s1_math_01".to_string(),
            speak_text: Some("测试".to_string()),
            speak_lang: "zh-CN".to_string(),
            phonetic: Some("提示".to_string()),
            audio_key: Some(format!("audio/{}.mp3", id)),
            prompt_audio_key: None,
            audio_only: false,
            hint_after_answer: true,
            play_after_answer: true,
            payload,
            explanation: "这是一段用于单元测试的示例讲解文字，说明答案的来历并带上一句好记的小窍门，长度足够通过校验。".to_string(),
            mistake_hint: None,
            hanzi: None,
            trace_char: None,
            skill: Vec::new(),
        }
    }

    #[test]
    fn detects_duplicate_options_and_out_of_range_answer() {
        let mut validator = Validator::new();
        let lesson = Lesson {
            id: "g1_s1_math_01".to_string(),
            subject: Subject::Math,
            grade: 1,
            semester: 1,
            title: "测试".to_string(),
            subtitle: "测试".to_string(),
            xp: 25,
            path_order: None,
            questions: vec![
                sample_question(
                    "q1",
                    QuestionPayload::MultipleChoice {
                        prompt: "p".to_string(),
                        hint_emoji: None,
                        hint_visual: None,
                        option_icons: None,
                        sight_word: None,
                        flash_ms: None,
                        dialogue: None,
                        passage: None,
                        options: vec!["a".into(), "a".into()],
                        correct_index: 5,
                    },
                ),
                sample_question(
                    "q1",
                    QuestionPayload::MathInput {
                        prompt: "p".to_string(),
                        hint_visual: None,
                        choices: vec![1, 1],
                        answer: 2,
                    },
                ),
            ],
        };
        let mut missing = Vec::new();
        validator.validate_lesson(
            Path::new("g1_s1.json"),
            &lesson,
            Path::new("assets/audio"),
            &mut missing,
        );
        let joined = validator.errors.join("\n");
        assert!(joined.contains("correct_index 越界"));
        assert!(joined.contains("选项有重复"));
        assert!(joined.contains("重复的题目 ID"));
        assert!(joined.contains("数学答案不在选项中"));
        assert!(joined.contains("数学选项有重复"));
    }

    #[test]
    fn rejects_missing_short_or_repeated_explanation() {
        let mut validator = Validator::new();
        let mut short = sample_question(
            "q1",
            QuestionPayload::MultipleChoice {
                prompt: "p".to_string(),
                hint_emoji: None,
                hint_visual: None,
                option_icons: None,
                sight_word: None,
                flash_ms: None,
                dialogue: None,
                passage: None,
                options: vec!["日".into(), "月".into()],
                correct_index: 0,
            },
        );
        short.explanation = "太短".to_string();
        let mut repeated = sample_question(
            "q2",
            QuestionPayload::MultipleChoice {
                prompt: "p".to_string(),
                hint_emoji: None,
                hint_visual: None,
                option_icons: None,
                sight_word: None,
                flash_ms: None,
                dialogue: None,
                passage: None,
                options: vec!["日".into(), "月".into()],
                correct_index: 0,
            },
        );
        repeated.explanation = "日".to_string();
        let mut blank = sample_question(
            "q3",
            QuestionPayload::MultipleChoice {
                prompt: "p".to_string(),
                hint_emoji: None,
                hint_visual: None,
                option_icons: None,
                sight_word: None,
                flash_ms: None,
                dialogue: None,
                passage: None,
                options: vec!["日".into(), "月".into()],
                correct_index: 0,
            },
        );
        blank.explanation = "   ".to_string();
        blank.mistake_hint = Some("   ".to_string());
        let lesson = Lesson {
            id: "g1_s1_math_01".to_string(),
            subject: Subject::Math,
            grade: 1,
            semester: 1,
            title: "测试".to_string(),
            subtitle: "测试".to_string(),
            xp: 25,
            path_order: None,
            questions: vec![short, repeated, blank],
        };
        let mut missing = Vec::new();
        validator.validate_lesson(
            Path::new("g1_s1.json"),
            &lesson,
            Path::new("assets/audio"),
            &mut missing,
        );
        let joined = validator.errors.join("\n");
        assert!(joined.contains("缺少 explanation"));
        assert!(joined.contains("应在 40–120 字之间"));
        assert!(joined.contains("不能只是重复选项或答案"));
    }

    #[test]
    fn accepts_valid_pinyin_and_word_order() {
        let mut validator = Validator::new();
        let mut sample_q1 = sample_question(
            "q1",
            QuestionPayload::PinyinBuild {
                        prompt: "p".to_string(),
                        target_syllable: "mā".to_string(),
                        hint_emoji: None,
                        initials: vec!["m".into(), "b".into()],
                        medial: None,
                        finals: vec!["a".into(), "o".into()],
                        tones: vec![1, 2],
                        answer_initial: "m".into(),
                        answer_medial: None,
                        answer_final: "a".into(),
                        answer_tone: 1,
                    },
        );
        sample_q1.skill = vec!["pinyin:build".into()];
        let mut sample_q2 = sample_question(
            "q2",
            QuestionPayload::WordOrder {
                prompt: "p".to_string(),
                tokens: vec!["a".into(), "b".into()],
                correct_order: vec![1, 0],
            },
        );
        sample_q2.skill = vec!["pinyin:build".into()];
        let lesson = Lesson {
            id: "g1_s1_math_01".to_string(),
            subject: Subject::Pinyin,
            grade: 1,
            semester: 1,
            title: "测试".to_string(),
            subtitle: "测试".to_string(),
            xp: 25,
            path_order: None,
            questions: vec![sample_q1, sample_q2],
        };
        let mut missing = Vec::new();
        validator.validate_lesson(
            Path::new("g1_s1.json"),
            &lesson,
            Path::new("assets/audio"),
            &mut missing,
        );
        assert!(validator.errors.is_empty(), "{:?}", validator.errors);
    }

    #[test]
    fn validates_word_build_tiles_and_option_icons() {
        let mut validator = Validator::new();
        let mut good_lesson = Lesson {
            id: "g1_s1_math_01".to_string(),
            subject: Subject::English,
            grade: 1,
            semester: 1,
            title: "测试".to_string(),
            subtitle: "测试".to_string(),
            xp: 25,
            path_order: None,
            questions: vec![sample_question(
                "q1",
                QuestionPayload::WordBuild {
                    prompt: "拼一拼".to_string(),
                    audio_word: "cat".to_string(),
                    tiles: vec!["c".into(), "a".into(), "t".into(), "m".into()],
                    answer: vec!["c".into(), "a".into(), "t".into()],
                    picture_emoji: Some("🐱".to_string()),
                },
            )],
        };
        let mut missing = Vec::new();
        validator.validate_lesson(
            Path::new("g1_s1.json"),
            &good_lesson,
            Path::new("assets/audio"),
            &mut missing,
        );
        assert!(validator.errors.is_empty(), "{:?}", validator.errors);

        let mut validator = Validator::new();
        good_lesson.questions = vec![
            sample_question(
                "q1",
                QuestionPayload::WordBuild {
                    prompt: "拼一拼".to_string(),
                    audio_word: "cat".to_string(),
                    tiles: vec!["c".into(), "a".into()],
                    answer: vec!["c".into(), "a".into(), "t".into()],
                    picture_emoji: None,
                },
            ),
            sample_question(
                "q2",
                QuestionPayload::ListeningChoice {
                    prompt: "听一听".to_string(),
                    hint_emoji: None,
                    option_icons: Some(vec!["🐱".into()]),
                    options: vec!["cat".into(), "dog".into()],
                    correct_index: 0,
                },
            ),
            sample_question(
                "q3",
                QuestionPayload::MultipleChoice {
                    prompt: "看单词".to_string(),
                    hint_emoji: None,
                    hint_visual: None,
                    option_icons: None,
                    sight_word: Some("said".into()),
                    flash_ms: Some(1500),
                    dialogue: None,
                    passage: None,
                    options: vec!["said".into(), "sad".into(), "side".into()],
                    correct_index: 1,
                },
            ),
        ];
        good_lesson.questions[0].audio_only = true;
        good_lesson.questions[1].audio_only = true;
        validator.validate_lesson(
            Path::new("g1_s1.json"),
            &good_lesson,
            Path::new("assets/audio"),
            &mut missing,
        );
        let joined = validator.errors.join("\n");
        assert!(joined.contains("数量不够"), "{}", joined);
        assert!(joined.contains("option_icons 数量"), "{}", joined);
        assert!(joined.contains("sight_word 必须等于正确选项"), "{}", joined);
    }

    #[test]
    fn validates_number_line_make_ten_and_shape_choice_payloads() {
        let mut validator = Validator::new();
        let mut nl = sample_question(
            "q_nl",
            QuestionPayload::NumberLine {
                prompt: "p".to_string(),
                hint_visual: None,
                min: 5,
                max: 5,
                step: 0,
                answer: 9,
                start: Some(99),
            },
        );
        nl.play_after_answer = false;
        let mut mt = sample_question(
            "q_mt",
            QuestionPayload::MakeTen {
                prompt: "p".to_string(),
                left: 2,
                right: 3,
                emoji: None,
            },
        );
        mt.play_after_answer = false;
        let mut sh = sample_question(
            "q_sh",
            QuestionPayload::ShapeChoice {
                prompt: "p".to_string(),
                svg: "<div>no</div>".to_string(),
                option_icons: None,
                options: vec!["a".into()],
                correct_index: 3,
            },
        );
        sh.play_after_answer = false;
        let lesson = Lesson {
            id: "g1_s1_math_01".to_string(),
            subject: Subject::Math,
            grade: 1,
            semester: 1,
            title: "测试".to_string(),
            subtitle: "测试".to_string(),
            xp: 25,
            path_order: Some(1),
            questions: vec![nl, mt, sh],
        };
        let mut missing = Vec::new();
        validator.validate_lesson(
            Path::new("g1_s1.json"),
            &lesson,
            Path::new("assets/audio"),
            &mut missing,
        );
        let joined = validator.errors.join("\n");
        assert!(joined.contains("min (5) 应小于 max (5)"), "{}", joined);
        assert!(joined.contains("step (0) 必须为正整数"), "{}", joined);
        assert!(joined.contains("凑十题 `q_mt` 的 left (2) 应在 5..=9"), "{}", joined);
        assert!(joined.contains("svg 必须是完整的内联"), "{}", joined);
        assert!(joined.contains("图形题 `q_sh` 的 correct_index 越界"), "{}", joined);
    }
}

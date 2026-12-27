use std::collections::HashSet;
use std::env;
use std::fs;
use std::process;

use edu_quest_core::{load_lessons_from_json, QuestionPayload};

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "assets/curriculum/g1_s1.json".to_string());

    let raw = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("无法读取题库文件 `{}`: {}", path, err);
            process::exit(1);
        }
    };

    let lessons = match load_lessons_from_json(&raw) {
        Ok(data) => data,
        Err(err) => {
            eprintln!("JSON 解析失败: {}", err);
            process::exit(1);
        }
    };

    let mut errors = Vec::new();
    let mut lesson_ids = HashSet::new();
    let mut question_ids = HashSet::new();
    let mut total_questions = 0usize;

    for lesson in &lessons {
        if !lesson_ids.insert(&lesson.id) {
            errors.push(format!("重复的关卡 ID: {}", lesson.id));
        }
        if lesson.questions.is_empty() {
            errors.push(format!("关卡 `{}` 没有题目", lesson.id));
        }
        for q in &lesson.questions {
            total_questions += 1;
            if !question_ids.insert(&q.id) {
                errors.push(format!("重复的题目 ID: {}", q.id));
            }
            if q.node_id != lesson.id {
                errors.push(format!(
                    "题目 `{}` 的 node_id ({}) 与所属关卡 ({}) 不一致",
                    q.id, q.node_id, lesson.id
                ));
            }
            if q.phonetic.as_deref().unwrap_or("").trim().is_empty() {
                errors.push(format!("题目 `{}` 缺少 phonetic 发音提示", q.id));
            }
            match &q.payload {
                QuestionPayload::MultipleChoice {
                    options,
                    correct_index,
                    ..
                } => {
                    if *correct_index >= options.len() {
                        errors.push(format!("题目 `{}` 的 correct_index 越界", q.id));
                    }
                }
                QuestionPayload::PinyinBuild {
                    initials,
                    finals,
                    tones,
                    answer_initial,
                    answer_final,
                    answer_tone,
                    ..
                } => {
                    if !initials.contains(answer_initial)
                        || !finals.contains(answer_final)
                        || !tones.contains(answer_tone)
                    {
                        errors.push(format!("题目 `{}` 的拼音答案不在候选项中", q.id));
                    }
                }
                QuestionPayload::WordOrder {
                    tokens,
                    correct_order,
                    ..
                } => {
                    let unique: HashSet<_> = correct_order.iter().collect();
                    if correct_order.len() != tokens.len()
                        || unique.len() != tokens.len()
                        || correct_order.iter().any(|&i| i >= tokens.len())
                    {
                        errors.push(format!("题目 `{}` 的词块顺序答案不合法", q.id));
                    }
                }
                QuestionPayload::MathInput {
                    choices, answer, ..
                } => {
                    if !choices.contains(answer) {
                        errors.push(format!("题目 `{}` 的数学答案不在选项中", q.id));
                    }
                }
            }
        }
    }

    if !errors.is_empty() {
        eprintln!("校验发现 {} 个问题：", errors.len());
        for err in errors {
            eprintln!("  - {}", err);
        }
        process::exit(1);
    }

    println!(
        "校验通过：{} 个微关卡，共 {} 道题（文件：{}）",
        lessons.len(),
        total_questions,
        path
    );
}

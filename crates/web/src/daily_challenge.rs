use std::collections::BTreeSet;

use dioxus::prelude::*;
use edu_quest_core::{
    DailyChallengeRecord, Lesson, Question, Subject, CHALLENGE_QUESTIONS,
};
use gloo_storage::{LocalStorage, Storage};

pub const CHALLENGE_KEY: &str = "starsprout_daily_challenge_v1";
/// 每日挑战关卡 id 前缀：既不是 `review_` 复习关，也不对应世界地图节点。
pub const CHALLENGE_PREFIX: &str = "daily_challenge_";

/// 四科顺序：抽题时按这个顺序轮流取，尽量让各科题目混合。
const SUBJECTS: [Subject; 4] = [
    Subject::Pinyin,
    Subject::Chinese,
    Subject::English,
    Subject::Math,
];

pub fn load_record() -> DailyChallengeRecord {
    LocalStorage::get(CHALLENGE_KEY).unwrap_or_default()
}

pub fn save_record(record: &DailyChallengeRecord) {
    let _ = LocalStorage::set(CHALLENGE_KEY, record);
}

pub fn challenge_lesson_id(day: &str) -> String {
    format!("{CHALLENGE_PREFIX}{day}")
}

/// 收集某一科的全部题目（按题目 id 去重）并用 rng 洗牌。
fn subject_pool(
    lessons: &[Lesson],
    subject: Subject,
    rng: &mut impl FnMut(usize) -> usize,
) -> Vec<Question> {
    let mut seen = BTreeSet::new();
    let mut pool: Vec<Question> = Vec::new();
    for lesson in lessons.iter().filter(|l| l.subject == subject) {
        for q in &lesson.questions {
            if seen.insert(q.id.clone()) {
                pool.push(q.clone());
            }
        }
    }
    for i in (1..pool.len()).rev() {
        let j = rng(i + 1) % (i + 1);
        pool.swap(i, j);
    }
    pool
}

/// 从四科题库随机抽最多 `CHALLENGE_QUESTIONS` 题：四科轮流抽以尽量混合，
/// 某科没题目时自动跳过；所有题库为空时返回空列表，由调用方提示，不 panic。
pub fn draw_challenge_questions(
    lessons: &[Lesson],
    mut rng: impl FnMut(usize) -> usize,
) -> Vec<Question> {
    let mut pools: Vec<Vec<Question>> = Vec::new();
    for subject in SUBJECTS {
        pools.push(subject_pool(lessons, subject, &mut rng));
    }
    let mut questions: Vec<Question> = Vec::new();
    while questions.len() < CHALLENGE_QUESTIONS {
        let mut drew_any = false;
        for pool in pools.iter_mut() {
            if let Some(q) = pool.pop() {
                questions.push(q);
                drew_any = true;
                if questions.len() >= CHALLENGE_QUESTIONS {
                    break;
                }
            }
        }
        if !drew_any {
            break;
        }
    }
    let count = questions.len();
    for i in (1..count).rev() {
        let j = rng(i + 1) % (i + 1);
        questions.swap(i, j);
    }
    questions
}

/// 生成今天的每日挑战关卡（混合四科、最多 10 题）；抽不到题时返回 None。
pub fn build_challenge_lesson(
    lessons: &[Lesson],
    day: &str,
    rng: impl FnMut(usize) -> usize,
) -> Option<Lesson> {
    let questions = draw_challenge_questions(lessons, rng);
    if questions.is_empty() {
        return None;
    }
    let first_id = &questions[0].id;
    let subject = lessons
        .iter()
        .find_map(|l| {
            l.questions
                .iter()
                .any(|q| &q.id == first_id)
                .then_some(l.subject)
        })
        .unwrap_or(Subject::Pinyin);
    let total = questions.len();
    Some(Lesson {
        id: challenge_lesson_id(day),
        subject,
        grade: 1,
        semester: 1,
        title: "每日挑战 · 四科混合".to_string(),
        subtitle: format!(
            "拼音 / 语文 / 英语 / 数学随机抽 {total} 题，正确率 ≥90% 三星、≥70% 两星"
        ),
        xp: 0,
        path_order: None,
        questions,
    })
}

/// 首页「⚡ 每日挑战」入口卡片：显示今日是否已完成、最近成绩与连续天数和开始按钮。
#[component]
pub fn DailyChallengeCard(
    today: String,
    record: DailyChallengeRecord,
    available: usize,
    on_start: EventHandler<()>,
) -> Element {
    let completed = record.completed_on(&today);
    let streak = record.current_streak(&today);
    let has_last = record.last_total > 0;
    rsx! {
        div { class: "rounded-3xl border-2 border-orange-200 bg-gradient-to-r from-orange-50 via-amber-50 to-white p-5 space-y-3",
            div { class: "flex items-center justify-between gap-2 flex-wrap",
                div {
                    div { class: "text-xs font-extrabold text-orange-500", "⚡ 每日挑战" }
                    div { class: "text-lg font-extrabold text-slate-800",
                        if completed { "今日已完成" } else { "今天来一场四科混合挑战" }
                    }
                }
                span { class: "px-2.5 py-1 rounded-xl bg-white border-2 border-orange-200 text-orange-500 text-xs font-extrabold",
                    if streak > 0 { "🔥 连续 {streak} 天" } else { "✨ 从今天开始" }
                }
            }
            div { class: "text-xs font-bold text-slate-500 leading-relaxed",
                "从拼音、语文、英语、数学的所有题目里随机抽 {CHALLENGE_QUESTIONS} 题，每天 1 次；连续完成可以累积🔥天数，挑战不影响世界地图解锁。"
            }
            if completed {
                div { class: "flex flex-wrap items-center gap-2 text-xs font-extrabold",
                    span { class: "px-2.5 py-1 rounded-xl bg-emerald-50 text-[#46a302]", "✅ 今日已完成" }
                    span { class: "px-2.5 py-1 rounded-xl bg-amber-50 text-amber-500",
                        for i in 1..=3u8 {
                            if i <= record.last_stars { "★" } else { "☆" }
                        }
                        " {record.last_accuracy}% · 答对 {record.last_correct}/{record.last_total}"
                    }
                    if record.longest_streak > streak {
                        span { class: "px-2.5 py-1 rounded-xl bg-slate-100 text-slate-500", "最长连续 {record.longest_streak} 天" }
                    }
                }
                div { class: "text-xs font-bold text-slate-400", "今天的挑战已经完成啦，明天再来刷新连续天数！" }
            } else {
                div { class: "flex items-center justify-between gap-3 flex-wrap",
                    if has_last {
                        div { class: "text-xs font-bold text-slate-500",
                            "上次成绩：答对 {record.last_correct}/{record.last_total} · 正确率 {record.last_accuracy}%"
                        }
                    }
                    button {
                        class: if available == 0 {
                            "px-5 py-2.5 rounded-2xl bg-slate-200 text-slate-500 font-extrabold text-sm cursor-not-allowed"
                        } else {
                            "px-5 py-2.5 rounded-2xl bg-[#ff9600] text-white font-extrabold text-sm border-b-4 border-[#d67c00] cursor-pointer"
                        },
                        disabled: available == 0,
                        onclick: move |_| on_start.call(()),
                        if available == 0 { "题库暂时没有题目" } else { "开始挑战 →" }
                    }
                }
            }
        }
    }
}

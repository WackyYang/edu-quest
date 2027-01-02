use std::collections::{BTreeMap, BTreeSet};

use dioxus::prelude::*;
use edu_quest_core::{Lesson, Subject};

use crate::hanzi::{
    HanziStore, STAGE1_RECOGNITION_CHARS, STAGE1_WRITING_CHARS, STAGE2_RECOGNITION_CHARS,
    STAGE2_WRITING_CHARS, STAGE3_RECOGNITION_CHARS, STAGE3_WRITING_CHARS,
};
use crate::mastery::MasteryStore;
use crate::mistakes::{self, MistakeBook};
use crate::motivation::{self, LearningStats};
use crate::quest;

/// 一周的日期区间（周一 ~ 周日，YYYY-MM-DD）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekRange {
    pub start: String,
    pub end: String,
}

impl WeekRange {
    pub fn contains(&self, date: &str) -> bool {
        !date.is_empty() && !self.start.is_empty() && date >= self.start.as_str() && date <= self.end.as_str()
    }
}

/// 以 `today` 为基准，返回 `weeks_ago` 周前那一周的周一 ~ 周日（0 = 本周，1 = 上周）。
pub fn week_range(today: &str, weeks_ago: u32) -> WeekRange {
    let today = if today.is_empty() {
        motivation::local_today()
    } else {
        today.to_string()
    };
    let Some((y, m, d)) = motivation::parse_date(&today) else {
        return WeekRange {
            start: String::new(),
            end: String::new(),
        };
    };
    let days = motivation::days_from_civil(y, m, d);
    // 周一为 0：周日的 (days + 4) % 7 = 0，所以周一是 (days + 3) % 7 = 0。
    let monday = days - (days + 3).rem_euclid(7) - 7 * i64::from(weeks_ago);
    WeekRange {
        start: motivation::civil_from_days(monday),
        end: motivation::civil_from_days(monday + 6),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubjectStat {
    pub subject: Subject,
    pub answered: u32,
    pub correct: u32,
    /// 已掌握（至少答对过一次）的题目数。
    pub mastered: u32,
    /// 该学科题库总题数。
    pub total_questions: u32,
    /// 错题本里该学科当前的错题数。
    pub book_count: u32,
    /// 本周该学科答错次数（含重复）。
    pub week_wrongs: u32,
    /// 本周该学科错过的不同题目数。
    pub week_wrong_questions: u32,
}

impl SubjectStat {
    pub fn accuracy(&self) -> u32 {
        if self.answered == 0 {
            0
        } else {
            (self.correct * 100 / self.answered).min(100)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TopMistake {
    pub question_id: String,
    pub subject: Subject,
    pub prompt: String,
    pub week_wrongs: u32,
    pub total_wrongs: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeeklyReport {
    pub start: String,
    pub end: String,
    pub answered: u32,
    pub correct: u32,
    pub accuracy: u32,
    pub active_days: u32,
    pub week_xp: u32,
    pub streak: u32,
    pub subjects: Vec<SubjectStat>,
    pub mastered_total: u32,
    pub catalog_total: u32,
    pub recognized_total: usize,
    pub written_total: usize,
    pub recognized_target: usize,
    pub written_target: usize,
    pub new_recognized: Vec<String>,
    pub new_written: Vec<String>,
    pub top_mistakes: Vec<TopMistake>,
    pub advice: String,
    pub has_activity: bool,
    pub copy_text: String,
}

const TOP_MISTAKE_LIMIT: usize = 5;

fn short_prompt(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        text.to_string()
    } else {
        let cut: String = chars.iter().take(max).collect();
        format!("{cut}…")
    }
}

/// 根据本地真实数据生成某一周（本周 / 上周）的家长学习报告。
pub fn build_report(
    today: &str,
    weeks_ago: u32,
    stats: &LearningStats,
    mastery: &MasteryStore,
    book: &MistakeBook,
    hanzi: &HanziStore,
    lessons: &[Lesson],
) -> WeeklyReport {
    let range = week_range(today, weeks_ago);
    let today_str = if today.is_empty() {
        motivation::local_today()
    } else {
        today.to_string()
    };

    let mut answered = 0u32;
    let mut correct = 0u32;
    let mut by_subject: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    let mut active_day_set: BTreeSet<String> = BTreeSet::new();
    let mut week_xp = 0u32;

    for (date, log) in &stats.daily_log {
        if !range.contains(date) {
            continue;
        }
        answered = answered.saturating_add(log.answered);
        correct = correct.saturating_add(log.correct);
        if log.answered > 0 {
            active_day_set.insert(date.clone());
        }
        for (key, counts) in &log.by_subject {
            let entry = by_subject.entry(key.clone()).or_insert((0, 0));
            entry.0 = entry.0.saturating_add(counts.answered);
            entry.1 = entry.1.saturating_add(counts.correct);
        }
    }
    for (date, xp) in &stats.daily_xp {
        if !range.contains(date) {
            continue;
        }
        week_xp = week_xp.saturating_add(*xp);
        if *xp > 0 {
            active_day_set.insert(date.clone());
        }
    }
    let active_days = active_day_set.len() as u32;
    let accuracy = if answered == 0 {
        0
    } else {
        (correct * 100 / answered).min(100)
    };

    // 题库目录：按关卡 id 去重，得到各学科总题数与学科归属。
    let mut lesson_subject: BTreeMap<&str, Subject> = BTreeMap::new();
    let mut total_by_subject: BTreeMap<&'static str, u32> = BTreeMap::new();
    for lesson in lessons {
        if lesson_subject
            .insert(lesson.id.as_str(), lesson.subject)
            .is_none()
        {
            let key = quest::subject_key(lesson.subject);
            *total_by_subject.entry(key).or_insert(0) += lesson.questions.len() as u32;
        }
    }

    let mut mastered_by_subject: BTreeMap<&'static str, u32> = BTreeMap::new();
    for (lesson_id, qmap) in &mastery.lessons {
        let Some(subject) = lesson_subject.get(lesson_id.as_str()) else {
            continue;
        };
        let mastered = qmap.values().filter(|m| m.correct > 0).count() as u32;
        *mastered_by_subject.entry(quest::subject_key(*subject)).or_insert(0) += mastered;
    }

    let mut book_by_subject: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut week_wrongs_by_subject: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut week_wrong_questions_by_subject: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut candidates: Vec<TopMistake> = Vec::new();
    for entry in &book.entries {
        let key = quest::subject_key(entry.subject);
        *book_by_subject.entry(key).or_insert(0) += 1;
        let week_wrongs = if !entry.daily_wrongs.is_empty() {
            entry
                .daily_wrongs
                .iter()
                .filter(|(date, _)| range.contains(date.as_str()))
                .map(|(_, n)| *n)
                .sum::<u32>()
        } else if range.contains(&entry.last_wrong_date) {
            // 兼容升级前的旧数据：只有最近答错日期，当天次数按累计次数估算。
            entry.wrong_count
        } else {
            0
        };
        if week_wrongs == 0 {
            continue;
        }
        *week_wrongs_by_subject.entry(key).or_insert(0) += week_wrongs;
        *week_wrong_questions_by_subject.entry(key).or_insert(0) += 1;
        let prompt = mistakes::find_question(lessons, &entry.question_id)
            .map(|(_, q)| q.payload.prompt().to_string())
            .unwrap_or_else(|| "（题目已不在当前题库）".to_string());
        candidates.push(TopMistake {
            question_id: entry.question_id.clone(),
            subject: entry.subject,
            prompt,
            week_wrongs,
            total_wrongs: entry.wrong_count,
        });
    }
    let has_week_mistakes = !candidates.is_empty();
    candidates.sort_by(|a, b| {
        b.week_wrongs
            .cmp(&a.week_wrongs)
            .then_with(|| b.total_wrongs.cmp(&a.total_wrongs))
            .then_with(|| a.question_id.cmp(&b.question_id))
    });
    candidates.truncate(TOP_MISTAKE_LIMIT);

    let (rec1, wri1) = hanzi.counts(1);
    let (rec2, wri2) = hanzi.counts(2);
    let (rec3, wri3) = hanzi.counts(3);
    let stage2_started = rec2 > rec1 || wri2 > wri1;
    let stage3_started = rec3 > rec2 || wri3 > wri2;
    let recognized_target = if stage3_started {
        STAGE1_RECOGNITION_CHARS + STAGE2_RECOGNITION_CHARS + STAGE3_RECOGNITION_CHARS
    } else if stage2_started {
        STAGE1_RECOGNITION_CHARS + STAGE2_RECOGNITION_CHARS
    } else {
        STAGE1_RECOGNITION_CHARS
    };
    let written_target = if stage3_started {
        STAGE1_WRITING_CHARS + STAGE2_WRITING_CHARS + STAGE3_WRITING_CHARS
    } else if stage2_started {
        STAGE1_WRITING_CHARS + STAGE2_WRITING_CHARS
    } else {
        STAGE1_WRITING_CHARS
    };
    let mut new_recognized: Vec<(String, String)> = Vec::new();
    let mut new_written: Vec<(String, String)> = Vec::new();
    for (c, state) in &hanzi.chars {
        if range.contains(&state.recognized_on) {
            new_recognized.push((state.recognized_on.clone(), c.clone()));
        }
        if range.contains(&state.written_on) {
            new_written.push((state.written_on.clone(), c.clone()));
        }
    }
    new_recognized.sort();
    new_written.sort();
    let new_recognized: Vec<String> = new_recognized.into_iter().map(|(_, c)| c).collect();
    let new_written: Vec<String> = new_written.into_iter().map(|(_, c)| c).collect();

    let subjects: Vec<SubjectStat> = [Subject::Pinyin, Subject::Chinese, Subject::English, Subject::Math]
        .into_iter()
        .map(|subject| {
            let key = quest::subject_key(subject);
            let (sa, sc) = by_subject.get(key).copied().unwrap_or((0, 0));
            SubjectStat {
                subject,
                answered: sa,
                correct: sc,
                mastered: mastered_by_subject.get(key).copied().unwrap_or(0),
                total_questions: total_by_subject.get(key).copied().unwrap_or(0),
                book_count: book_by_subject.get(key).copied().unwrap_or(0),
                week_wrongs: week_wrongs_by_subject.get(key).copied().unwrap_or(0),
                week_wrong_questions: week_wrong_questions_by_subject
                    .get(key)
                    .copied()
                    .unwrap_or(0),
            }
        })
        .collect();
    let mastered_total: u32 = subjects.iter().map(|s| s.mastered).sum();
    let catalog_total: u32 = subjects.iter().map(|s| s.total_questions).sum();

    let has_activity = answered > 0
        || week_xp > 0
        || has_week_mistakes
        || !new_recognized.is_empty()
        || !new_written.is_empty();

    let advice = build_advice(
        has_activity,
        answered,
        accuracy,
        active_days,
        &subjects,
        &candidates,
        new_recognized.len(),
        new_written.len(),
    );

    let copy_text = build_copy_text(
        &range,
        has_activity,
        answered,
        accuracy,
        active_days,
        week_xp,
        stats.current_streak(&today_str),
        &subjects,
        rec3,
        recognized_target,
        wri3,
        written_target,
        &new_recognized,
        &new_written,
        &candidates,
        &advice,
    );

    WeeklyReport {
        start: range.start,
        end: range.end,
        answered,
        correct,
        accuracy,
        active_days,
        week_xp,
        streak: stats.current_streak(&today_str),
        subjects,
        mastered_total,
        catalog_total,
        recognized_total: rec3,
        written_total: wri3,
        recognized_target,
        written_target,
        new_recognized,
        new_written,
        top_mistakes: candidates,
        advice,
        has_activity,
        copy_text,
    }
}

fn build_advice(
    has_activity: bool,
    answered: u32,
    accuracy: u32,
    active_days: u32,
    subjects: &[SubjectStat],
    top_mistakes: &[TopMistake],
    new_recognized: usize,
    new_written: usize,
) -> String {
    if !has_activity {
        return "本周还没有学习记录，可以从每天 10 分钟、完成一关开始，下周这里就会出现孩子的学习情况。"
            .to_string();
    }
    let mut sentences: Vec<String> = Vec::new();
    let weakest = subjects
        .iter()
        .filter(|s| s.answered >= 5 && s.accuracy() < 80)
        .min_by_key(|s| s.accuracy());
    if let Some(w) = weakest {
        let name = w.subject.display_name();
        if w.week_wrong_questions > 0 {
            sentences.push(format!(
                "本周{name}正确率偏低（{}%，{}/{} 题），建议重做错题本里的 {} 道{name}题。",
                w.accuracy(),
                w.correct,
                w.answered,
                w.week_wrong_questions
            ));
        } else {
            sentences.push(format!(
                "本周{name}正确率偏低（{}%，{}/{} 题），建议陪孩子多练几道{name}题。",
                w.accuracy(),
                w.correct,
                w.answered
            ));
        }
    } else if answered >= 5 && accuracy >= 90 {
        sentences.push(format!(
            "本周共做 {answered} 题，正确率 {accuracy}%，掌握得很扎实，记得表扬孩子！"
        ));
    } else if answered >= 5 {
        sentences.push(format!(
            "本周共做 {answered} 题，正确率 {accuracy}%，整体不错，继续保持。"
        ));
    }
    if sentences.len() < 2 {
        if let Some(top) = top_mistakes.first() {
            sentences.push(format!(
                "「{}」本周错了 {} 次，可以优先复习这道题。",
                short_prompt(&top.prompt, 24),
                top.week_wrongs
            ));
        }
    }
    if sentences.len() < 2 && active_days >= 5 {
        sentences.push(format!("本周学习 {active_days} 天，坚持得很棒！"));
    }
    if sentences.is_empty() {
        if new_recognized > 0 || new_written > 0 {
            sentences.push(format!(
                "本周新认识 {new_recognized} 个字、新学会写 {new_written} 个字，继续保持每天学习的好习惯！"
            ));
        } else {
            sentences.push("本周有学习记录，继续保持每天进步一点点。".to_string());
        }
    }
    sentences.join("")
}

#[allow(clippy::too_many_arguments)]
fn build_copy_text(
    range: &WeekRange,
    has_activity: bool,
    answered: u32,
    accuracy: u32,
    active_days: u32,
    week_xp: u32,
    streak: u32,
    subjects: &[SubjectStat],
    recognized: usize,
    recognized_target: usize,
    written: usize,
    written_target: usize,
    new_recognized: &[String],
    new_written: &[String],
    top_mistakes: &[TopMistake],
    advice: &str,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "📊 蓁宝学堂 · 家长学习周报（{} ~ {}）",
        range.start, range.end
    ));
    if !has_activity {
        lines.push("本周还没有学习记录".to_string());
    }
    if answered > 0 {
        lines.push(format!("做题：{answered} 题，正确率 {accuracy}%"));
    } else {
        lines.push("做题：0 题".to_string());
    }
    lines.push(format!(
        "学习天数：{active_days} 天 · 连续打卡：{streak} 天 · 本周 XP：{week_xp}"
    ));
    lines.push("分学科：".to_string());
    for stat in subjects {
        if stat.answered > 0 {
            lines.push(format!(
                "  {}：{} 题，正确率 {}%（已掌握 {}/{} 题）",
                stat.subject.display_name(),
                stat.answered,
                stat.accuracy(),
                stat.mastered,
                stat.total_questions
            ));
        } else {
            lines.push(format!(
                "  {}：本周未做题（已掌握 {}/{} 题）",
                stat.subject.display_name(),
                stat.mastered,
                stat.total_questions
            ));
        }
    }
    lines.push(format!(
        "汉字：已认识 {recognized}/{recognized_target}，会写 {written}/{written_target}；本周新认识 {} 字，新学写 {} 字",
        new_recognized.len(),
        new_written.len()
    ));
    if !top_mistakes.is_empty() {
        lines.push("本周错题 Top：".to_string());
        for (i, m) in top_mistakes.iter().enumerate() {
            lines.push(format!(
                "  {}. [{}] {}（本周错 {} 次）",
                i + 1,
                m.subject.display_name(),
                short_prompt(&m.prompt, 40),
                m.week_wrongs
            ));
        }
    }
    lines.push(format!("家长建议：{advice}"));
    lines.join("\n")
}

#[component]
pub fn ReportView(
    today: String,
    stats: LearningStats,
    mastery: MasteryStore,
    book: MistakeBook,
    hanzi: HanziStore,
    lessons: Vec<Lesson>,
    on_back: EventHandler<()>,
) -> Element {
    let mut week = use_signal(|| 0u32);
    let mut copied = use_signal(|| false);
    let weeks_ago = *week.read();
    let report = build_report(
        &today,
        weeks_ago,
        &stats,
        &mastery,
        &book,
        &hanzi,
        &lessons,
    );
    let copy_text = report.copy_text.clone();
    let rec_pct = if report.recognized_target == 0 {
        0
    } else {
        (report.recognized_total * 100 / report.recognized_target).min(100)
    };
    let wri_pct = if report.written_target == 0 {
        0
    } else {
        (report.written_total * 100 / report.written_target).min(100)
    };
    let new_rec_preview = report
        .new_recognized
        .iter()
        .take(24)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    let new_wri_preview = report
        .new_written
        .iter()
        .take(24)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    let subjects = report.subjects.clone();
    let top_items = report.top_mistakes.clone();
    let top_count = top_items.len();
    let period_label = if weeks_ago == 0 { "本周" } else { "上周" };

    rsx! {
        div { class: "space-y-5",
            div { class: "flex flex-wrap items-center justify-between gap-3",
                div { class: "flex items-center gap-3",
                    button {
                        class: "w-10 h-10 rounded-full hover:bg-slate-200 font-bold text-slate-500 cursor-pointer",
                        onclick: move |_| on_back.call(()),
                        "←"
                    }
                    div {
                        div { class: "text-2xl font-extrabold text-slate-800", "📊 家长学习周报" }
                        div { class: "text-xs font-semibold text-slate-500", "{report.start} ~ {report.end} · 数据来自本机学习记录" }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    button {
                        class: if weeks_ago == 0 { "px-4 py-2 rounded-2xl bg-[#1cb0f6] text-white font-extrabold text-sm cursor-pointer" } else { "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm cursor-pointer" },
                        onclick: move |_| {
                            week.set(0);
                            copied.set(false);
                        },
                        "本周"
                    }
                    button {
                        class: if weeks_ago == 1 { "px-4 py-2 rounded-2xl bg-[#1cb0f6] text-white font-extrabold text-sm cursor-pointer" } else { "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm cursor-pointer" },
                        onclick: move |_| {
                            week.set(1);
                            copied.set(false);
                        },
                        "上周"
                    }
                    button {
                        class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm cursor-pointer",
                        onclick: move |_| {
                            let text = copy_text.clone();
                            if let Ok(quoted) = serde_json::to_string(&text) {
                                let js = format!("navigator.clipboard && navigator.clipboard.writeText({quoted})");
                                let _ = dioxus::document::eval(&js);
                                copied.set(true);
                            }
                        },
                        if *copied.read() { "已复制 ✓" } else { "复制报告文字" }
                    }
                }
            }

            if !report.has_activity {
                div { class: "bg-white rounded-3xl border-2 border-dashed border-slate-200 p-10 text-center space-y-3",
                    div { class: "text-5xl", "🌱" }
                    div { class: "text-lg font-extrabold text-slate-700", "{period_label}还没有学习记录" }
                    div { class: "text-sm text-slate-500", "完成任意一关或答一道题，这里就会自动出现做题数、正确率和学习建议。" }
                }
            } else {
                div { class: "grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-3",
                    div { class: "bg-white rounded-3xl border-2 border-slate-200 p-4 space-y-1",
                        div { class: "text-xs font-extrabold text-slate-400", "✏️ 做题数" }
                        div { class: "text-2xl font-extrabold text-slate-800", "{report.answered} 题" }
                        div { class: "text-xs font-bold text-slate-500", "答对 {report.correct} 题" }
                    }
                    div { class: "bg-white rounded-3xl border-2 border-slate-200 p-4 space-y-1",
                        div { class: "text-xs font-extrabold text-slate-400", "🎯 正确率" }
                        div { class: "text-2xl font-extrabold text-slate-800", if report.answered > 0 { "{report.accuracy}%" } else { "—" } }
                        div { class: "text-xs font-bold text-slate-500", "共 {report.answered} 题" }
                    }
                    div { class: "bg-white rounded-3xl border-2 border-slate-200 p-4 space-y-1",
                        div { class: "text-xs font-extrabold text-slate-400", "📅 学习天数" }
                        div { class: "text-2xl font-extrabold text-slate-800", "{report.active_days} 天" }
                        div { class: "text-xs font-bold text-slate-500", "7 天里学了 {report.active_days} 天" }
                    }
                    div { class: "bg-white rounded-3xl border-2 border-slate-200 p-4 space-y-1",
                        div { class: "text-xs font-extrabold text-slate-400", "🔥 连续打卡" }
                        div { class: "text-2xl font-extrabold text-slate-800", "{report.streak} 天" }
                        div { class: "text-xs font-bold text-slate-500", "当前连续天数" }
                    }
                    div { class: "bg-white rounded-3xl border-2 border-slate-200 p-4 space-y-1",
                        div { class: "text-xs font-extrabold text-slate-400", "⚡ 本周 XP" }
                        div { class: "text-2xl font-extrabold text-slate-800", "{report.week_xp}" }
                        div { class: "text-xs font-bold text-slate-500", "答对每题 +10 XP" }
                    }
                }
            }

            // 分学科：本周正确率 + 累计掌握度
            div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 space-y-3",
                div { class: "flex items-center justify-between gap-2",
                    div { class: "text-sm font-extrabold text-slate-700", "📚 分学科表现" }
                    span { class: "text-xs font-bold text-slate-400", "累计已掌握 {report.mastered_total}/{report.catalog_total} 题" }
                }
                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                    for stat in subjects {
                        {
                            let acc = stat.accuracy();
                            let acc_text = if stat.answered > 0 { format!("正确率 {acc}%") } else { "本周未做题".to_string() };
                            rsx! {
                                div { key: "{stat.subject.display_name()}", class: "rounded-2xl border-2 border-slate-100 bg-slate-50 p-4 space-y-2",
                                    div { class: "flex items-center justify-between gap-2",
                                        span { class: "text-sm font-extrabold text-slate-700", "{stat.subject.icon()} {stat.subject.display_name()}" }
                                        span { class: "text-xs font-extrabold text-slate-500", "{acc_text}" }
                                    }
                                    div { class: "h-2 rounded-full bg-slate-200 overflow-hidden",
                                        div { class: "h-full rounded-full bg-[#58cc02]", style: "width: {acc}%" }
                                    }
                                    div { class: "text-xs font-bold text-slate-500", "做题 {stat.answered} 题 · 答对 {stat.correct} 题 · 已掌握 {stat.mastered}/{stat.total_questions} 题" }
                                }
                            }
                        }
                    }
                }
            }

            // 汉字掌握度 + 本周新学会
            div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 space-y-4",
                div { class: "text-sm font-extrabold text-slate-700", "🈶 汉字掌握（累计）" }
                div { class: "space-y-1.5",
                    div { class: "flex items-center justify-between text-xs font-extrabold",
                        span { class: "text-slate-600", "已认识" }
                        span { class: "text-[#0284c7]", "{report.recognized_total} / {report.recognized_target} 字" }
                    }
                    div { class: "h-2.5 rounded-full bg-slate-100 overflow-hidden",
                        div { class: "h-full rounded-full bg-[#1cb0f6]", style: "width: {rec_pct}%" }
                    }
                }
                div { class: "space-y-1.5",
                    div { class: "flex items-center justify-between text-xs font-extrabold",
                        span { class: "text-slate-600", "会写" }
                        span { class: "text-[#46a302]", "{report.written_total} / {report.written_target} 字" }
                    }
                    div { class: "h-2.5 rounded-full bg-slate-100 overflow-hidden",
                        div { class: "h-full rounded-full bg-[#58cc02]", style: "width: {wri_pct}%" }
                    }
                }
                if !report.new_recognized.is_empty() {
                    div { class: "rounded-2xl bg-sky-50 border-2 border-sky-100 p-3 space-y-1",
                        div { class: "text-xs font-extrabold text-[#0284c7]", "{period_label}新认识 {report.new_recognized.len()} 个字" }
                        div { class: "text-base font-extrabold text-slate-700 break-all", "{new_rec_preview}" }
                    }
                }
                if !report.new_written.is_empty() {
                    div { class: "rounded-2xl bg-[#f0fff4] border-2 border-[#d7ffb8] p-3 space-y-1",
                        div { class: "text-xs font-extrabold text-[#46a302]", "{period_label}新学写 {report.new_written.len()} 个字" }
                        div { class: "text-base font-extrabold text-slate-700 break-all", "{new_wri_preview}" }
                    }
                }
                if report.has_activity && report.new_recognized.is_empty() && report.new_written.is_empty() {
                    div { class: "rounded-2xl bg-slate-50 border-2 border-slate-100 p-3 text-xs font-bold text-slate-500", "{period_label}没有新认识或新学写的汉字。" }
                }
            }

            if report.has_activity {
                // 本周错题 Top
                div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 space-y-3",
                    div { class: "flex items-center justify-between gap-2",
                        div { class: "text-sm font-extrabold text-slate-700", "📕 {period_label}错题 Top {top_count}" }
                        span { class: "text-xs font-bold text-slate-400", "按答错次数排序" }
                    }
                    if top_items.is_empty() {
                        div { class: "rounded-2xl bg-[#f0fff4] border-2 border-[#d7ffb8] p-4 text-sm font-bold text-[#3f8f02]", "{period_label}没有答错记录，真棒！" }
                    } else {
                        for (idx, item) in top_items.into_iter().enumerate() {
                            {
                                let prompt_text = short_prompt(&item.prompt, 42);
                                rsx! {
                                    div { key: "{item.question_id}", class: "flex items-start gap-3 rounded-2xl border-2 border-slate-100 bg-slate-50 p-3",
                                        span { class: "w-7 h-7 rounded-xl bg-rose-100 text-rose-500 text-sm font-extrabold flex items-center justify-center shrink-0", "{idx + 1}" }
                                        div { class: "min-w-0 space-y-1",
                                            div { class: "flex flex-wrap items-center gap-2",
                                                span { class: "px-2 py-0.5 rounded-lg bg-white border border-slate-200 text-[11px] font-extrabold text-slate-500", "{item.subject.icon()} {item.subject.display_name()}" }
                                                span { class: "text-xs font-extrabold text-rose-500", "本周错 {item.week_wrongs} 次 · 累计 {item.total_wrongs} 次" }
                                            }
                                            div { class: "text-sm font-extrabold text-slate-700", "{prompt_text}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // 给家长的一句建议
                div { class: "rounded-3xl border-2 border-amber-200 bg-gradient-to-r from-amber-50 to-white p-5 space-y-2",
                    div { class: "text-sm font-extrabold text-amber-700", "💡 给家长的建议" }
                    div { class: "text-base font-extrabold text-slate-700 leading-relaxed", "{report.advice}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motivation::DayLog;

    fn sample_lesson(id: &str, subject: Subject) -> Lesson {
        Lesson {
            id: id.to_string(),
            subject,
            grade: 1,
            semester: 1,
            title: id.to_string(),
            subtitle: String::new(),
            xp: 10,
            path_order: None,
            questions: Vec::new(),
        }
    }

    #[test]
    fn week_range_is_monday_to_sunday() {
        // 2027-01-02 是周六，本周应为 2026-12-28（周一）~ 2027-01-03（周日）。
        let this_week = week_range("2027-01-02", 0);
        assert_eq!(this_week.start, "2026-12-28");
        assert_eq!(this_week.end, "2027-01-03");
        let last_week = week_range("2027-01-02", 1);
        assert_eq!(last_week.start, "2026-12-21");
        assert_eq!(last_week.end, "2026-12-27");
        assert!(this_week.contains("2027-01-02"));
        assert!(!this_week.contains("2026-12-27"));
    }

    #[test]
    fn report_aggregates_week_only() {
        let mut stats = LearningStats::default();
        stats.record_answer_with("2026-12-29", Subject::Math, true);
        for _ in 0..4 {
            stats.record_answer_with("2026-12-29", Subject::Math, false);
        }
        stats.record_answer_with("2026-12-29", Subject::Chinese, true);
        stats.record_answer_with("2026-12-20", Subject::English, false);
        let mut book = MistakeBook::default();
        book.record_wrong("m1", Subject::Math, "2026-12-29");
        book.record_wrong("m1", Subject::Math, "2026-12-29");
        book.record_wrong("old", Subject::English, "2026-12-20");
        let mut mastery = MasteryStore::default();
        mastery.record("math_1", "q1", true);
        let hanzi = HanziStore::default();
        let lessons = vec![
            sample_lesson("math_1", Subject::Math),
            sample_lesson("cn_1", Subject::Chinese),
        ];
        let report = build_report(
            "2027-01-02",
            0,
            &stats,
            &mastery,
            &book,
            &hanzi,
            &lessons,
        );
        assert_eq!(report.answered, 6);
        assert_eq!(report.correct, 2);
        assert_eq!(report.accuracy, 33);
        assert_eq!(report.active_days, 1);
        assert_eq!(report.week_xp, 20);
        assert!(report.has_activity);
        let math = report
            .subjects
            .iter()
            .find(|s| s.subject == Subject::Math)
            .unwrap();
        assert_eq!(math.answered, 5);
        assert_eq!(math.correct, 1);
        assert_eq!(math.mastered, 1);
        assert_eq!(math.week_wrongs, 2);
        assert_eq!(math.week_wrong_questions, 1);
        let chinese = report
            .subjects
            .iter()
            .find(|s| s.subject == Subject::Chinese)
            .unwrap();
        assert_eq!(chinese.answered, 1);
        assert_eq!(report.top_mistakes.len(), 1);
        assert_eq!(report.top_mistakes[0].question_id, "m1");
        assert_eq!(report.top_mistakes[0].week_wrongs, 2);
        assert!(report.advice.contains("数学"));
    }

    #[test]
    fn empty_week_reports_no_activity() {
        let report = build_report(
            "2027-01-02",
            0,
            &LearningStats::default(),
            &MasteryStore::default(),
            &MistakeBook::default(),
            &HanziStore::default(),
            &[],
        );
        assert!(!report.has_activity);
        assert_eq!(report.answered, 0);
        assert!(report.advice.contains("本周还没有学习记录"));
    }

    #[test]
    fn hanzi_new_chars_count_only_in_week() {
        let mut hanzi = HanziStore::default();
        hanzi.record_recognition("日", 1, 0, true, "2026-12-29");
        hanzi.record_recognition("月", 1, 0, true, "2026-12-20");
        hanzi.record_trace("水", 1, 1, 90, "2026-12-30");
        let report = build_report(
            "2027-01-02",
            0,
            &LearningStats::default(),
            &MasteryStore::default(),
            &MistakeBook::default(),
            &hanzi,
            &[],
        );
        assert_eq!(report.new_recognized, vec!["日".to_string()]);
        assert_eq!(report.new_written, vec!["水".to_string()]);
        assert!(report.has_activity);
    }

    #[test]
    fn day_log_serde_default_keeps_old_stats() {
        let old = r#"{"daily_xp":{"2026-12-29":20},"streak":1,"longest_streak":1,"last_active_date":"2026-12-29","daily_goal":20,"correct_answers":2,"lessons_completed":0,"goal_days":[],"mistake_clears":0,"unlocked":{}}"#;
        let stats: LearningStats = serde_json::from_str(old).unwrap();
        assert!(stats.daily_log.is_empty());
        assert_eq!(stats.total_xp(), 20);
    }

    #[test]
    fn day_log_roundtrip() {
        let mut log = DayLog::default();
        log.answered = 3;
        log.correct = 2;
        log.by_subject.insert(
            "math".to_string(),
            crate::motivation::SubjectCounts {
                answered: 3,
                correct: 2,
            },
        );
        let json = serde_json::to_string(&log).unwrap();
        let back: DayLog = serde_json::from_str(&json).unwrap();
        assert_eq!(back, log);
    }
}

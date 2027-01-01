use std::collections::BTreeMap;

use dioxus::prelude::*;
use edu_quest_core::{Lesson, Question, Subject};
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

use crate::srs;

pub const MISTAKES_KEY: &str = "starsprout_mistake_book_v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MistakeEntry {
    pub question_id: String,
    pub subject: Subject,
    pub first_wrong_date: String,
    pub last_wrong_date: String,
    pub last_practiced_date: String,
    pub wrong_count: u32,
    pub consecutive_correct: u32,
    /// 当前遗忘曲线档位（0..=4，对应 1/3/7/15/30 天）。
    #[serde(default)]
    pub stage: u32,
    /// 下一次到期复习日期（YYYY-MM-DD）。
    #[serde(default)]
    pub due_date: String,
    /// 按天记录的答错次数（家长周报统计「本周错得最多」用）。
    #[serde(default)]
    pub daily_wrongs: BTreeMap<String, u32>,
}

impl MistakeEntry {
    /// 老数据没有 due_date 时按当前档位从最近练习日推算。
    pub fn effective_due_date(&self) -> String {
        if !self.due_date.is_empty() {
            return self.due_date.clone();
        }
        if self.last_practiced_date.is_empty() {
            return String::new();
        }
        srs::add_days(
            &self.last_practiced_date,
            srs::interval_for_stage(self.stage),
        )
    }

    /// 到期日不晚于今天即为今日到期（按到期先后排序）。
    pub fn is_due(&self, today: &str) -> bool {
        let due = self.effective_due_date();
        !today.is_empty() && !due.is_empty() && due.as_str() <= today
    }

    pub fn interval_days(&self) -> u32 {
        srs::interval_for_stage(self.stage)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MistakeBook {
    #[serde(default)]
    pub entries: Vec<MistakeEntry>,
}

impl MistakeBook {
    pub fn load() -> Self {
        let mut book: Self = LocalStorage::get(MISTAKES_KEY).unwrap_or_default();
        let mut dirty = false;
        for entry in &mut book.entries {
            if entry.due_date.is_empty() {
                entry.due_date = entry.effective_due_date();
                dirty = true;
            }
        }
        if dirty {
            book.save();
        }
        book
    }

    pub fn save(&self) {
        let _ = LocalStorage::set(MISTAKES_KEY, self);
    }

    pub fn record_wrong(&mut self, question_id: &str, subject: Subject, today: &str) {
        let due = srs::add_days(today, srs::interval_for_stage(0));
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|e| e.question_id == question_id)
        {
            entry.wrong_count += 1;
            entry.last_wrong_date = today.to_string();
            entry.last_practiced_date = today.to_string();
            entry.consecutive_correct = 0;
            entry.stage = 0;
            entry.due_date = due;
            *entry.daily_wrongs.entry(today.to_string()).or_insert(0) += 1;
        } else {
            let mut daily_wrongs = BTreeMap::new();
            daily_wrongs.insert(today.to_string(), 1);
            self.entries.push(MistakeEntry {
                question_id: question_id.to_string(),
                subject,
                first_wrong_date: today.to_string(),
                last_wrong_date: today.to_string(),
                last_practiced_date: today.to_string(),
                wrong_count: 1,
                consecutive_correct: 0,
                stage: 0,
                due_date: due,
                daily_wrongs,
            });
        }
    }

    /// 记录一次复习答对：按 1/3/7/15/30 天推进间隔；答对最后一档后毕业移出错题本并返回 true。
    pub fn record_correct(&mut self, question_id: &str, today: &str) -> bool {
        let Some(pos) = self
            .entries
            .iter()
            .position(|e| e.question_id == question_id)
        else {
            return false;
        };
        let entry = &mut self.entries[pos];
        entry.consecutive_correct += 1;
        entry.last_practiced_date = today.to_string();
        match srs::next_stage(entry.stage) {
            Some(next) => {
                entry.stage = next;
                entry.due_date = srs::add_days(today, srs::interval_for_stage(next));
                false
            }
            None => {
                self.entries.remove(pos);
                true
            }
        }
    }

    pub fn remove(&mut self, question_id: &str) {
        self.entries.retain(|e| e.question_id != question_id);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// 错题本界面展示用的行（题目文案从当前题库里回查）
#[derive(Debug, Clone, PartialEq)]
pub struct BookRow {
    pub question_id: String,
    pub subject: Subject,
    pub prompt: String,
    pub explanation: String,
    pub first_wrong_date: String,
    pub last_practiced_date: String,
    pub wrong_count: u32,
    pub consecutive_correct: u32,
    pub due_date: String,
    pub interval_days: u32,
    pub due: bool,
}

pub fn book_rows(lessons: &[Lesson], entries: &[MistakeEntry], today: &str) -> Vec<BookRow> {
    let mut rows: Vec<BookRow> = entries
        .iter()
        .filter_map(|entry| {
            let (subject, question) = find_question(lessons, &entry.question_id)?;
            Some(BookRow {
                question_id: entry.question_id.clone(),
                subject,
                prompt: question.payload.prompt().to_string(),
                explanation: question.explanation.clone(),
                first_wrong_date: entry.first_wrong_date.clone(),
                last_practiced_date: entry.last_practiced_date.clone(),
                wrong_count: entry.wrong_count,
                consecutive_correct: entry.consecutive_correct,
                due_date: entry.effective_due_date(),
                interval_days: entry.interval_days(),
                due: entry.is_due(today),
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        b.due
            .cmp(&a.due)
            .then_with(|| a.due_date.cmp(&b.due_date))
            .then_with(|| b.first_wrong_date.cmp(&a.first_wrong_date))
            .then_with(|| b.wrong_count.cmp(&a.wrong_count))
    });
    rows
}

/// 每日复习关只抽今天到期的题，并按到期日从早到晚排序。
pub fn due_entries_sorted(entries: &[MistakeEntry], today: &str) -> Vec<MistakeEntry> {
    let mut due: Vec<MistakeEntry> = entries
        .iter()
        .filter(|e| e.is_due(today))
        .cloned()
        .collect();
    due.sort_by(|a, b| a.effective_due_date().cmp(&b.effective_due_date()));
    due
}

pub(crate) fn find_question<'a>(
    lessons: &'a [Lesson],
    question_id: &str,
) -> Option<(Subject, &'a Question)> {
    lessons.iter().find_map(|lesson| {
        lesson
            .questions
            .iter()
            .find(|q| q.id == question_id)
            .map(|q| (lesson.subject, q))
    })
}

/// 把错题拼成一条可交给 LessonSession 的“复习关”，复用引擎的答题流程。
pub fn build_review_lesson(
    lessons: &[Lesson],
    entries: &[MistakeEntry],
    tag: &str,
    title: &str,
    subtitle: &str,
    xp: u32,
) -> Option<Lesson> {
    let mut subject = None;
    let mut questions: Vec<Question> = Vec::new();
    for entry in entries {
        let Some((s, question)) = find_question(lessons, &entry.question_id) else {
            continue;
        };
        subject.get_or_insert(s);
        if !questions.iter().any(|q| q.id == question.id) {
            questions.push(question.clone());
        }
    }
    if questions.is_empty() {
        return None;
    }
    Some(Lesson {
        id: format!("review_{tag}"),
        subject: subject.unwrap_or(Subject::Chinese),
        grade: 1,
        semester: 1,
        title: title.to_string(),
        subtitle: subtitle.to_string(),
        xp,
        path_order: None,
        questions,
    })
}

pub fn is_review_lesson(lesson: &Lesson) -> bool {
    lesson.id.starts_with("review_")
}

/// 首页的“每日复习关”入口卡片：有到期错题时优先展示，没有时给出空状态。
#[component]
pub fn ReviewHomeCard(
    rows: Vec<BookRow>,
    today_ready: bool,
    on_start: EventHandler<Vec<String>>,
    on_open_book: EventHandler<()>,
) -> Element {
    if !today_ready {
        return rsx! {};
    }
    let due_ids: Vec<String> = rows
        .iter()
        .filter(|r| r.due)
        .map(|r| r.question_id.clone())
        .collect();
    let due_rows: Vec<BookRow> = rows.iter().filter(|r| r.due).cloned().collect();
    let total = rows.len();

    if !due_ids.is_empty() {
        let preview: Vec<BookRow> = due_rows.iter().take(3).cloned().collect();
        let start_ids = due_ids.clone();
        return rsx! {
            div { class: "bg-gradient-to-r from-[#e8f7ff] to-[#f0fff4] rounded-3xl border-2 border-[#1cb0f6] p-5 space-y-3",
                div { class: "flex items-center justify-between gap-3",
                    div {
                        div { class: "text-xs font-extrabold text-[#0284c7]", "📚 每日复习关" }
                        div { class: "text-lg font-extrabold text-slate-800 mt-0.5", "今天有 {due_ids.len()} 道错题到期，趁热打铁复习一下！" }
                    }
                    span { class: "px-3 py-1.5 rounded-2xl bg-[#1cb0f6] text-white text-sm font-extrabold shrink-0", "到期 {due_ids.len()} 题" }
                }
                div { class: "space-y-1.5",
                    for row in preview {
                        div { key: "{row.question_id}", class: "flex items-center gap-2 text-sm text-slate-600",
                            span { class: "px-2 py-0.5 rounded-lg bg-white border border-slate-200 text-xs font-bold shrink-0", "{row.subject.icon()} {row.subject.display_name()}" }
                            span { class: "truncate", "{row.prompt}" }
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    button {
                        class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold text-sm border-b-4 border-[#46a302]",
                        onclick: move |_| on_start.call(start_ids.clone()),
                        "开始今日复习 →"
                    }
                    button {
                        class: "px-4 py-2.5 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-bold text-sm",
                        onclick: move |_| on_open_book.call(()),
                        "查看错题本"
                    }
                }
            }
        };
    }

    if total > 0 {
        let next_due = rows
            .iter()
            .map(|r| r.due_date.clone())
            .filter(|d| !d.is_empty())
            .min()
            .unwrap_or_default();
        return rsx! {
            div { class: "bg-white rounded-3xl border-2 border-amber-200 p-5 flex flex-wrap items-center justify-between gap-3",
                div {
                    div { class: "text-xs font-extrabold text-amber-500", "📚 每日复习关 · 今日暂无到期" }
                    div { class: "text-base font-extrabold text-slate-800 mt-0.5", "错题本里还有 {total} 道题，下一道 {next_due} 到期" }
                }
                button {
                    class: "px-4 py-2.5 rounded-2xl bg-amber-50 border-2 border-amber-200 text-amber-700 font-bold text-sm",
                    onclick: move |_| on_open_book.call(()),
                    "查看错题本"
                }
            }
        };
    }

    rsx! {
        div { class: "bg-white rounded-3xl border-2 border-dashed border-slate-200 p-5 flex flex-wrap items-center justify-between gap-3",
            div {
                div { class: "text-xs font-extrabold text-slate-400", "📚 每日复习关" }
                div { class: "text-base font-extrabold text-slate-700 mt-0.5", "错题本空空的，答错的题会按 1/3/7/15/30 天遗忘曲线提醒复习" }
            }
            button {
                class: "px-4 py-2.5 rounded-2xl bg-slate-100 text-slate-600 font-bold text-sm",
                onclick: move |_| on_open_book.call(()),
                "打开错题本"
            }
        }
    }
}

/// 独立错题本：按学科筛选、按日期分组，可逐题重做、移除或清空。
#[component]
pub fn MistakeBookView(
    rows: Vec<BookRow>,
    on_redo: EventHandler<Vec<String>>,
    on_redo_due: EventHandler<Vec<String>>,
    on_remove: EventHandler<String>,
    on_clear: EventHandler<()>,
    on_back: EventHandler<()>,
) -> Element {
    let mut filter = use_signal(|| Option::<Subject>::None);
    let mut confirm_clear = use_signal(|| false);

    let due_ids: Vec<String> = rows
        .iter()
        .filter(|r| r.due)
        .map(|r| r.question_id.clone())
        .collect();
    let visible: Vec<BookRow> = rows
        .iter()
        .filter(|r| filter.read().map_or(true, |f| r.subject == f))
        .cloned()
        .collect();

    let mut dates: Vec<String> = visible.iter().map(|r| r.first_wrong_date.clone()).collect();
    dates.sort_by(|a, b| b.cmp(a));
    dates.dedup();

    rsx! {
        div { class: "space-y-5",
            div { class: "flex flex-wrap items-center justify-between gap-3",
                div { class: "flex items-center gap-3",
                    button {
                        class: "w-10 h-10 rounded-full hover:bg-slate-200 font-bold text-slate-500",
                        onclick: move |_| on_back.call(()),
                        "←"
                    }
                    div {
                        div { class: "text-2xl font-extrabold text-slate-800", "📕 错题本" }
                        div { class: "text-xs font-semibold text-slate-500", "共 {rows.len()} 道错题 · 今日到期 {due_ids.len()} 道 · 按 1/3/7/15/30 天遗忘曲线复习" }
                    }
                }
                if !rows.is_empty() {
                    div { class: "flex flex-wrap items-center gap-2",
                        if !due_ids.is_empty() {
                            {
                                let ids = due_ids.clone();
                                rsx! {
                                    button {
                                        class: "px-4 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold text-sm border-b-4 border-[#46a302]",
                                        onclick: move |_| on_redo_due.call(ids.clone()),
                                        "复习到期错题 ({due_ids.len()})"
                                    }
                                }
                            }
                        }
                        if *confirm_clear.read() {
                            button {
                                class: "px-4 py-2.5 rounded-2xl bg-[#ff4b4b] text-white font-extrabold text-sm",
                                onclick: move |_| {
                                    confirm_clear.set(false);
                                    on_clear.call(());
                                },
                                "确认清空"
                            }
                            button {
                                class: "px-4 py-2.5 rounded-2xl bg-slate-100 text-slate-600 font-bold text-sm",
                                onclick: move |_| confirm_clear.set(false),
                                "取消"
                            }
                        } else {
                            button {
                                class: "px-4 py-2.5 rounded-2xl bg-rose-50 border-2 border-rose-200 text-rose-600 font-bold text-sm",
                                onclick: move |_| confirm_clear.set(true),
                                "清空错题本"
                            }
                        }
                    }
                }
            }

            if rows.is_empty() {
                div { class: "bg-white rounded-3xl border-2 border-dashed border-slate-200 p-10 text-center space-y-3",
                    div { class: "text-5xl", "🌱" }
                    div { class: "text-lg font-extrabold text-slate-700", "错题本是空的" }
                    div { class: "text-sm text-slate-500", "平时闯关答错的题会收在这里，按遗忘曲线安排复习：1 → 3 → 7 → 15 → 30 天。" }
                    button {
                        class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold text-sm border-b-4 border-[#46a302]",
                        onclick: move |_| on_back.call(()),
                        "回到学习地图"
                    }
                }
            } else {
                div { class: "flex flex-wrap gap-2",
                    button {
                        class: if filter.read().is_none() { "px-4 py-2 rounded-2xl bg-[#1cb0f6] text-white font-bold text-sm" } else { "px-4 py-2 rounded-2xl bg-white border border-slate-200 text-slate-600 font-bold text-sm" },
                        onclick: move |_| filter.set(None),
                        "全部 ({rows.len()})"
                    }
                    for (idx, subj) in [Subject::Pinyin, Subject::Chinese, Subject::English, Subject::Math].into_iter().enumerate() {
                        {
                            let count = rows.iter().filter(|r| r.subject == subj).count();
                            if count > 0 {
                                rsx! {
                                    button {
                                        key: "filter-{idx}",
                                        class: if *filter.read() == Some(subj) { "px-4 py-2 rounded-2xl bg-[#1cb0f6] text-white font-bold text-sm" } else { "px-4 py-2 rounded-2xl bg-white border border-slate-200 text-slate-600 font-bold text-sm" },
                                        onclick: move |_| filter.set(Some(subj)),
                                        "{subj.icon()} {subj.display_name()} ({count})"
                                    }
                                }
                            } else { rsx! {} }
                        }
                    }
                }

                if visible.is_empty() {
                    div { class: "bg-white rounded-3xl border-2 border-slate-200 p-8 text-center text-sm text-slate-500", "这个学科暂时没有错题" }
                } else {
                    for date in dates {
                        div { key: "{date}", class: "space-y-3",
                            div { class: "flex items-center gap-2 text-xs font-extrabold text-slate-400",
                                span { "📅 {date} 答错" }
                                div { class: "flex-1 h-px bg-slate-200" }
                            }
                            for row in visible.iter().filter(|r| r.first_wrong_date == date).cloned().collect::<Vec<_>>() {
                                {
                                    let qid = row.question_id.clone();
                                    rsx! {
                                        div { key: "{row.question_id}", class: "bg-white rounded-3xl border-2 border-slate-200 p-4 space-y-2",
                                            div { class: "flex items-start justify-between gap-3",
                                                div { class: "space-y-1",
                                                    div { class: "flex flex-wrap items-center gap-2",
                                                        span { class: "px-2 py-0.5 rounded-lg bg-sky-50 text-[#0284c7] text-xs font-extrabold", "{row.subject.icon()} {row.subject.display_name()}" }
                                                        if row.due {
                                                            span { class: "px-2 py-0.5 rounded-lg bg-amber-100 text-amber-700 text-xs font-extrabold", "今日到期" }
                                                        }
                                                        span { class: "text-xs font-bold text-slate-400", "答错 {row.wrong_count} 次 · 已连对 {row.consecutive_correct} 次" }
                                                    }
                                                    div { class: "font-extrabold text-slate-800", "{row.prompt}" }
                                                    div { class: "text-xs text-slate-500", "{row.explanation}" }
                                                }
                                            }
                                            div { class: "flex items-center justify-between gap-2 pt-1",
                                                span { class: "text-xs text-slate-400", "首次答错 {row.first_wrong_date} · 下次复习 {row.due_date}（间隔 {row.interval_days} 天）" }
                                                div { class: "flex items-center gap-2",
                                                    button {
                                                        class: "px-4 py-2 rounded-xl bg-[#58cc02] text-white font-extrabold text-xs border-b-2 border-[#46a302]",
                                                        onclick: move |_| on_redo.call(vec![qid.clone()]),
                                                        "重做这题"
                                                    }
                                                    {
                                                        let rid = row.question_id.clone();
                                                        rsx! {
                                                            button {
                                                                class: "px-3 py-2 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-600 font-bold text-xs",
                                                                onclick: move |_| on_remove.call(rid.clone()),
                                                                "移除"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use edu_quest_core::load_lessons_from_json;

    const RAW: &str = include_str!("../../../assets/curriculum/g1_s1.json");

    #[test]
    fn wrong_answer_is_saved_and_due_only_next_day() {
        let mut book = MistakeBook::default();
        book.record_wrong("zh_01", Subject::Chinese, "2026-12-29");
        assert_eq!(book.entries.len(), 1);
        assert!(!book.entries[0].is_due("2026-12-29"));
        assert!(book.entries[0].is_due("2026-12-30"));

        book.record_wrong("zh_01", Subject::Chinese, "2026-12-29");
        assert_eq!(book.entries[0].wrong_count, 2);
        assert_eq!(book.entries[0].consecutive_correct, 0);
    }

    #[test]
    fn spaced_repetition_advances_intervals_and_graduates() {
        let mut book = MistakeBook::default();
        book.record_wrong("zh_01", Subject::Chinese, "2026-12-28");
        assert_eq!(book.entries[0].due_date, "2026-12-29");
        // 答对第 1 次 → 3 天后
        assert!(!book.record_correct("zh_01", "2026-12-29"));
        assert_eq!(book.entries[0].stage, 1);
        assert_eq!(book.entries[0].due_date, "2027-01-01");
        assert!(!book.entries[0].is_due("2026-12-31"));
        assert!(book.entries[0].is_due("2027-01-01"));
        // 答对第 2 次 → 7 天后
        assert!(!book.record_correct("zh_01", "2027-01-01"));
        assert_eq!(book.entries[0].due_date, "2027-01-08");
        // 答对第 3 次 → 15 天后
        assert!(!book.record_correct("zh_01", "2027-01-08"));
        assert_eq!(book.entries[0].due_date, "2027-01-23");
        // 答对第 4 次 → 30 天后
        assert!(!book.record_correct("zh_01", "2027-01-23"));
        assert_eq!(book.entries[0].due_date, "2027-02-22");
        // 答对第 5 次 → 毕业移出
        assert!(book.record_correct("zh_01", "2027-02-22"));
        assert!(book.entries.is_empty());
    }

    #[test]
    fn wrong_answer_resets_interval_to_one_day() {
        let mut book = MistakeBook::default();
        book.record_wrong("zh_01", Subject::Chinese, "2026-12-28");
        book.record_correct("zh_01", "2026-12-29");
        assert_eq!(book.entries[0].stage, 1);
        book.record_wrong("zh_01", Subject::Chinese, "2026-12-30");
        assert_eq!(book.entries[0].consecutive_correct, 0);
        assert_eq!(book.entries[0].wrong_count, 2);
        assert_eq!(book.entries[0].stage, 0);
        assert_eq!(book.entries[0].due_date, "2026-12-31");
        assert_eq!(book.entries[0].first_wrong_date, "2026-12-28");
    }

    #[test]
    fn due_entries_are_sorted_by_due_date() {
        let mut book = MistakeBook::default();
        book.record_wrong("q_late", Subject::Chinese, "2026-12-28");
        book.record_wrong("q_early", Subject::Chinese, "2026-12-26");
        book.record_wrong("q_future", Subject::Chinese, "2026-12-30");
        let due = due_entries_sorted(&book.entries, "2026-12-30");
        let ids: Vec<&str> = due.iter().map(|e| e.question_id.as_str()).collect();
        assert_eq!(ids, vec!["q_early", "q_late"]);
    }

    #[test]
    fn review_lesson_reuses_core_questions_in_order() {
        let lessons = load_lessons_from_json(RAW).unwrap();
        let mut book = MistakeBook::default();
        book.record_wrong("zh_01", Subject::Chinese, "2026-12-28");
        book.record_wrong("ma_03", Subject::Math, "2026-12-28");
        book.record_wrong("missing_id", Subject::Math, "2026-12-28");

        let lesson = build_review_lesson(
            &lessons,
            &book.entries,
            "daily_2026-12-29",
            "每日复习关",
            "复习",
            10,
        )
        .unwrap();
        assert!(is_review_lesson(&lesson));
        let ids: Vec<&str> = lesson.questions.iter().map(|q| q.id.as_str()).collect();
        assert_eq!(ids, vec!["zh_01", "ma_03"]);
        assert_eq!(lesson.subject, Subject::Chinese);

        let rows = book_rows(&lessons, &book.entries, "2026-12-29");
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.due));
    }

    #[test]
    fn empty_review_lesson_is_not_created() {
        let lessons = load_lessons_from_json(RAW).unwrap();
        assert!(build_review_lesson(&lessons, &[], "daily", "每日复习关", "", 10).is_none());
    }
}

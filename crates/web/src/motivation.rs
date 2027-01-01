use std::collections::BTreeMap;

use dioxus::prelude::*;
use edu_quest_core::Subject;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

use crate::quest::subject_key;

pub const MOTIVATION_KEY: &str = "starsprout_motivation_v1";
pub const XP_PER_CORRECT: u32 = 10;
pub const DEFAULT_GOAL: u32 = 20;
pub const GOAL_OPTIONS: [u32; 4] = [10, 20, 30, 50];

fn default_goal() -> u32 {
    DEFAULT_GOAL
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Achievement {
    FirstCorrect,
    Streak3,
    Streak7,
    Xp100,
    Xp500,
    FirstLesson,
    GoalMet,
    MistakeClear,
}

impl Achievement {
    pub const ALL: [Achievement; 8] = [
        Achievement::FirstCorrect,
        Achievement::Streak3,
        Achievement::Streak7,
        Achievement::Xp100,
        Achievement::Xp500,
        Achievement::FirstLesson,
        Achievement::GoalMet,
        Achievement::MistakeClear,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Achievement::FirstCorrect => "first_correct",
            Achievement::Streak3 => "streak_3",
            Achievement::Streak7 => "streak_7",
            Achievement::Xp100 => "xp_100",
            Achievement::Xp500 => "xp_500",
            Achievement::FirstLesson => "first_lesson",
            Achievement::GoalMet => "goal_met",
            Achievement::MistakeClear => "mistake_clear",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Achievement::FirstCorrect => "🎉",
            Achievement::Streak3 => "🔥",
            Achievement::Streak7 => "🏅",
            Achievement::Xp100 => "⚡",
            Achievement::Xp500 => "🌟",
            Achievement::FirstLesson => "🏆",
            Achievement::GoalMet => "🎯",
            Achievement::MistakeClear => "🧹",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Achievement::FirstCorrect => "第一次答对",
            Achievement::Streak3 => "连续 3 天",
            Achievement::Streak7 => "连续 7 天",
            Achievement::Xp100 => "累计 100 XP",
            Achievement::Xp500 => "累计 500 XP",
            Achievement::FirstLesson => "完成 1 个微关卡",
            Achievement::GoalMet => "达成每日目标",
            Achievement::MistakeClear => "错题本清零",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Achievement::FirstCorrect => "答对第一道题",
            Achievement::Streak3 => "连续学习 3 天",
            Achievement::Streak7 => "连续学习 7 天",
            Achievement::Xp100 => "累计获得 100 XP",
            Achievement::Xp500 => "累计获得 500 XP",
            Achievement::FirstLesson => "闯过 1 个微关卡",
            Achievement::GoalMet => "完成一次今日目标",
            Achievement::MistakeClear => "把错题本清空一次",
        }
    }
}

/// 某学科在某一天的答题数（家长周报按学科统计正确率用）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectCounts {
    #[serde(default)]
    pub answered: u32,
    #[serde(default)]
    pub correct: u32,
}

/// 某一天的答题记录：总答题数 / 答对数 + 按学科拆分。老数据缺省为空。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayLog {
    #[serde(default)]
    pub answered: u32,
    #[serde(default)]
    pub correct: u32,
    #[serde(default)]
    pub by_subject: BTreeMap<String, SubjectCounts>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LearningStats {
    #[serde(default)]
    pub daily_xp: BTreeMap<String, u32>,
    /// 按天记录答题数与正确数（含分学科），供家长周报使用。
    #[serde(default)]
    pub daily_log: BTreeMap<String, DayLog>,
    #[serde(default)]
    pub streak: u32,
    #[serde(default)]
    pub longest_streak: u32,
    #[serde(default)]
    pub last_active_date: String,
    #[serde(default = "default_goal")]
    pub daily_goal: u32,
    #[serde(default)]
    pub correct_answers: u32,
    #[serde(default)]
    pub lessons_completed: u32,
    #[serde(default)]
    pub goal_days: Vec<String>,
    #[serde(default)]
    pub mistake_clears: u32,
    #[serde(default)]
    pub unlocked: BTreeMap<String, String>,
}

impl Default for LearningStats {
    fn default() -> Self {
        Self {
            daily_xp: BTreeMap::new(),
            daily_log: BTreeMap::new(),
            streak: 0,
            longest_streak: 0,
            last_active_date: String::new(),
            daily_goal: DEFAULT_GOAL,
            correct_answers: 0,
            lessons_completed: 0,
            goal_days: Vec::new(),
            mistake_clears: 0,
            unlocked: BTreeMap::new(),
        }
    }
}

impl LearningStats {
    pub fn load() -> Self {
        let mut stats: Self = LocalStorage::get(MOTIVATION_KEY).unwrap_or_default();
        if stats.daily_goal == 0 {
            stats.daily_goal = DEFAULT_GOAL;
        }
        stats
    }

    pub fn save(&self) {
        let _ = LocalStorage::set(MOTIVATION_KEY, self);
    }

    pub fn today_xp(&self, today: &str) -> u32 {
        let today = ensure_day(today);
        *self.daily_xp.get(&today).unwrap_or(&0)
    }

    pub fn total_xp(&self) -> u32 {
        self.daily_xp.values().sum()
    }

    pub fn current_streak(&self, today: &str) -> u32 {
        let today = ensure_day(today);
        if self.last_active_date == today {
            return self.streak;
        }
        if prev_day(&today).as_deref() == Some(self.last_active_date.as_str()) {
            return self.streak;
        }
        0
    }

    pub fn unlocked_count(&self) -> usize {
        Achievement::ALL
            .iter()
            .filter(|a| self.unlocked.contains_key(a.key()))
            .count()
    }

    pub fn is_unlocked(&self, achievement: Achievement) -> bool {
        self.unlocked.contains_key(achievement.key())
    }

    fn touch_day(&mut self, today: &str) {
        if self.last_active_date == today {
            return;
        }
        let continued = !self.last_active_date.is_empty()
            && prev_day(today).as_deref() == Some(self.last_active_date.as_str());
        self.streak = if continued {
            self.streak.saturating_add(1).max(1)
        } else {
            1
        };
        self.last_active_date = today.to_string();
        if self.streak > self.longest_streak {
            self.longest_streak = self.streak;
        }
    }

    fn record_goal_day(&mut self, today: &str) {
        let today_xp = *self.daily_xp.get(today).unwrap_or(&0);
        if today_xp >= self.daily_goal && !self.goal_days.iter().any(|d| d == today) {
            self.goal_days.push(today.to_string());
        }
    }

    fn unlock_new(&mut self, today: &str, newly: &mut Vec<Achievement>) {
        for achievement in Achievement::ALL {
            if self.unlocked.contains_key(achievement.key()) {
                continue;
            }
            let met = match achievement {
                Achievement::FirstCorrect => self.correct_answers >= 1,
                Achievement::Streak3 => self.longest_streak >= 3,
                Achievement::Streak7 => self.longest_streak >= 7,
                Achievement::Xp100 => self.total_xp() >= 100,
                Achievement::Xp500 => self.total_xp() >= 500,
                Achievement::FirstLesson => self.lessons_completed >= 1,
                Achievement::GoalMet => !self.goal_days.is_empty(),
                Achievement::MistakeClear => self.mistake_clears >= 1,
            };
            if met {
                self.unlocked
                    .insert(achievement.key().to_string(), today.to_string());
                newly.push(achievement);
            }
        }
    }

    /// 提交一次答案：答题即算当天学习（累计 streak），答对加 XP 并检查每日目标。
    pub fn record_answer(&mut self, today: &str, correct: bool) -> Vec<Achievement> {
        let today = ensure_day(today);
        self.touch_day(&today);
        if correct {
            self.correct_answers = self.correct_answers.saturating_add(1);
            let entry = self.daily_xp.entry(today.clone()).or_insert(0);
            *entry = entry.saturating_add(XP_PER_CORRECT);
            self.record_goal_day(&today);
        }
        let mut newly = Vec::new();
        self.unlock_new(&today, &mut newly);
        self.save();
        newly
    }

    /// 提交一次答案（带学科）：在 `record_answer` 的基础上按天、按学科记录答题数，
    /// 供家长周报统计做题数与正确率。
    pub fn record_answer_with(
        &mut self,
        today: &str,
        subject: Subject,
        correct: bool,
    ) -> Vec<Achievement> {
        let today = ensure_day(today);
        let log = self.daily_log.entry(today.clone()).or_default();
        log.answered = log.answered.saturating_add(1);
        let sc = log
            .by_subject
            .entry(subject_key(subject).to_string())
            .or_default();
        sc.answered = sc.answered.saturating_add(1);
        if correct {
            log.correct = log.correct.saturating_add(1);
            sc.correct = sc.correct.saturating_add(1);
        }
        self.record_answer(&today, correct)
    }

    /// 连击加成 XP：额外计入当天 XP 并检查每日目标与成就。
    pub fn record_combo_bonus(&mut self, today: &str, bonus_xp: u32) -> Vec<Achievement> {
        if bonus_xp == 0 {
            return Vec::new();
        }
        let today = ensure_day(today);
        let entry = self.daily_xp.entry(today.clone()).or_insert(0);
        *entry = entry.saturating_add(bonus_xp);
        self.record_goal_day(&today);
        let mut newly = Vec::new();
        self.unlock_new(&today, &mut newly);
        self.save();
        newly
    }

    pub fn record_lesson_complete(&mut self, today: &str) -> Vec<Achievement> {
        let today = ensure_day(today);
        self.touch_day(&today);
        self.lessons_completed = self.lessons_completed.saturating_add(1);
        let mut newly = Vec::new();
        self.unlock_new(&today, &mut newly);
        self.save();
        newly
    }

    pub fn record_mistake_clear(&mut self, today: &str) -> Vec<Achievement> {
        let today = ensure_day(today);
        self.mistake_clears = self.mistake_clears.saturating_add(1);
        let mut newly = Vec::new();
        self.unlock_new(&today, &mut newly);
        self.save();
        newly
    }

    pub fn set_goal(&mut self, goal: u32, today: &str) -> Vec<Achievement> {
        let today = ensure_day(today);
        if goal > 0 {
            self.daily_goal = goal;
        }
        self.record_goal_day(&today);
        let mut newly = Vec::new();
        self.unlock_new(&today, &mut newly);
        self.save();
        newly
    }

    /// 重置全部进度时清空 XP、连续打卡、成就等统计，保留每日目标设置。
    pub fn reset_progress_keep_goal(&mut self) {
        let goal = self.daily_goal;
        *self = Self::default();
        self.daily_goal = goal;
    }

    pub fn recent_days(&self, today: &str, count: usize) -> Vec<DayXp> {
        let today = ensure_day(today);
        let Some((y, m, d)) = parse_date(&today) else {
            return Vec::new();
        };
        let base = days_from_civil(y, m, d);
        let mut days = Vec::with_capacity(count);
        for offset in (0..count as i64).rev() {
            let date = civil_from_days(base - offset);
            let xp = *self.daily_xp.get(&date).unwrap_or(&0);
            days.push(DayXp {
                label: if offset == 0 {
                    "今天".to_string()
                } else {
                    weekday_label(&date).to_string()
                },
                is_today: offset == 0,
                xp,
                date,
            });
        }
        days
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayXp {
    pub date: String,
    pub label: String,
    pub xp: u32,
    pub is_today: bool,
}

fn ensure_day(today: &str) -> String {
    if today.is_empty() {
        local_today()
    } else {
        today.to_string()
    }
}

pub fn local_today() -> String {
    let now = js_sys::Date::new_0();
    let y = now.get_full_year() as i32;
    let m = now.get_month() + 1;
    let d = now.get_date();
    format!("{y:04}-{m:02}-{d:02}")
}

pub(crate) fn parse_date(s: &str) -> Option<(i32, u32, u32)> {
    let mut parts = s.split('-');
    let y = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    let d = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

pub(crate) fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub(crate) fn civil_from_days(z: i64) -> String {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn prev_day(date: &str) -> Option<String> {
    let (y, m, d) = parse_date(date)?;
    Some(civil_from_days(days_from_civil(y, m, d) - 1))
}

fn weekday_label(date: &str) -> &'static str {
    const NAMES: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
    match parse_date(date) {
        Some((y, m, d)) => {
            let days = days_from_civil(y, m, d);
            NAMES[((days + 4).rem_euclid(7)) as usize]
        }
        None => "",
    }
}

#[component]
pub fn MotivationPanel(
    stats: LearningStats,
    today: String,
    on_set_goal: EventHandler<u32>,
) -> Element {
    let mut show_picker = use_signal(|| false);

    let today = ensure_day(&today);
    let today_xp = stats.today_xp(&today);
    let goal = stats.daily_goal.max(1);
    let pct = ((today_xp.min(goal) * 100) / goal).min(100);
    let met = today_xp >= goal;
    let remaining = goal.saturating_sub(today_xp);
    let need_more = (remaining + XP_PER_CORRECT - 1) / XP_PER_CORRECT;
    let streak = stats.current_streak(&today);
    let days = stats.recent_days(&today, 7);
    let week_total: u32 = days.iter().map(|d| d.xp).sum();
    let max_xp = days.iter().map(|d| d.xp).max().unwrap_or(0);
    let unlocked_count = stats.unlocked_count();
    let total_badges = Achievement::ALL.len();

    rsx! {
        div { class: "space-y-4",
            div { class: "grid grid-cols-1 sm:grid-cols-2 gap-4",
                // 今日目标
                div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 space-y-3",
                    div { class: "flex items-center justify-between gap-2",
                        div { class: "text-sm font-extrabold text-slate-700", "🎯 今日目标" }
                        button {
                            class: "px-3 py-1.5 rounded-xl bg-amber-50 border border-amber-200 text-amber-700 text-xs font-extrabold",
                            onclick: move |_| show_picker.toggle(),
                            "目标 {goal} XP ▾"
                        }
                    }
                    if *show_picker.read() {
                        div { class: "grid grid-cols-4 gap-2",
                            for option in GOAL_OPTIONS {
                                button {
                                    key: "goal-{option}",
                                    class: if option == goal { "py-2 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 text-[#0284c7] text-sm font-extrabold" } else { "py-2 rounded-xl border-2 border-slate-200 bg-white text-slate-600 text-sm font-extrabold" },
                                    onclick: move |_| {
                                        on_set_goal.call(option);
                                        show_picker.set(false);
                                    },
                                    "{option} XP"
                                }
                            }
                        }
                    }
                    div { class: "h-4 rounded-full bg-slate-100 overflow-hidden",
                        div {
                            class: if met { "h-full bg-[#58cc02] transition-all" } else { "h-full bg-[#ffc800] transition-all" },
                            style: "width: {pct}%",
                        }
                    }
                    div { class: "flex items-center justify-between text-xs font-extrabold",
                        span { class: "text-slate-500", "{today_xp} / {goal} XP" }
                        if met {
                            span { class: "text-[#46a302]", "已达成 ✓" }
                        } else {
                            span { class: "text-amber-600", "还差 {remaining} XP" }
                        }
                    }
                    if met {
                        div { class: "eq-pop p-3 rounded-2xl bg-[#d7ffb8] border-2 border-[#58cc02] text-sm font-extrabold text-[#3f8f02]",
                            "🎉 今日目标已达成！继续保持，明天再来打卡～"
                        }
                    } else {
                        div { class: "p-3 rounded-2xl bg-amber-50 border-2 border-amber-100 text-xs font-bold text-amber-700",
                            "每答对一题 +{XP_PER_CORRECT} XP，今天再答对 {need_more} 题就能达成目标！"
                        }
                    }
                }

                // 连续打卡
                div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 flex items-center gap-4",
                    div {
                        class: if streak > 0 { "w-16 h-16 rounded-full bg-orange-50 border-2 border-orange-200 flex items-center justify-center text-3xl shrink-0" } else { "w-16 h-16 rounded-full bg-slate-100 border-2 border-slate-200 flex items-center justify-center text-3xl shrink-0 opacity-50" },
                        "🔥"
                    }
                    div { class: "flex-1 min-w-0",
                        div { class: "text-xs font-extrabold text-slate-400", "连续打卡" }
                        div { class: "text-2xl font-extrabold text-slate-800", "{streak} 天" }
                        div { class: "text-xs font-bold text-slate-500", "最长连续纪录：{stats.longest_streak} 天" }
                    }
                }
            }

            // 最近 7 天 XP
            div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 space-y-3",
                div { class: "flex items-center justify-between gap-2",
                    div { class: "text-sm font-extrabold text-slate-700", "📅 最近 7 天" }
                    span { class: "text-xs font-bold text-slate-400", "共获得 {week_total} XP" }
                }
                div { class: "grid grid-cols-7 gap-2 items-end",
                    for day in days {
                        {
                            let bar_h = if max_xp == 0 || day.xp == 0 { 4 } else { 10 + day.xp.min(max_xp) * 46 / max_xp };
                            let bar_cls = if day.is_today { "w-full rounded-t-lg bg-[#58cc02]" } else { "w-full rounded-t-lg bg-sky-300" };
                            rsx! {
                                div { key: "{day.date}", class: "flex flex-col items-center gap-1.5 min-w-0",
                                    div { class: "h-16 w-full flex items-end justify-center",
                                        div {
                                            class: "{bar_cls}",
                                            style: "height: {bar_h}px",
                                            title: "{day.date}: {day.xp} XP",
                                        }
                                    }
                                    span { class: if day.is_today { "text-[11px] font-extrabold text-[#46a302]" } else { "text-[11px] font-bold text-slate-400" }, "{day.label}" }
                                    span { class: "text-[10px] font-extrabold text-slate-500", if day.xp > 0 { "{day.xp}" } else { "·" } }
                                }
                            }
                        }
                    }
                }
            }

            // 成就徽章墙
            div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 space-y-3",
                div { class: "flex items-center justify-between gap-2",
                    div { class: "text-sm font-extrabold text-slate-700", "🏅 成就徽章" }
                    span { class: "text-xs font-extrabold text-amber-600", "{unlocked_count} / {total_badges} 已解锁" }
                }
                div { class: "grid grid-cols-2 sm:grid-cols-4 gap-2.5",
                    for achievement in Achievement::ALL {
                        {
                            let unlocked = stats.is_unlocked(achievement);
                            let card_cls = if unlocked {
                                "p-3 rounded-2xl border-2 border-amber-300 bg-amber-50 flex flex-col items-center gap-1 text-center eq-pop"
                            } else {
                                "p-3 rounded-2xl border-2 border-slate-200 bg-slate-50 flex flex-col items-center gap-1 text-center opacity-60"
                            };
                            let date_text = stats
                                .unlocked
                                .get(achievement.key())
                                .map(|d| format!("已解锁 · {d}"))
                                .unwrap_or_else(|| achievement.desc().to_string());
                            rsx! {
                                div { key: "{achievement.key()}", class: "{card_cls}",
                                    div { class: "text-3xl", if unlocked { "{achievement.emoji()}" } else { "🔒" } }
                                    div { class: "text-xs font-extrabold text-slate-700", "{achievement.title()}" }
                                    div { class: "text-[10px] font-bold text-slate-400 leading-tight", "{date_text}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

use std::collections::BTreeMap;

use edu_quest_core::Lesson;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

/// 连对第 2 题起，每多连对一题额外奖励的 XP。
pub const XP_PER_COMBO_BONUS: u32 = 2;
/// 连击奖励最多累计到多少档（上限 5 档 = +10 XP），避免 XP 膨胀。
pub const MAX_COMBO_BONUS_STEPS: u32 = 5;
/// 三颗星的正确率阈值。
pub const THREE_STAR_ACCURACY: u8 = 90;
/// 两颗星的正确率阈值。
pub const TWO_STAR_ACCURACY: u8 = 70;

/// 单次关卡/复习会话内的连击状态：答对递增，答错清零。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ComboState {
    pub current: u32,
    pub best: u32,
}

impl ComboState {
    /// 记录一次作答，返回本题应得的连击加成 XP。
    pub fn on_answer(&mut self, correct: bool) -> u32 {
        if correct {
            self.current = self.current.saturating_add(1);
            if self.current > self.best {
                self.best = self.current;
            }
            self.bonus_xp()
        } else {
            self.current = 0;
            0
        }
    }

    pub fn bonus_xp(&self) -> u32 {
        if self.current >= 2 {
            (self.current - 1).min(MAX_COMBO_BONUS_STEPS) * XP_PER_COMBO_BONUS
        } else {
            0
        }
    }

    pub fn is_hot(&self) -> bool {
        self.current >= 2
    }
}

/// 根据首次作答正确率换算星级：≥90% 三星，≥70% 两星，其余一星。
pub fn stars_for_accuracy(accuracy: u8) -> u8 {
    if accuracy >= THREE_STAR_ACCURACY {
        3
    } else if accuracy >= TWO_STAR_ACCURACY {
        2
    } else {
        1
    }
}

pub fn format_duration(ms: f64) -> String {
    let secs = (ms.max(0.0) / 1000.0).round() as u64;
    format!("{}:{:02}", secs / 60, secs % 60)
}

pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

/// 打乱题目顺序（Fisher–Yates），不改变题目内容；复习关由调用方负责跳过。
pub fn shuffle_lesson(lesson: &Lesson) -> Lesson {
    let mut shuffled = lesson.clone();
    let n = shuffled.questions.len();
    for i in (1..n).rev() {
        let j = ((js_sys::Math::random() * (i + 1) as f64).floor() as usize).min(i);
        shuffled.questions.swap(i, j);
    }
    shuffled
}

/// 每册独立存储的关卡最佳星级：lesson_id -> 1..=3。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StarStore {
    #[serde(default)]
    pub best: BTreeMap<String, u8>,
}

impl StarStore {
    pub fn load(bank_id: &str) -> Self {
        LocalStorage::get(stars_key(bank_id)).unwrap_or_default()
    }

    pub fn save(&self, bank_id: &str) {
        let _ = LocalStorage::set(stars_key(bank_id), self);
    }

    /// 没做过返回 None；做过返回历史最佳星级。
    pub fn best(&self, lesson_id: &str) -> Option<u8> {
        self.best.get(lesson_id).copied()
    }

    /// 清掉某关的最佳星级，返回是否原本有记录。
    pub fn clear(&mut self, lesson_id: &str) -> bool {
        self.best.remove(lesson_id).is_some()
    }

    /// 记录一次通关星级，只保留更高的成绩。
    pub fn record(&mut self, lesson_id: &str, stars: u8) -> u8 {
        let stars = stars.clamp(1, 3);
        let entry = self.best.entry(lesson_id.to_string()).or_insert(0);
        if stars > *entry {
            *entry = stars;
        }
        *entry
    }
}

pub fn stars_key(bank_id: &str) -> String {
    format!("starsprout_stars_v1_{bank_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_grows_and_resets() {
        let mut combo = ComboState::default();
        assert_eq!(combo.on_answer(true), 0);
        assert_eq!(combo.on_answer(true), 2);
        assert_eq!(combo.on_answer(true), 4);
        assert_eq!(combo.current, 3);
        assert!(combo.is_hot());
        for _ in 0..10 {
            combo.on_answer(true);
        }
        assert_eq!(combo.bonus_xp(), MAX_COMBO_BONUS_STEPS * XP_PER_COMBO_BONUS);
        assert_eq!(combo.on_answer(false), 0);
        assert_eq!(combo.current, 0);
        assert_eq!(combo.best, 12);
        assert!(!combo.is_hot());
    }

    #[test]
    fn stars_thresholds() {
        assert_eq!(stars_for_accuracy(100), 3);
        assert_eq!(stars_for_accuracy(90), 3);
        assert_eq!(stars_for_accuracy(89), 2);
        assert_eq!(stars_for_accuracy(70), 2);
        assert_eq!(stars_for_accuracy(69), 1);
        assert_eq!(stars_for_accuracy(0), 1);
    }

    #[test]
    fn star_store_keeps_best() {
        let mut store = StarStore::default();
        assert_eq!(store.best("l1"), None);
        assert_eq!(store.record("l1", 2), 2);
        assert_eq!(store.record("l1", 1), 2);
        assert_eq!(store.record("l1", 3), 3);
        assert_eq!(store.best("l1"), Some(3));
    }

    #[test]
    fn duration_format() {
        assert_eq!(format_duration(0.0), "0:00");
        assert_eq!(format_duration(65_000.0), "1:05");
        assert_eq!(format_duration(3_600_000.0), "60:00");
    }
}

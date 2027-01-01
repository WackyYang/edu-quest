use std::collections::BTreeMap;

use edu_quest_core::{Lesson, Question, UserProgress};
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

pub const MASTERY_KEY: &str = "starsprout_mastery_v1";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionMastery {
    pub correct: u32,
    pub wrong: u32,
    /// 最近一次是否答对；用于推荐时优先巩固刚答错的题。
    pub last_correct: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MasteryStore {
    #[serde(default)]
    pub lessons: BTreeMap<String, BTreeMap<String, QuestionMastery>>,
}

impl MasteryStore {
    pub fn load() -> Self {
        LocalStorage::get(MASTERY_KEY).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = LocalStorage::set(MASTERY_KEY, self);
    }

    pub fn record(&mut self, lesson_id: &str, question_id: &str, correct: bool) {
        let entry = self
            .lessons
            .entry(lesson_id.to_string())
            .or_default()
            .entry(question_id.to_string())
            .or_default();
        if correct {
            entry.correct += 1;
        } else {
            entry.wrong += 1;
        }
        entry.last_correct = correct;
    }

    /// 某关已掌握（至少答对过一次）的题目数量。
    pub fn mastered_count(&self, lesson_id: &str, total_questions: usize) -> usize {
        let Some(map) = self.lessons.get(lesson_id) else {
            return 0;
        };
        let mastered = map.values().filter(|m| m.correct > 0).count();
        mastered.min(total_questions)
    }
}

/// 返回 (已掌握题数, 本关总题数)。
pub fn lesson_progress(store: &MasteryStore, lesson: &Lesson) -> (usize, usize) {
    let total = lesson.questions.len();
    (store.mastered_count(&lesson.id, total), total)
}

/// 掌握度百分比（0..=100）。
pub fn lesson_percent(store: &MasteryStore, lesson: &Lesson) -> u32 {
    let (mastered, total) = lesson_progress(store, lesson);
    if total == 0 {
        return 100;
    }
    (mastered as u32 * 100 / total as u32).min(100)
}

/// 今日推荐：优先推荐掌握度最低、或还没通关的关卡；已通关且全部掌握的关卡不再推荐。
pub fn recommend_lesson<'a>(
    lessons: &'a [Lesson],
    progress: &UserProgress,
    store: &MasteryStore,
) -> Option<&'a Lesson> {
    let mut best: Option<(&Lesson, u32, bool)> = None;
    for lesson in lessons {
        let done = progress.is_completed(&lesson.id);
        let percent = lesson_percent(store, lesson);
        if done && percent >= 100 {
            continue;
        }
        let replace = match best {
            None => true,
            Some((_, best_percent, best_done)) => {
                (percent, done) < (best_percent, best_done)
            }
        };
        if replace {
            best = Some((lesson, percent, done));
        }
    }
    best.map(|(lesson, _, _)| lesson)
}

fn same_kind(a: &Question, b: &Question) -> bool {
    std::mem::discriminant(&a.payload) == std::mem::discriminant(&b.payload)
}

fn pick_from_lesson(
    lesson: &Lesson,
    current: &Question,
    done_ids: &[String],
) -> Option<Question> {
    let is_done = |q: &Question| q.id == current.id || done_ids.iter().any(|id| id == &q.id);
    lesson
        .questions
        .iter()
        .find(|q| !is_done(q) && same_kind(q, current))
        .or_else(|| lesson.questions.iter().find(|q| !is_done(q)))
        .cloned()
}

/// 为「再练一道」挑一道同知识点（原关卡）里还没做过的新题，同题型优先。
pub fn pick_practice_question(
    all_lessons: &[Lesson],
    fallback_lesson: &Lesson,
    current: &Question,
    done_ids: &[String],
) -> Option<Question> {
    let source = all_lessons
        .iter()
        .find(|l| l.id == current.node_id)
        .unwrap_or(fallback_lesson);
    pick_from_lesson(source, current, done_ids)
        .or_else(|| pick_from_lesson(fallback_lesson, current, done_ids))
}

#[cfg(test)]
mod tests {
    use super::*;
    use edu_quest_core::load_lessons_from_json;

    const RAW: &str = include_str!("../../../assets/curriculum/g1_s1.json");

    #[test]
    fn mastery_counts_questions_answered_correctly() {
        let mut store = MasteryStore::default();
        store.record("l1", "q1", true);
        store.record("l1", "q1", false);
        store.record("l1", "q2", false);
        assert_eq!(store.mastered_count("l1", 10), 1);
        assert_eq!(store.mastered_count("missing", 10), 0);
    }

    #[test]
    fn recommendation_prefers_lowest_mastery_unfinished_lesson() {
        let lessons = load_lessons_from_json(RAW).unwrap();
        let mut progress = UserProgress::default();
        let mut store = MasteryStore::default();
        // 第 1 关全部掌握并通关，第 2 关掌握一半但未通关 → 推荐第 2 关。
        for q in &lessons[0].questions {
            store.record(&lessons[0].id, &q.id, true);
        }
        progress.record_lesson_complete(&lessons[0]);
        for q in lessons[1].questions.iter().take(5) {
            store.record(&lessons[1].id, &q.id, true);
        }
        let rec = recommend_lesson(&lessons, &progress, &store).unwrap();
        assert_eq!(rec.id, lessons[1].id);
    }

    #[test]
    fn practice_pick_prefers_same_kind_and_skips_done() {
        let lessons = load_lessons_from_json(RAW).unwrap();
        let lesson = &lessons[0];
        let current = &lesson.questions[0];
        let picked = pick_practice_question(&lessons, lesson, current, &[current.id.clone()]).unwrap();
        assert_ne!(picked.id, current.id);
        assert!(same_kind(&picked, current));

        let all_done: Vec<String> = lesson.questions.iter().map(|q| q.id.clone()).collect();
        assert!(pick_practice_question(&lessons, lesson, current, &all_done).is_none());
    }
}

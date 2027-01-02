use edu_quest_core::Subject;
use gloo_storage::{LocalStorage, Storage};

use crate::game;
use crate::hanzi::HanziStore;
use crate::mastery::{self, MasteryStore};
use crate::mistakes::{self, MistakeBook};
use crate::motivation::{self, LearningStats};
use crate::quest::{self, QuestStore};
use crate::BANKS;

/// 清掉错题本里属于这些题目的条目。
pub fn clear_mistake_questions(book: &mut MistakeBook, question_ids: &[String]) {
    book.entries
        .retain(|entry| !question_ids.iter().any(|id| id == &entry.question_id));
}

/// 重置单个关卡：闯关进度、掌握度、错题、汉字认/写状态和按册星级。
pub fn reset_lesson(
    subject: Subject,
    node_id: &str,
    question_ids: &[String],
    hanzi_chars: &[String],
) {
    let mut quest_store = QuestStore::load();
    quest_store.clear_node(subject, node_id);
    quest_store.save();

    let mut mastery_store = MasteryStore::load();
    mastery_store.lessons.remove(node_id);
    mastery_store.save();

    if !question_ids.is_empty() {
        let mut book = MistakeBook::load();
        clear_mistake_questions(&mut book, question_ids);
        book.save();
    }

    if !hanzi_chars.is_empty() {
        let mut hanzi_store = HanziStore::load();
        hanzi_store.clear_chars(hanzi_chars);
        hanzi_store.save();
    }

    for bank in BANKS {
        let mut stars = game::StarStore::load(bank.id);
        if stars.clear(node_id) {
            stars.save(bank.id);
        }
    }
}

/// 重置全部学习进度：清空 `starsprout_*` 下的进度数据，保留每日目标等设置。
pub fn reset_all_progress() {
    for bank in BANKS {
        let _ = LocalStorage::delete(game::stars_key(bank.id));
        let _ = LocalStorage::delete(crate::progress_key(bank.id));
    }
    let _ = LocalStorage::delete(quest::QUEST_KEY);
    let _ = LocalStorage::delete(quest::LEGACY_QUEST_KEY);
    let _ = LocalStorage::delete(mastery::MASTERY_KEY);
    let _ = LocalStorage::delete(mistakes::MISTAKES_KEY);
    let _ = LocalStorage::delete(crate::hanzi::HANZI_KEY);
    let _ = LocalStorage::delete(crate::daily_challenge::CHALLENGE_KEY);

    let mut stats = LearningStats::load();
    stats.reset_progress_keep_goal();
    stats.save();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_quest_node_keeps_other_nodes() {
        let mut store = QuestStore::default();
        let world = store
            .worlds
            .entry(quest::subject_key(Subject::Math).to_string())
            .or_default();
        world.record_result("math_l1", 100);
        world.record_result("math_l2", 90);
        store.clear_node(Subject::Math, "math_l1");
        let world = store.world(Subject::Math);
        assert!(!world.is_passed("math_l1"));
        assert_eq!(world.best_accuracy("math_l1"), None);
        assert!(world.is_passed("math_l2"));
        assert_eq!(world.best_accuracy("math_l2"), Some(90));
    }

    #[test]
    fn clear_mistake_questions_only_removes_matching() {
        let mut book = MistakeBook::default();
        book.record_wrong("q1", Subject::Chinese, "2026-12-31");
        book.record_wrong("q2", Subject::Chinese, "2026-12-31");
        clear_mistake_questions(&mut book, &["q1".to_string()]);
        assert_eq!(book.entries.len(), 1);
        assert_eq!(book.entries[0].question_id, "q2");
    }
}

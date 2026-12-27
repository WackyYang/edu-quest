pub mod engine;
pub mod schema;

pub use engine::{Answer, LessonSession, LessonSummary, QueuedQuestion, UserProgress};
pub use schema::{compose_pinyin, Lesson, MathVisual, Question, QuestionPayload, Subject};

/// 从 JSON 字符串解析课程列表
pub fn load_lessons_from_json(json: &str) -> Result<Vec<Lesson>, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_g1_s1_bank_parses_and_requeues_mistakes() {
        let raw = include_str!("../../../assets/curriculum/g1_s1.json");
        let lessons = load_lessons_from_json(raw).expect("g1_s1.json should parse cleanly");
        assert_eq!(lessons.len(), 8);
        assert_eq!(lessons.iter().map(|l| l.questions.len()).sum::<usize>(), 48);

        let mut session = LessonSession::new(lessons[0].clone());
        let first_id = session.current().unwrap().question.id.clone();

        // 故意答错第 1 题，应回到队列末尾
        let wrong = Answer::Pinyin {
            initial: "p".into(),
            final_vowel: "a".into(),
            tone: 2,
        };
        assert_eq!(session.check_answer(&wrong), Some(false));
        session.advance(false);
        assert_eq!(session.remaining(), 6);
        assert_ne!(session.current().unwrap().question.id, first_id);
    }

    #[test]
    fn pinyin_composer_applies_tone_marks() {
        assert_eq!(compose_pinyin(Some("b"), Some("a"), Some(1)), "bā");
        assert_eq!(compose_pinyin(Some("m"), Some("a"), Some(3)), "mǎ");
        assert_eq!(compose_pinyin(Some("t"), Some("u"), Some(4)), "tù");
    }

    #[test]
    fn progress_stops_when_all_lessons_completed() {
        let raw = include_str!("../../../assets/curriculum/g1_s1.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let mut progress = UserProgress::default();
        assert!(!progress.all_completed(&lessons));
        for lesson in &lessons {
            progress.record_lesson_complete(lesson);
        }
        assert!(progress.all_completed(&lessons));
        assert!(progress.next_incomplete(&lessons).is_none());
    }
}

use std::collections::{HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::schema::{Lesson, Question, QuestionPayload};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Choice(usize),
    Pinyin {
        initial: String,
        final_vowel: String,
        tone: u8,
    },
    WordOrder(Vec<usize>),
    Math(i32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedQuestion {
    pub question: Question,
    pub is_retry: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProgress {
    pub streak: u32,
    pub xp: u32,
    pub shields: u32,
    pub completed_ids: Vec<String>,
}

impl Default for UserProgress {
    fn default() -> Self {
        Self {
            streak: 1,
            xp: 0,
            shields: 5,
            completed_ids: Vec::new(),
        }
    }
}

impl UserProgress {
    pub fn is_completed(&self, lesson_id: &str) -> bool {
        self.completed_ids.iter().any(|id| id == lesson_id)
    }

    pub fn next_incomplete<'a>(&self, lessons: &'a [Lesson]) -> Option<&'a Lesson> {
        lessons.iter().find(|l| !self.is_completed(&l.id))
    }

    pub fn all_completed(&self, lessons: &[Lesson]) -> bool {
        !lessons.is_empty() && lessons.iter().all(|l| self.is_completed(&l.id))
    }

    pub fn record_lesson_complete(&mut self, lesson: &Lesson) {
        if !self.is_completed(&lesson.id) {
            self.completed_ids.push(lesson.id.clone());
            self.streak += 1;
        }
        self.xp += lesson.xp;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Debug, Clone)]
pub struct LessonSummary {
    pub lesson_id: String,
    pub xp_earned: u32,
    pub first_try_accuracy: u8,
    pub mistakes_conquered: usize,
}

/// 多邻国式微关卡引擎：答错题目自动插回队尾，直到本关内真正答对。
#[derive(Debug, Clone)]
pub struct LessonSession {
    pub lesson: Lesson,
    queue: VecDeque<QueuedQuestion>,
    initial_total: usize,
    first_try_seen: HashSet<String>,
    first_try_correct: usize,
    mistake_count: usize,
}

impl LessonSession {
    pub fn new(lesson: Lesson) -> Self {
        let initial_total = lesson.questions.len();
        let queue = lesson
            .questions
            .iter()
            .cloned()
            .map(|question| QueuedQuestion {
                question,
                is_retry: false,
            })
            .collect();
        Self {
            lesson,
            queue,
            initial_total,
            first_try_seen: HashSet::new(),
            first_try_correct: 0,
            mistake_count: 0,
        }
    }

    pub fn current(&self) -> Option<&QueuedQuestion> {
        self.queue.front()
    }

    pub fn remaining(&self) -> usize {
        self.queue.len()
    }

    pub fn initial_total(&self) -> usize {
        self.initial_total
    }

    pub fn progress_percent(&self) -> u8 {
        if self.initial_total == 0 {
            return 100;
        }
        let done = self.initial_total.saturating_sub(self.queue.len());
        ((done * 100) / self.initial_total).min(100) as u8
    }

    pub fn is_finished(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn check_answer(&mut self, answer: &Answer) -> Option<bool> {
        let current = self.queue.front()?;
        let is_correct = match (&current.question.payload, answer) {
            (QuestionPayload::MultipleChoice { correct_index, .. }, Answer::Choice(idx)) => {
                idx == correct_index
            }
            (
                QuestionPayload::PinyinBuild {
                    answer_initial,
                    answer_final,
                    answer_tone,
                    ..
                },
                Answer::Pinyin {
                    initial,
                    final_vowel,
                    tone,
                },
            ) => {
                initial == answer_initial && final_vowel == answer_final && tone == answer_tone
            }
            (QuestionPayload::WordOrder { correct_order, .. }, Answer::WordOrder(order)) => {
                order == correct_order
            }
            (QuestionPayload::MathInput { answer: expected, .. }, Answer::Math(val)) => {
                val == expected
            }
            _ => false,
        };

        let qid = current.question.id.clone();
        if self.first_try_seen.insert(qid) {
            if is_correct {
                self.first_try_correct += 1;
            } else {
                self.mistake_count += 1;
            }
        }
        Some(is_correct)
    }

    pub fn advance(&mut self, was_correct: bool) {
        if let Some(mut item) = self.queue.pop_front() {
            if !was_correct {
                item.is_retry = true;
                self.queue.push_back(item);
            }
        }
    }

    pub fn skip_current(&mut self) {
        self.advance(false);
    }

    pub fn summary(&self) -> LessonSummary {
        let acc = if self.initial_total == 0 {
            100
        } else {
            ((self.first_try_correct * 100) / self.initial_total) as u8
        };
        LessonSummary {
            lesson_id: self.lesson.id.clone(),
            xp_earned: self.lesson.xp,
            first_try_accuracy: acc,
            mistakes_conquered: self.mistake_count,
        }
    }
}

use std::collections::{HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::schema::{Lesson, Question, QuestionPayload};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Choice(usize),
    Pinyin {
        initial: String,
        medial: Option<String>,
        final_vowel: String,
        tone: u8,
    },
    WordOrder(Vec<usize>),
    WordBuild(Vec<String>),
    Math(i32),
    ReadAloud { transcript: String },
    Trace { score: u32 },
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

    /// The question that will be shown after the current one, if any.
    pub fn upcoming(&self) -> Option<&QueuedQuestion> {
        self.queue.get(1)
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

    /// 首次作答就答对的题目数（与 `summary().first_try_accuracy` 同一口径）。
    pub fn first_try_correct(&self) -> usize {
        self.first_try_correct
    }

    pub fn check_answer(&mut self, answer: &Answer) -> Option<bool> {
        let current = self.queue.front()?;
        let is_correct = match (&current.question.payload, answer) {
            (
                QuestionPayload::MultipleChoice { correct_index, .. }
                | QuestionPayload::ListeningChoice { correct_index, .. },
                Answer::Choice(idx),
            ) => idx == correct_index,
            (
                QuestionPayload::PinyinReading { question, .. }
                | QuestionPayload::PassageReading { question, .. }
                | QuestionPayload::StoryRead { question, .. },
                Answer::Choice(idx),
            ) => idx == &question.correct_index,
            (
                QuestionPayload::ReadAloud {
                    target_text,
                    min_score,
                    ..
                },
                Answer::ReadAloud { transcript },
            ) => speech_score(transcript, target_text) >= *min_score,
            (
                QuestionPayload::PinyinBuild {
                    answer_initial,
                    answer_medial,
                    answer_final,
                    answer_tone,
                    ..
                },
                Answer::Pinyin {
                    initial,
                    medial,
                    final_vowel,
                    tone,
                },
            ) => {
                initial == answer_initial
                    && medial.as_ref() == answer_medial.as_ref()
                    && final_vowel == answer_final
                    && tone == answer_tone
            }
            (QuestionPayload::WordOrder { correct_order, .. }, Answer::WordOrder(order)) => {
                order == correct_order
            }
            (QuestionPayload::WordBuild { answer, .. }, Answer::WordBuild(built)) => built == answer,
            (QuestionPayload::MathInput { answer: expected, .. }, Answer::Math(val)) => {
                val == expected
            }
            (QuestionPayload::NumberLine { answer: expected, .. }, Answer::Math(val)) => {
                val == expected
            }
            (
                QuestionPayload::MakeTen { left, right, .. },
                Answer::Math(moved),
            ) => *moved == 10 - left && *moved > 0 && *moved < *right,
            (QuestionPayload::ShapeChoice { correct_index, .. }, Answer::Choice(idx)) => {
                idx == correct_index
            }
            (QuestionPayload::TraceWrite { min_score, .. }, Answer::Trace { score }) => {
                *score >= u32::from(*min_score)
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

    /// 在下一题位置插入一道“再练一道”的同类题，并把它计入本关总题数。
    pub fn inject_practice(&mut self, question: Question) {
        self.initial_total += 1;
        self.queue.push_front(QueuedQuestion {
            question,
            is_retry: false,
        });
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


/// 语音跟读评分（0–100）：把识别文本与目标文本规范化后计算字符级编辑距离相似度。
pub fn speech_score(recognized: &str, target: &str) -> u8 {
    let a: Vec<char> = normalize_speech(recognized).chars().collect();
    let b: Vec<char> = normalize_speech(target).chars().collect();
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    let max_len = a.len().max(b.len());
    let dist = levenshtein(&a, &b);
    let score = ((max_len - dist.min(max_len)) * 100) / max_len;
    score.min(100) as u8
}

fn normalize_speech(text: &str) -> String {
    text.chars()
        .flat_map(|c| c.to_lowercase())
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn levenshtein(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

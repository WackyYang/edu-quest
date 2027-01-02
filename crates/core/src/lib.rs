pub mod challenge;
pub mod engine;
pub mod schema;

pub use challenge::{
    challenge_stars, DailyChallengeOutcome, DailyChallengeRecord, CHALLENGE_QUESTIONS,
    THREE_STAR_ACCURACY, TWO_STAR_ACCURACY,
};
pub use engine::{speech_score, Answer, LessonSession, LessonSummary, QueuedQuestion, UserProgress};
pub use schema::{
    compose_pinyin, compose_pinyin_with_medial, Lesson, MathVisual, PassageLine, Question, QuestionPayload, ReadingLine,
    ReadingPassage, ReadingQuestion, StoryPage, Subject,
};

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
        assert_eq!(lessons.iter().map(|l| l.questions.len()).sum::<usize>(), 80);

        let mut session = LessonSession::new(lessons[0].clone());
        let first_id = session.current().unwrap().question.id.clone();

        // 故意答错第 1 题，应回到队列末尾
        let wrong = Answer::Pinyin {
            initial: "p".into(),
            medial: None,
            final_vowel: "a".into(),
            tone: 2,
        };
        assert_eq!(session.check_answer(&wrong), Some(false));
        session.advance(false);
        assert_eq!(session.remaining(), lessons[0].questions.len());
        assert_ne!(session.current().unwrap().question.id, first_id);
    }

    #[test]
    fn first_try_correct_counts_only_first_attempt_per_question() {
        let raw = include_str!("../../../assets/curriculum/g1_s1.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let lesson = lessons
            .iter()
            .find(|l| {
                l.questions
                    .iter()
                    .any(|q| matches!(q.payload, QuestionPayload::MultipleChoice { .. }))
            })
            .expect("题库应包含选择题")
            .clone();
        let questions: Vec<Question> = lesson
            .questions
            .iter()
            .filter(|q| matches!(q.payload, QuestionPayload::MultipleChoice { .. }))
            .cloned()
            .collect();
        let total = questions.len();
        let answer_index = match &questions[0].payload {
            QuestionPayload::MultipleChoice { correct_index, .. } => *correct_index,
            _ => unreachable!(),
        };
        let mut session = LessonSession::new(Lesson {
            questions,
            ..lesson
        });
        assert_eq!(session.first_try_correct(), 0);
        assert_eq!(session.check_answer(&Answer::Choice(answer_index)), Some(true));
        assert_eq!(session.first_try_correct(), 1);
        // 同一题再检查一次不会重复计数。
        assert_eq!(session.check_answer(&Answer::Choice(answer_index)), Some(true));
        assert_eq!(session.first_try_correct(), 1);
        assert_eq!(
            session.summary().first_try_accuracy,
            (100 / total) as u8
        );
    }

    #[test]
    fn pinyin_composer_applies_tone_marks() {
        assert_eq!(compose_pinyin(Some("b"), Some("a"), Some(1)), "bā");
        assert_eq!(compose_pinyin(Some("m"), Some("a"), Some(3)), "mǎ");
        assert_eq!(compose_pinyin(Some("t"), Some("u"), Some(4)), "tù");
    }

    #[test]
    fn pinyin_composer_handles_compound_and_nasal_finals() {
        // 有 a 标 a
        assert_eq!(compose_pinyin(Some("b"), Some("ang"), Some(1)), "bāng");
        assert_eq!(compose_pinyin(Some("x"), Some("iao"), Some(3)), "xiǎo");
        // 无 a 找 o、e
        assert_eq!(compose_pinyin(Some("g"), Some("ou"), Some(3)), "gǒu");
        assert_eq!(compose_pinyin(Some("m"), Some("en"), Some(2)), "mén");
        assert_eq!(compose_pinyin(Some("q"), Some("ie"), Some(1)), "qiē");
        assert_eq!(compose_pinyin(Some("n"), Some("üe"), Some(4)), "nüè");
        // i u 并列标在后
        assert_eq!(compose_pinyin(Some("l"), Some("iu"), Some(2)), "liú");
        assert_eq!(compose_pinyin(Some("sh"), Some("ui"), Some(3)), "shuǐ");
        // i 标调去点
        assert_eq!(compose_pinyin(Some("l"), Some("in"), Some(2)), "lín");
        assert_eq!(compose_pinyin(Some("x"), Some("in"), Some(1)), "xīn");
        // 前鼻音 un / 后鼻音 ing
        assert_eq!(compose_pinyin(Some("ch"), Some("un"), Some(1)), "chūn");
        assert_eq!(compose_pinyin(Some("x"), Some("ing"), Some(1)), "xīng");
        // ü 标调
        assert_eq!(compose_pinyin(Some("n"), Some("ü"), Some(3)), "nǚ");
        // 轻声/无调保持原样
        assert_eq!(compose_pinyin(Some("m"), Some("a"), None), "ma");
        // 三拼：介母插在声母和韵母之间
        assert_eq!(
            compose_pinyin_with_medial(Some("h"), Some("u"), Some("a"), Some(1)),
            "huā"
        );
        assert_eq!(
            compose_pinyin_with_medial(Some("q"), Some("i"), Some("ao"), Some(2)),
            "qiáo"
        );
    }

    #[test]
    fn bundled_pinyin_reading_lesson_grades_and_keeps_passages() {
        let raw = include_str!("../../../assets/curriculum/g5_s1.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let lesson = lessons
            .iter()
            .find(|l| l.id == "g5_s1_pinyin_01")
            .expect("拼音岛第 17 关应为注音小故事");
        let reading = lesson
            .questions
            .iter()
            .find_map(|q| match &q.payload {
                QuestionPayload::PinyinReading {
                    passages, question, ..
                } => Some((passages, question)),
                _ => None,
            })
            .expect("注音小故事应包含 PinyinReading 题目");
        assert_eq!(reading.0.len(), 2);
        for passage in reading.0 {
            assert_eq!(passage.lines.len(), 4);
            for line in &passage.lines {
                assert!(!line.hanzi.trim().is_empty());
                assert!(!line.pinyin.trim().is_empty());
            }
        }
        let target = reading.1.correct_index;
        let mut session = LessonSession::new(Lesson {
            questions: lesson
                .questions
                .iter()
                .filter(|q| matches!(q.payload, QuestionPayload::PinyinReading { .. }))
                .cloned()
                .collect(),
            ..lesson.clone()
        });
        assert_eq!(session.check_answer(&Answer::Choice(target)), Some(true));
    }

    #[test]
    fn pinyin_s5_reading_levels_cover_full_partial_passages_and_read_aloud() {
        let raw = include_str!("../../../assets/curriculum/pinyin_s5.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        assert_eq!(lessons.len(), 4);
        let mut full_passages = 0;
        let mut partial_passages = 0;
        let mut reading_questions = 0;
        let mut read_aloud = 0;
        for lesson in &lessons {
            assert_eq!(lesson.subject, Subject::Pinyin);
            assert_eq!(lesson.questions.len(), 10);
            assert!(lesson.id.starts_with("pinyin_s5_"));
            for q in &lesson.questions {
                assert_eq!(q.node_id, lesson.id);
                match &q.payload {
                    QuestionPayload::PinyinReading {
                        passages, question, ..
                    } => {
                        reading_questions += 1;
                        assert!(question.options.len() >= 2);
                        assert!(question.correct_index < question.options.len());
                        for passage in passages {
                            assert!(
                                (4..=8).contains(&passage.lines.len()),
                                "每篇短文 4–8 句：{}",
                                passage.title
                            );
                            let mut hidden = 0;
                            for line in &passage.lines {
                                let chars = line
                                    .hanzi
                                    .chars()
                                    .filter(|c| {
                                        !matches!(
                                            c,
                                            '，' | '。' | '！' | '？' | '、' | '；' | '：' | '“'
                                                | '”' | '‘' | '’' | '（' | '）' | ',' | '.' | '!'
                                                | '?' | '…'
                                        )
                                    })
                                    .count();
                                let tokens: Vec<&str> = line.pinyin.split_whitespace().collect();
                                assert_eq!(chars, tokens.len(), "拼音与汉字对齐：{}", line.hanzi);
                                hidden += tokens.iter().filter(|t| **t == "-").count();
                                assert!(
                                    tokens.iter().any(|t| *t != "-"),
                                    "每句至少保留一个拼音：{}",
                                    line.hanzi
                                );
                            }
                            if hidden > 0 {
                                partial_passages += 1;
                            } else {
                                full_passages += 1;
                            }
                        }
                    }
                    QuestionPayload::ReadAloud { target_text, .. } => {
                        read_aloud += 1;
                        assert!(!target_text.trim().is_empty());
                        assert!(q
                            .payload
                            .prompt()
                            .starts_with("看拼音读句子："));
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(full_passages, 6, "6 篇全注音短文");
        assert_eq!(partial_passages, 2, "2 篇部分注音短文");
        assert_eq!(reading_questions, 8, "每篇 1 道阅读题");
        assert_eq!(read_aloud, 8, "每关 2 道整句跟读");
    }

    #[test]
    fn chinese_reading_lessons_cover_three_bands_with_passages_and_questions() {
        let raw = include_str!("../../../assets/curriculum/chinese_reading.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        assert_eq!(lessons.len(), 8);
        let mut total_questions = 0;
        let mut low = 0;
        let mut mid = 0;
        let mut high = 0;
        for lesson in &lessons {
            assert_eq!(lesson.subject, Subject::Chinese);
            assert!(lesson.id.starts_with("chinese_reading_"));
            assert_eq!(lesson.questions.len(), 4, "{} 应有 4 道题", lesson.id);
            total_questions += lesson.questions.len();
            let mut passage_readings = 0;
            for (qi, q) in lesson.questions.iter().enumerate() {
                assert_eq!(q.node_id, lesson.id);
                let audio_key = q.audio_key.as_deref().unwrap_or("");
                assert!(
                    audio_key.starts_with("audio/") && audio_key.ends_with(".mp3"),
                    "{} 缺少音频",
                    q.id
                );
                let prompt_key = q.prompt_audio_key.as_deref().unwrap_or("");
                assert!(
                    prompt_key.starts_with("audio/prompt/") && prompt_key.ends_with(".mp3"),
                    "{} 缺少题干音频",
                    q.id
                );
                let len = q.explanation.trim().chars().count();
                assert!((40..=120).contains(&len), "{} 讲解长度 {}", q.id, len);
                match &q.payload {
                    QuestionPayload::PassageReading {
                        title,
                        audio_key,
                        lines,
                        question,
                        ..
                    } => {
                        passage_readings += 1;
                        assert!(
                            qi == 0
                                || matches!(
                                    lesson.questions[qi - 1].payload,
                                    QuestionPayload::MultipleChoice { .. }
                                ),
                            "每篇短文的第 1 题应为 passage_reading"
                        );
                        assert!(!title.trim().is_empty());
                        assert!(audio_key
                            .as_deref()
                            .is_some_and(|k| k.starts_with("audio/")));
                        assert!(question.options.len() >= 2);
                        assert!(question.correct_index < question.options.len());
                        let count = lines.len();
                        if lesson.grade <= 2 {
                            assert!((2..=4).contains(&count), "{} 句数 {}", q.id, count);
                            low += 1;
                        } else if lesson.grade <= 4 {
                            assert!((5..=8).contains(&count), "{} 句数 {}", q.id, count);
                            mid += 1;
                        } else {
                            assert!((9..=12).contains(&count), "{} 句数 {}", q.id, count);
                            high += 1;
                        }
                        let mut annotated_lines = 0usize;
                        for line in lines {
                            assert!(!line.hanzi.trim().is_empty());
                            let line_key = line.audio_key.as_deref().unwrap_or("");
                            assert!(
                                line_key.starts_with("audio/") && line_key.ends_with(".mp3"),
                                "{} 句子缺少音频：{}",
                                q.id,
                                line.hanzi
                            );
                            let tokens: Vec<&str> = line.pinyin.split_whitespace().collect();
                            if lesson.grade >= 5 {
                                assert!(tokens.is_empty(), "高年级短文不注音：{}", line.hanzi);
                            } else {
                                let hanzi_count = line
                                    .hanzi
                                    .chars()
                                    .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
                                    .count();
                                assert_eq!(
                                    tokens.len(),
                                    hanzi_count,
                                    "拼音与汉字对齐：{}",
                                    line.hanzi
                                );
                                if lesson.grade <= 2 {
                                    assert!(
                                        !tokens.iter().any(|t| *t == "-"),
                                        "低年级全文注音：{}",
                                        line.hanzi
                                    );
                                } else if tokens.iter().any(|t| *t != "-") {
                                    annotated_lines += 1;
                                }
                            }
                        }
                        if (3..=4).contains(&lesson.grade) {
                            assert!(annotated_lines >= 1, "{} 应有生字注音", q.id);
                        }
                    }
                    QuestionPayload::MultipleChoice {
                        options,
                        correct_index,
                        passage,
                        ..
                    } => {
                        assert!(
                            passage.as_deref().is_some_and(|p| !p.trim().is_empty()),
                            "{} 缺少短文",
                            q.id
                        );
                        assert!(options.len() >= 2);
                        assert!(*correct_index < options.len());
                    }
                    other => panic!("短文阅读出现未预期题型: {:?}", other),
                }
            }
            let expected_passages = if lesson.grade <= 2 { 2 } else { 1 };
            assert_eq!(passage_readings, expected_passages, "{} 短文篇数", lesson.id);
        }
        assert_eq!(total_questions, 32);
        assert_eq!(low, 6);
        assert_eq!(mid, 2);
        assert_eq!(high, 3);

        // 短文读后选择题作答检查
        let first = &lessons[0].questions[0];
        let target = match &first.payload {
            QuestionPayload::PassageReading { question, .. } => question.correct_index,
            other => panic!("首题应为 passage_reading: {:?}", other),
        };
        let mut session = LessonSession::new(lessons[0].clone());
        assert_eq!(session.check_answer(&Answer::Choice(target)), Some(true));
        assert_eq!(
            session.check_answer(&Answer::Choice((target + 1) % 4)),
            Some(false)
        );
    }

    #[test]
    fn every_question_has_audio_and_math_questions_have_visuals() {
        let raw = include_str!("../../../assets/curriculum/g1_s1.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let mut math_count = 0;
        for lesson in &lessons {
            for q in &lesson.questions {
                let audio_key = q.audio_key.as_deref().unwrap_or("");
                assert!(
                    audio_key.starts_with("audio/") && audio_key.ends_with(".mp3"),
                    "题目 {} 缺少可用的 audio_key",
                    q.id
                );
                if lesson.subject != Subject::Math {
                    continue;
                }
                if matches!(
                    &q.payload,
                    QuestionPayload::ListeningChoice { .. } | QuestionPayload::ReadAloud { .. }
                ) {
                    continue;
                }
                math_count += 1;
                match &q.payload {
                    QuestionPayload::MathInput { hint_visual, .. }
                    | QuestionPayload::MultipleChoice { hint_visual, .. } => {
                        let visual = hint_visual
                            .as_ref()
                            .unwrap_or_else(|| panic!("数学题 {} 缺少 hint_visual", q.id));
                        assert!(!visual.left_emoji.trim().is_empty());
                        if let Some(counts) = visual.pattern_counts() {
                            assert!(!counts.is_empty());
                        } else {
                            assert!(visual.left_count > 0 && visual.right_count > 0);
                            assert!(matches!(visual.op.as_str(), "+" | "-" | "?"));
                        }
                    }
                    QuestionPayload::NumberLine {
                        min, max, answer, ..
                    } => {
                        assert!(*min < *max && *min <= *answer && *answer <= *max);
                    }
                    QuestionPayload::MakeTen { left, right, .. } => {
                        assert!((5..=9).contains(left) && (2..=9).contains(right));
                    }
                    QuestionPayload::ShapeChoice { svg, .. } => {
                        assert!(svg.contains("<svg") && svg.contains("</svg>"));
                    }
                    other => panic!("数学题 {} 使用了未预期题型 {:?}", q.id, other),
                }
            }
        }
        assert_eq!(math_count, 19);
    }

    #[test]
    fn speech_score_handles_punctuation_and_near_matches() {
        assert_eq!(speech_score("good morning!", "Good morning!"), 100);
        assert_eq!(speech_score("I like red apple", "I like red apples"), 92);
        assert!(speech_score("hello", "good morning") < 60);
        assert_eq!(speech_score("", "hello"), 0);
    }

    #[test]
    fn read_aloud_payload_passes_only_when_score_reaches_threshold() {
        let raw = include_str!("../../../assets/curriculum/g1_s1.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let lesson = lessons
            .iter()
            .find(|l| l.questions.iter().any(|q| matches!(q.payload, QuestionPayload::ReadAloud { .. })))
            .expect("题库应包含跟读题")
            .clone();
        let read_aloud_questions: Vec<_> = lesson
            .questions
            .iter()
            .filter(|q| matches!(q.payload, QuestionPayload::ReadAloud { .. }))
            .cloned()
            .collect();
        let mut session = LessonSession::new(Lesson {
            questions: read_aloud_questions,
            ..lesson
        });
        let queued = session.current().unwrap();
        let target = queued.question.speak_text.clone().unwrap();
        assert_eq!(
            session.check_answer(&Answer::ReadAloud { transcript: target }),
            Some(true)
        );
        assert_eq!(
            session.check_answer(&Answer::ReadAloud {
                transcript: "zzzz".to_string()
            }),
            Some(false)
        );
    }

    #[test]
    fn grade3_banks_parse_with_expected_counts() {
        for raw in [
            include_str!("../../../assets/curriculum/g3_s1.json"),
            include_str!("../../../assets/curriculum/g3_s2.json"),
        ] {
            let lessons = load_lessons_from_json(raw).expect("g3 bank should parse cleanly");
            assert_eq!(lessons.len(), 8);
            assert_eq!(lessons.iter().map(|l| l.questions.len()).sum::<usize>(), 80);
            assert!(lessons.iter().all(|l| l.grade == 3));
            for lesson in &lessons {
                for q in &lesson.questions {
                    let audio_key = q.audio_key.as_deref().unwrap_or("");
                    assert!(
                        audio_key.starts_with("audio/") && audio_key.ends_with(".mp3"),
                        "题目 {} 缺少可用的 audio_key",
                        q.id
                    );
                    if !q.audio_only {
                        let prompt_key = q.prompt_audio_key.as_deref().unwrap_or("");
                        assert!(
                            prompt_key.starts_with("audio/prompt/") && prompt_key.ends_with(".mp3"),
                            "题目 {} 缺少可用的 prompt_audio_key",
                            q.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn grade4_to_6_banks_parse_with_expected_counts() {
        for (raw, expected_grade) in [
            (include_str!("../../../assets/curriculum/g4_s1.json"), 4u8),
            (include_str!("../../../assets/curriculum/g4_s2.json"), 4u8),
            (include_str!("../../../assets/curriculum/g5_s1.json"), 5u8),
            (include_str!("../../../assets/curriculum/g5_s2.json"), 5u8),
            (include_str!("../../../assets/curriculum/g6_s1.json"), 6u8),
            (include_str!("../../../assets/curriculum/g6_s2.json"), 6u8),
        ] {
            let lessons = load_lessons_from_json(raw).expect("grade 4-6 bank should parse cleanly");
            assert_eq!(lessons.len(), 8);
            assert_eq!(lessons.iter().map(|l| l.questions.len()).sum::<usize>(), 80);
            assert!(lessons.iter().all(|l| l.grade == expected_grade));
            for lesson in &lessons {
                for q in &lesson.questions {
                    let audio_key = q.audio_key.as_deref().unwrap_or("");
                    assert!(
                        audio_key.starts_with("audio/") && audio_key.ends_with(".mp3"),
                        "题目 {} 缺少可用的 audio_key",
                        q.id
                    );
                    if !q.audio_only {
                        let prompt_key = q.prompt_audio_key.as_deref().unwrap_or("");
                        assert!(
                            prompt_key.starts_with("audio/prompt/") && prompt_key.ends_with(".mp3"),
                            "题目 {} 缺少可用的 prompt_audio_key",
                            q.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_question_has_teaching_explanation() {
        let banks = [
            include_str!("../../../assets/curriculum/g1_s1.json"),
            include_str!("../../../assets/curriculum/g1_s2.json"),
            include_str!("../../../assets/curriculum/g2_s1.json"),
            include_str!("../../../assets/curriculum/g2_s2.json"),
            include_str!("../../../assets/curriculum/g3_s1.json"),
            include_str!("../../../assets/curriculum/g3_s2.json"),
            include_str!("../../../assets/curriculum/g4_s1.json"),
            include_str!("../../../assets/curriculum/g4_s2.json"),
            include_str!("../../../assets/curriculum/g5_s1.json"),
            include_str!("../../../assets/curriculum/g5_s2.json"),
            include_str!("../../../assets/curriculum/g6_s1.json"),
            include_str!("../../../assets/curriculum/g6_s2.json"),
        ];
        let mut count = 0usize;
        for raw in banks {
            let lessons = load_lessons_from_json(raw).expect("bank should parse cleanly");
            for lesson in lessons {
                for q in lesson.questions {
                    let len = q.explanation.trim().chars().count();
                    assert!(
                        (40..=100).contains(&len),
                        "题目 {} 的 explanation 长度 {} 字，不在 40–100 字之间",
                        q.id,
                        len
                    );
                    if let Some(hint) = q.mistake_hint.as_deref() {
                        assert!(
                            !hint.trim().is_empty() && hint.chars().count() <= 80,
                            "题目 {} 的 mistake_hint 为空或过长",
                            q.id
                        );
                    }
                    count += 1;
                }
            }
        }
        assert_eq!(count, 960);
    }

    #[test]
    fn math_path_bank_parses_with_new_interactions() {
        let raw = include_str!("../../../assets/curriculum/math_path.json");
        let lessons = load_lessons_from_json(raw).expect("math_path.json should parse cleanly");
        assert_eq!(lessons.len(), 16);
        assert_eq!(lessons.iter().map(|l| l.questions.len()).sum::<usize>(), 160);
        assert!(lessons.iter().all(|l| l.subject == Subject::Math));
        let mut number_line = 0;
        let mut make_ten = 0;
        let mut shape_choice = 0;
        for lesson in &lessons {
            for q in &lesson.questions {
                let audio_key = q.audio_key.as_deref().unwrap_or("");
                assert!(audio_key.starts_with("audio/") && audio_key.ends_with(".mp3"));
                match &q.payload {
                    QuestionPayload::NumberLine { answer, min, max, .. } => {
                        number_line += 1;
                        assert!(*min < *max && *min <= *answer && *answer <= *max);
                    }
                    QuestionPayload::MakeTen { left, right, .. } => {
                        make_ten += 1;
                        assert!(10 - left > 0 && 10 - left < *right);
                    }
                    QuestionPayload::ShapeChoice { svg, .. } => {
                        shape_choice += 1;
                        assert!(svg.contains("<svg") && svg.contains("</svg>"));
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(number_line, 20);
        assert_eq!(make_ten, 4);
        assert_eq!(shape_choice, 1);
        assert_eq!(math_path_interaction_totals(), (23, 8, 9));
    }

    fn math_path_interaction_totals() -> (usize, usize, usize) {
        let mut number_line = 0;
        let mut make_ten = 0;
        let mut shape_choice = 0;
        for raw in [
            include_str!("../../../assets/curriculum/g1_s1.json"),
            include_str!("../../../assets/curriculum/g1_s2.json"),
            include_str!("../../../assets/curriculum/g2_s1.json"),
            include_str!("../../../assets/curriculum/g2_s2.json"),
            include_str!("../../../assets/curriculum/g3_s1.json"),
            include_str!("../../../assets/curriculum/g3_s2.json"),
            include_str!("../../../assets/curriculum/g4_s1.json"),
            include_str!("../../../assets/curriculum/g4_s2.json"),
            include_str!("../../../assets/curriculum/g5_s1.json"),
            include_str!("../../../assets/curriculum/g5_s2.json"),
            include_str!("../../../assets/curriculum/g6_s1.json"),
            include_str!("../../../assets/curriculum/g6_s2.json"),
            include_str!("../../../assets/curriculum/math_path.json"),
        ] {
            for lesson in load_lessons_from_json(raw).unwrap() {
                for q in &lesson.questions {
                    match q.payload {
                        QuestionPayload::NumberLine { .. } => number_line += 1,
                        QuestionPayload::MakeTen { .. } => make_ten += 1,
                        QuestionPayload::ShapeChoice { .. } => shape_choice += 1,
                        _ => {}
                    }
                }
            }
        }
        (number_line, make_ten, shape_choice)
    }

    #[test]
    fn number_line_make_ten_and_shape_choice_engine_checks() {
        let lesson = Lesson {
            id: "math_path_99".to_string(),
            subject: Subject::Math,
            grade: 1,
            semester: 1,
            title: "t".to_string(),
            subtitle: "t".to_string(),
            xp: 10,
            path_order: Some(99),
            questions: vec![
                Question {
                    id: "q_nl".to_string(),
                    node_id: "math_path_99".to_string(),
                    speak_text: Some("数轴".to_string()),
                    speak_lang: "zh-CN".to_string(),
                    phonetic: Some("提示".to_string()),
                    audio_key: Some("audio/q_nl.mp3".to_string()),
                    prompt_audio_key: None,
                    audio_only: false,
                    hint_after_answer: true,
                    play_after_answer: false,
                    payload: QuestionPayload::NumberLine {
                        prompt: "点出 13".to_string(),
                        hint_visual: None,
                        min: 0,
                        max: 20,
                        step: 1,
                        answer: 13,
                        start: Some(6),
                    },
                    explanation: "从 6 向右跳 7 格落在 13，所以数轴上的答案是 13，可以一格一格数出来。"
                        .to_string(),
                    mistake_hint: None,
                    hanzi: None,
                    trace_char: None,
                    skill: Vec::new(),
                },
                Question {
                    id: "q_mt".to_string(),
                    node_id: "math_path_99".to_string(),
                    speak_text: Some("8 加 5".to_string()),
                    speak_lang: "zh-CN".to_string(),
                    phonetic: Some("提示".to_string()),
                    audio_key: Some("audio/q_mt.mp3".to_string()),
                    prompt_audio_key: None,
                    audio_only: false,
                    hint_after_answer: true,
                    play_after_answer: false,
                    payload: QuestionPayload::MakeTen {
                        prompt: "移几个凑成 10".to_string(),
                        left: 8,
                        right: 5,
                        emoji: Some("🍎".to_string()),
                    },
                    explanation: "8 缺 2 凑成 10，从 5 里移 2 个到左边，10 + 3 = 13，所以移 2 个正好。"
                        .to_string(),
                    mistake_hint: None,
                    hanzi: None,
                    trace_char: None,
                    skill: Vec::new(),
                },
                Question {
                    id: "q_sh".to_string(),
                    node_id: "math_path_99".to_string(),
                    speak_text: Some("数一数".to_string()),
                    speak_lang: "zh-CN".to_string(),
                    phonetic: Some("提示".to_string()),
                    audio_key: Some("audio/q_sh.mp3".to_string()),
                    prompt_audio_key: None,
                    audio_only: false,
                    hint_after_answer: true,
                    play_after_answer: false,
                    payload: QuestionPayload::ShapeChoice {
                        prompt: "图中有几个三角形？".to_string(),
                        svg: "<svg></svg>".to_string(),
                        option_icons: None,
                        options: vec!["2".into(), "3".into(), "4".into()],
                        correct_index: 1,
                    },
                    explanation: "图中有 3 个三角形，分类逐个点数，不重复也不遗漏，所以正确选项是 3。"
                        .to_string(),
                    mistake_hint: None,
                    hanzi: None,
                    trace_char: None,
                    skill: Vec::new(),
                },
            ],
        };
        let mut session = LessonSession::new(lesson);

        assert_eq!(session.check_answer(&Answer::Math(13)), Some(true));
        session.advance(true);
        assert_eq!(session.check_answer(&Answer::Math(13)), Some(false));
        assert_eq!(session.check_answer(&Answer::Math(2)), Some(true));
        session.advance(true);
        assert_eq!(session.check_answer(&Answer::Choice(1)), Some(true));
        assert_eq!(session.check_answer(&Answer::Choice(0)), Some(false));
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

    #[test]
    fn practice_question_is_queued_next_and_counted() {
        let raw = include_str!("../../../assets/curriculum/g1_s1.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let mut session = LessonSession::new(lessons[0].clone());
        let total = session.initial_total();
        let practice = lessons[0].questions[2].clone();
        session.inject_practice(practice.clone());
        assert_eq!(session.initial_total(), total + 1);
        assert_eq!(session.current().unwrap().question.id, practice.id);
    }

    #[test]
    fn english_path_bank_parses_with_new_interactions() {
        let raw = include_str!("../../../assets/curriculum/english_path.json");
        let lessons = load_lessons_from_json(raw).expect("english_path.json should parse cleanly");
        assert_eq!(lessons.len(), 26);
        assert_eq!(lessons.iter().map(|l| l.questions.len()).sum::<usize>(), 210);
        assert!(lessons.iter().all(|l| l.subject == Subject::English));
        let mut word_build = 0;
        let mut letter_cards = 0;
        let mut sight_flash = 0;
        let mut listen_picture = 0;
        let mut listen_word = 0;
        for lesson in &lessons {
            for q in &lesson.questions {
                let audio_key = q.audio_key.as_deref().unwrap_or("");
                assert!(
                    audio_key.starts_with("audio/") && audio_key.ends_with(".mp3"),
                    "题目 {} 缺少可用的 audio_key",
                    q.id
                );
                if !q.audio_only {
                    let prompt_key = q.prompt_audio_key.as_deref().unwrap_or("");
                    assert!(
                        prompt_key.starts_with("audio/prompt/") && prompt_key.ends_with(".mp3"),
                        "题目 {} 缺少可用的 prompt_audio_key",
                        q.id
                    );
                }
                assert_eq!(q.speak_lang, "en-US", "题目 {} 应使用英语发音", q.id);
                let len = q.explanation.trim().chars().count();
                assert!((40..=100).contains(&len), "题目 {} 讲解长度 {}", q.id, len);
                match &q.payload {
                    QuestionPayload::WordBuild {
                        audio_word,
                        tiles,
                        answer,
                        ..
                    } => {
                        word_build += 1;
                        assert!(!audio_word.trim().is_empty());
                        assert_eq!(answer.join(""), *audio_word);
                        for letter in answer {
                            assert!(
                                tiles.iter().any(|t| t == letter),
                                "题目 {} 的答案字母 {} 不在磁贴里",
                                q.id,
                                letter
                            );
                        }
                    }
                    QuestionPayload::ListeningChoice {
                        options,
                        correct_index,
                        option_icons,
                        ..
                    } => {
                        assert!(*correct_index < options.len());
                        match option_icons {
                            Some(icons) => {
                                assert_eq!(icons.len(), options.len());
                                if icons == options {
                                    letter_cards += 1;
                                } else {
                                    listen_picture += 1;
                                }
                            }
                            None => listen_word += 1,
                        }
                    }
                    QuestionPayload::MultipleChoice {
                        options,
                        correct_index,
                        sight_word,
                        flash_ms,
                        option_icons,
                        ..
                    } => {
                        if let Some(word) = sight_word {
                            sight_flash += 1;
                            assert_eq!(Some(word), options.get(*correct_index));
                            assert!(flash_ms.unwrap_or(0) >= 500);
                        }
                        if let Some(icons) = option_icons {
                            assert_eq!(icons.len(), options.len());
                        }
                    }
                    other => panic!("英语路径出现未预期题型: {:?}", other),
                }
            }
        }
        assert_eq!(word_build, 24);
        assert_eq!(letter_cards, 24);
        assert_eq!(listen_picture, 38);
        assert_eq!(listen_word, 24);
        assert_eq!(sight_flash, 48);
    }

    #[test]
    fn english_letter_lessons_cover_all_26_letters() {
        let raw = include_str!("../../../assets/curriculum/english_path.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let p1: Vec<&Lesson> = lessons
            .iter()
            .filter(|l| l.id.starts_with("english_path_p1_"))
            .collect();
        assert_eq!(p1.len(), 8);
        assert!(p1.iter().all(|l| (8..=10).contains(&l.questions.len())));
        assert_eq!(p1.iter().map(|l| l.questions.len()).sum::<usize>(), 66);
        assert!(p1.iter().enumerate().all(|(i, l)| l
            .id
            .starts_with(&format!("english_path_p1_{:02}", i + 1))));
        let mut covered = std::collections::BTreeSet::new();
        for lesson in &p1 {
            for q in &lesson.questions {
                match &q.payload {
                    QuestionPayload::ListeningChoice {
                        options,
                        correct_index,
                        option_icons,
                        ..
                    } => {
                        let answer = options[*correct_index].clone();
                        if option_icons.as_deref() == Some(options.as_slice())
                            && answer.chars().count() == 1
                        {
                            covered.insert(answer.to_ascii_uppercase());
                        } else {
                            covered.insert(
                                answer
                                    .chars()
                                    .next()
                                    .unwrap()
                                    .to_ascii_uppercase()
                                    .to_string(),
                            );
                        }
                    }
                    QuestionPayload::MultipleChoice {
                        options,
                        correct_index,
                        option_icons,
                        ..
                    } => {
                        let answer = options[*correct_index].clone();
                        if option_icons.as_deref() == Some(options.as_slice()) {
                            covered.insert(answer.to_ascii_uppercase());
                        } else {
                            covered.insert(
                                answer
                                    .chars()
                                    .next()
                                    .unwrap()
                                    .to_ascii_uppercase()
                                    .to_string(),
                            );
                        }
                    }
                    other => panic!("字母启蒙关出现未预期题型: {:?}", other),
                }
            }
        }
        let expected: std::collections::BTreeSet<String> =
            ('A'..='Z').map(|c| c.to_string()).collect();
        assert_eq!(covered, expected, "字母启蒙关未覆盖全部 26 个字母");
    }

    #[test]
    fn english_story_level_b_lessons_have_three_questions() {
        let raw = include_str!("../../../assets/curriculum/english_path_story.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let level_b: Vec<&Lesson> = lessons
            .iter()
            .filter(|l| {
                l.id.as_str() >= "english_path_story_05" && l.id.as_str() <= "english_path_story_08"
            })
            .collect();
        assert_eq!(level_b.len(), 4);
        for lesson in level_b {
            assert_eq!(lesson.questions.len(), 3);
            match &lesson.questions[0].payload {
                QuestionPayload::StoryRead {
                    pages, question, ..
                } => {
                    assert!((8..=12).contains(&pages.len()), "{} 句数", lesson.id);
                    let words: usize = pages
                        .iter()
                        .map(|p| p.text.split_whitespace().count())
                        .sum();
                    assert!(
                        (60..=100).contains(&words),
                        "{} 词数 {} 应在 60–100",
                        lesson.id,
                        words
                    );
                    assert!(question.options.len() >= 3);
                }
                other => panic!("Level B 绘本首题应为 story_read: {:?}", other),
            }
            assert!(lesson.questions[1..]
                .iter()
                .all(|q| matches!(&q.payload, QuestionPayload::MultipleChoice { .. })));
        }
    }

    #[test]
    fn english_story_level_c_lessons_have_long_text_and_four_questions() {
        let raw = include_str!("../../../assets/curriculum/english_path_story.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let level_c: Vec<&Lesson> = lessons
            .iter()
            .filter(|l| l.id.as_str() >= "english_path_story_09")
            .collect();
        assert_eq!(level_c.len(), 4);
        for lesson in level_c {
            assert_eq!(lesson.questions.len(), 4);
            match &lesson.questions[0].payload {
                QuestionPayload::StoryRead {
                    pages, question, ..
                } => {
                    assert!((12..=20).contains(&pages.len()), "{} 句数", lesson.id);
                    let words: usize = pages
                        .iter()
                        .map(|p| p.text.split_whitespace().count())
                        .sum();
                    assert!(
                        (100..=180).contains(&words),
                        "{} 词数 {} 应在 100–180",
                        lesson.id,
                        words
                    );
                    let paragraphs = 1 + pages.iter().filter(|p| p.paragraph_break).count();
                    assert!(
                        (2..=3).contains(&paragraphs),
                        "{} 段数 {} 应在 2–3",
                        lesson.id,
                        paragraphs
                    );
                    assert!(question.options.len() >= 3);
                }
                other => panic!("Level C 绘本首题应为 story_read: {:?}", other),
            }
            assert!(lesson.questions[1..]
                .iter()
                .all(|q| matches!(&q.payload, QuestionPayload::MultipleChoice { .. })));
            for q in &lesson.questions {
                let len = q.explanation.trim().chars().count();
                assert!(
                    (40..=120).contains(&len),
                    "{} 讲解长度 {} 应在 40–120",
                    q.id,
                    len
                );
            }
        }
    }

    #[test]
    fn english_talk_and_reading_lessons_parse() {
        let talk = load_lessons_from_json(include_str!(
            "../../../assets/curriculum/english_path_talk.json"
        ))
        .unwrap();
        assert_eq!(talk.len(), 4);
        assert!(talk
            .iter()
            .all(|l| l.questions.len() == 8 && l.subject == Subject::English));
        for lesson in &talk {
            let mut dialogue_mc = 0;
            let mut listening = 0;
            let mut read_aloud = 0;
            for q in &lesson.questions {
                match &q.payload {
                    QuestionPayload::MultipleChoice { dialogue, .. } => {
                        assert!(
                            dialogue.as_ref().is_some_and(|d| d.len() >= 2),
                            "{} 缺少气泡对话",
                            q.id
                        );
                        dialogue_mc += 1;
                    }
                    QuestionPayload::ListeningChoice { .. } => {
                        assert!(q.audio_only, "{} 听力题应 audio_only", q.id);
                        listening += 1;
                    }
                    QuestionPayload::ReadAloud { target_text, .. } => {
                        assert_eq!(q.speak_text.as_deref(), Some(target_text.as_str()));
                        read_aloud += 1;
                    }
                    other => panic!("对话补全出现未预期题型: {:?}", other),
                }
            }
            assert_eq!(dialogue_mc, 6);
            assert_eq!(listening, 1);
            assert_eq!(read_aloud, 1);
        }

        let reading = load_lessons_from_json(include_str!(
            "../../../assets/curriculum/english_path_read.json"
        ))
        .unwrap();
        assert_eq!(reading.len(), 4);
        assert_eq!(
            reading.iter().map(|l| l.questions.len()).sum::<usize>(),
            32
        );
        for lesson in &reading {
            let mut with_passage = 0;
            let mut read_aloud = 0;
            for q in &lesson.questions {
                match &q.payload {
                    QuestionPayload::MultipleChoice {
                        passage,
                        options,
                        correct_index,
                        ..
                    } => {
                        assert!(
                            passage
                                .as_ref()
                                .is_some_and(|p| p.split_whitespace().count() >= 30),
                            "{} 缺少阅读短文",
                            q.id
                        );
                        assert!(*correct_index < options.len());
                        with_passage += 1;
                    }
                    QuestionPayload::ReadAloud { target_text, .. } => {
                        assert_eq!(q.speak_text.as_deref(), Some(target_text.as_str()));
                        read_aloud += 1;
                    }
                    other => panic!("阅读关出现未预期题型: {:?}", other),
                }
                let len = q.explanation.trim().chars().count();
                assert!(
                    (40..=120).contains(&len),
                    "{} 讲解长度 {} 应在 40–120",
                    q.id,
                    len
                );
            }
            assert_eq!(with_passage, 6);
            assert_eq!(read_aloud, 2);
        }
    }

    #[test]
    fn word_build_checks_letters_in_order() {
        let lesson = Lesson {
            id: "english_path_p2_01".to_string(),
            subject: Subject::English,
            grade: 1,
            semester: 1,
            title: "t".to_string(),
            subtitle: "t".to_string(),
            xp: 10,
            path_order: None,
            questions: vec![Question {
                id: "q1".to_string(),
                node_id: "english_path_p2_01".to_string(),
                speak_text: Some("cat".to_string()),
                speak_lang: "en-US".to_string(),
                phonetic: Some("cat".to_string()),
                audio_key: Some("audio/q1.mp3".to_string()),
                prompt_audio_key: None,
                audio_only: true,
                hint_after_answer: true,
                play_after_answer: true,
                payload: QuestionPayload::WordBuild {
                    prompt: "拼一拼".to_string(),
                    audio_word: "cat".to_string(),
                    tiles: vec!["c".into(), "a".into(), "t".into(), "m".into()],
                    answer: vec!["c".into(), "a".into(), "t".into()],
                    picture_emoji: Some("🐱".to_string()),
                },
                explanation: "c 发 /k/，a 发 /æ/，t 发 /t/，连起来拼成 cat；先听清三个音再依次放入字母磁贴。"
                    .to_string(),
                mistake_hint: None,
                hanzi: None,
                trace_char: None,
                skill: Vec::new(),
            }],
        };
        let mut session = LessonSession::new(lesson);
        let wrong = Answer::WordBuild(vec!["c".into(), "t".into(), "a".into()]);
        assert_eq!(session.check_answer(&wrong), Some(false));
        let right = Answer::WordBuild(vec!["c".into(), "a".into(), "t".into()]);
        assert_eq!(session.check_answer(&right), Some(true));
    }

    #[test]
    fn optional_mistake_hint_defaults_to_none() {
        let minimal = r#"[{"id":"l","subject":"english","grade":1,"semester":1,"title":"t","subtitle":"t","xp":1,"questions":[{"id":"q","node_id":"l","audio_only":false,"hint_after_answer":true,"play_after_answer":true,"payload":{"kind":"read_aloud","prompt":"读一读","target_text":"Hi"},"explanation":"这是一段用于测试可选字段的讲解，长度足够并且说明了答案和记忆小窍门，因此可以顺利解析。"}]}]"#;
        let lessons = load_lessons_from_json(minimal).unwrap();
        assert!(lessons[0].questions[0].mistake_hint.is_none());

        let raw = include_str!("../../../assets/curriculum/g1_s1.json");
        let lessons = load_lessons_from_json(raw).unwrap();
        let q = &lessons[0].questions[0];
        assert!(!q.explanation.trim().is_empty());
        assert!(q
            .mistake_hint
            .as_deref()
            .map(|hint| !hint.trim().is_empty())
            .unwrap_or(false));
    }
}

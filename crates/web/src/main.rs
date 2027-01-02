mod audio;

use dioxus::prelude::*;
use edu_quest_core::{
    compose_pinyin_with_medial, load_lessons_from_json, speech_score, Answer,
    DailyChallengeOutcome, Lesson, LessonSession, MathVisual, Question, QuestionPayload,
    Subject, UserProgress,
};
use gloo_storage::{LocalStorage, Storage};

mod daily_challenge;
mod game;
mod hanzi;
mod mastery;
mod math_interact;
mod mistakes;
mod motivation;
mod quest;
mod reading;
mod report;
mod reset;
mod speech;
mod srs;
mod tracing;

const PROGRESS_KEY: &str = "starsprout_rust_progress_v1";
const BANK_KEY: &str = "starsprout_bank_v1";

struct Bank {
    id: &'static str,
    label: &'static str,
    emoji: &'static str,
    json: &'static str,
}

const BANKS: &[Bank] = &[
    Bank {
        id: "g1_s1",
        label: "一年级上册",
        emoji: "🌱",
        json: include_str!("../../../assets/curriculum/g1_s1.json"),
    },
    Bank {
        id: "g1_s2",
        label: "一年级下册",
        emoji: "🌿",
        json: include_str!("../../../assets/curriculum/g1_s2.json"),
    },
    Bank {
        id: "g2_s1",
        label: "二年级上册",
        emoji: "🌻",
        json: include_str!("../../../assets/curriculum/g2_s1.json"),
    },
    Bank {
        id: "g2_s2",
        label: "二年级下册",
        emoji: "🌳",
        json: include_str!("../../../assets/curriculum/g2_s2.json"),
    },
    Bank {
        id: "g3_s1",
        label: "三年级上册",
        emoji: "🍁",
        json: include_str!("../../../assets/curriculum/g3_s1.json"),
    },
    Bank {
        id: "g3_s2",
        label: "三年级下册",
        emoji: "🌾",
        json: include_str!("../../../assets/curriculum/g3_s2.json"),
    },
    Bank {
        id: "g4_s1",
        label: "四年级上册",
        emoji: "🍂",
        json: include_str!("../../../assets/curriculum/g4_s1.json"),
    },
    Bank {
        id: "g4_s2",
        label: "四年级下册",
        emoji: "🌼",
        json: include_str!("../../../assets/curriculum/g4_s2.json"),
    },
    Bank {
        id: "g5_s1",
        label: "五年级上册",
        emoji: "🌲",
        json: include_str!("../../../assets/curriculum/g5_s1.json"),
    },
    Bank {
        id: "g5_s2",
        label: "五年级下册",
        emoji: "⛰️",
        json: include_str!("../../../assets/curriculum/g5_s2.json"),
    },
    Bank {
        id: "g6_s1",
        label: "六年级上册",
        emoji: "🚀",
        json: include_str!("../../../assets/curriculum/g6_s1.json"),
    },
    Bank {
        id: "g6_s2",
        label: "六年级下册",
        emoji: "🎓",
        json: include_str!("../../../assets/curriculum/g6_s2.json"),
    },
];

fn load_bank_index() -> usize {
    LocalStorage::get::<String>(BANK_KEY)
        .ok()
        .and_then(|id| BANKS.iter().position(|b| b.id == id))
        .unwrap_or(0)
}

/// 英语城堡新学习路径（P2 CVC 拼读 + P4 高频词），不进入选册模式题库。
const ENGLISH_PATH_JSON: &str = include_str!("../../../assets/curriculum/english_path.json");
/// 拼读进阶（P3 二合辅音/元音/魔法 e）。
const ENGLISH_PATH_P3_JSON: &str = include_str!("../../../assets/curriculum/english_path_p3.json");
/// 分级绘本 Level A / Level B / Level C（story_read 读者 + 读后理解题）。
const ENGLISH_PATH_STORY_JSON: &str =
    include_str!("../../../assets/curriculum/english_path_story.json");
/// 对话补全（气泡对话选回应）与读短文回答问题。
const ENGLISH_PATH_TALK_JSON: &str =
    include_str!("../../../assets/curriculum/english_path_talk.json");
const ENGLISH_PATH_READ_JSON: &str =
    include_str!("../../../assets/curriculum/english_path_read.json");
/// 数学王国新课标学习路径新增关卡（与 12 册重写后的数学关按 path_order 合并）。
const MATH_PATH_JSON: &str = include_str!("../../../assets/curriculum/math_path.json");
/// 拼音岛 S5 注音阅读新增关卡（全注音短文 + 部分注音 + 整句跟读），排在拼音岛末尾。
const PINYIN_S5_JSON: &str = include_str!("../../../assets/curriculum/pinyin_s5.json");

fn load_all_lessons() -> Vec<Lesson> {
    let mut lessons: Vec<Lesson> = BANKS
        .iter()
        .flat_map(|b| load_lessons_from_json(b.json).expect("内置题库 JSON 必须合法"))
        .collect();
    lessons.extend(
        load_lessons_from_json(ENGLISH_PATH_JSON).expect("英语学习路径题库 JSON 必须合法"),
    );
    lessons.extend(
        load_lessons_from_json(ENGLISH_PATH_P3_JSON).expect("英语拼读进阶题库 JSON 必须合法"),
    );
    lessons.extend(
        load_lessons_from_json(ENGLISH_PATH_STORY_JSON).expect("英语分级绘本题库 JSON 必须合法"),
    );
    lessons.extend(
        load_lessons_from_json(ENGLISH_PATH_TALK_JSON).expect("英语对话补全题库 JSON 必须合法"),
    );
    lessons.extend(
        load_lessons_from_json(ENGLISH_PATH_READ_JSON).expect("英语阅读题库 JSON 必须合法"),
    );
    lessons.extend(load_lessons_from_json(MATH_PATH_JSON).expect("数学学习路径题库 JSON 必须合法"));
    lessons.extend(
        load_lessons_from_json(PINYIN_S5_JSON).expect("拼音 S5 注音阅读题库 JSON 必须合法"),
    );
    lessons
}

/// 进入题目时的自动播放：audio_only 题播放题目音频本身，其他题朗读题干。
fn play_question_audio(q: &Question) {
    if q.audio_only {
        audio::play(q.audio_key.as_deref(), q.speak_text.as_deref(), &q.speak_lang);
    } else {
        audio::play_prompt(q.prompt_audio_key.as_deref(), q.payload.prompt());
    }
}

/// 后台预取一道题会用到的音频（本题音频 + 题干音频），只提前一道题。
fn prefetch_question_audio(q: &Question) {
    audio::prefetch(q.audio_key.as_deref());
    if !q.audio_only {
        audio::prefetch(q.prompt_audio_key.as_deref());
    }
}

const CUSTOM_CSS: &str = r#"
html { -webkit-text-size-adjust: 100%; }
body { background: #f7f9fc; -webkit-tap-highlight-color: transparent; overscroll-behavior-y: none; }
button, a { touch-action: manipulation; }
.eq-app {
  min-height: 100vh;
  min-height: 100dvh;
  padding-left: env(safe-area-inset-left);
  padding-right: env(safe-area-inset-right);
  padding-bottom: env(safe-area-inset-bottom);
}
.eq-header { padding-top: env(safe-area-inset-top); }
.eq-toast { bottom: calc(1.5rem + env(safe-area-inset-bottom)); }
.eq-badge-toast { top: calc(5rem + env(safe-area-inset-top)); }
@media (pointer: coarse) {
  button { min-height: 2.5rem; }
}
@keyframes eq-pop {
  0% { transform: scale(.55); opacity: 0; }
  60% { transform: scale(1.12); }
  100% { transform: scale(1); opacity: 1; }
}
.eq-pop { animation: eq-pop .3s ease-out both; }
@keyframes eq-shake {
  10%, 90% { transform: translateX(-1px); }
  20%, 80% { transform: translateX(2px); }
  30%, 50%, 70% { transform: translateX(-4px); }
  40%, 60% { transform: translateX(4px); }
}
.eq-shake { animation: eq-shake .45s ease-in-out both; }
@keyframes eq-float {
  0% { transform: translateY(8px); opacity: 0; }
  100% { transform: translateY(0); opacity: 1; }
}
.eq-float { animation: eq-float .35s ease-out both; }
@keyframes eq-pulse-ring {
  0% { box-shadow: 0 0 0 0 rgba(88, 204, 2, .45); }
  100% { box-shadow: 0 0 0 14px rgba(88, 204, 2, 0); }
}
.eq-pulse { animation: eq-pulse-ring .7s ease-out 1; }
"#;

fn emoji_group(emoji: &str, count: usize, label: &str, dimmed: bool, key_prefix: &str) -> Element {
    let mut cls = String::from(
        "flex flex-wrap justify-center content-center gap-0.5 max-w-[14rem] min-h-16 text-2xl sm:text-3xl leading-none",
    );
    if dimmed {
        cls.push_str(" opacity-35 grayscale");
    }
    rsx! {
        div { class: "flex flex-col items-center gap-1.5",
            div { class: "{cls}",
                for i in 0..count {
                    span {
                        key: "{key_prefix}-{i}",
                        class: "eq-pop",
                        style: "animation-delay: {i * 28}ms",
                        "{emoji}"
                    }
                }
            }
            span { class: "text-[11px] font-extrabold text-slate-400", "{label}" }
        }
    }
}

fn render_math_visual(visual: &MathVisual) -> Element {
    if let Some(counts) = visual.pattern_counts() {
        let emoji = visual.left_emoji.clone();
        return rsx! {
            div { class: "rounded-2xl bg-amber-50 border-2 border-amber-200 p-4 space-y-2",
                for (row, count) in counts.iter().enumerate() {
                    div { key: "pat-{row}", class: "flex items-center gap-2",
                        span { class: "w-5 text-right text-xs font-extrabold text-amber-600", "{row + 1}" }
                        div { class: "flex items-center gap-0.5 text-2xl leading-none",
                            for i in 0..*count {
                                span {
                                    key: "{row}-{i}",
                                    class: "eq-pop",
                                    style: "animation-delay: {i * 30}ms",
                                    "{emoji}"
                                }
                            }
                        }
                        span { class: "text-xs font-extrabold text-amber-600", "共 {count} 个" }
                    }
                }
                div { class: "flex items-center gap-2",
                    span { class: "w-5 text-right text-xs font-extrabold text-amber-600", "?" }
                    div { class: "eq-pop w-10 h-10 rounded-xl border-2 border-dashed border-amber-400 bg-white flex items-center justify-center text-xl font-extrabold text-amber-500", "?" }
                    span { class: "text-xs font-extrabold text-amber-600", "下一个是多少？" }
                }
            }
        };
    }

    let (op_symbol, op_class) = match visual.op.as_str() {
        "+" => ("+", "bg-[#58cc02] text-white"),
        "-" => ("−", "bg-[#ff4b4b] text-white"),
        _ => ("?", "bg-[#1cb0f6] text-white"),
    };
    let dim_right = visual.op == "-";
    let left_label = if dim_right {
        format!("原有 {} 个", visual.left_count)
    } else {
        format!("共 {} 个", visual.left_count)
    };
    let right_label = if dim_right {
        format!("拿走 {} 个", visual.right_count)
    } else {
        format!("共 {} 个", visual.right_count)
    };
    let left_emoji = visual.left_emoji.clone();
    let right_emoji = visual.right_emoji.clone();

    rsx! {
        div { class: "rounded-2xl bg-gradient-to-r from-sky-50 via-white to-amber-50 border-2 border-sky-100 p-4",
            div { class: "flex items-center justify-center gap-3 sm:gap-5 flex-wrap",
                {emoji_group(&left_emoji, visual.left_count, &left_label, false, "l")}
                span { class: "w-9 h-9 rounded-full {op_class} flex items-center justify-center text-2xl font-extrabold shrink-0 shadow-sm eq-pop", "{op_symbol}" }
                {emoji_group(&right_emoji, visual.right_count, &right_label, dim_right, "r")}
            }
        }
    }
}

fn sleep_ms(ms: u32) -> js_sys::Promise {
    js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                &resolve,
                ms.min(60_000) as i32,
            );
        }
    })
}

/// 高频词闪卡：先闪现单词 flash_ms 毫秒（可点击「再看一遍」），再从 4 个选项里选出它。
#[component]
fn SightFlashQuestion(
    word: String,
    flash_ms: u32,
    options: Vec<String>,
    correct_index: usize,
    selected: Option<usize>,
    feedback_open: bool,
    on_select: EventHandler<usize>,
) -> Element {
    let mut hidden = use_signal(|| false);
    let ms = flash_ms.max(500);
    use_effect(move || {
        let mut hidden_sig = hidden;
        spawn(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(sleep_ms(ms)).await;
            hidden_sig.set(true);
        });
    });
    let mut peek = move |_| {
        let mut h1 = hidden;
        h1.set(false);
        let mut h2 = hidden;
        spawn(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(sleep_ms(ms)).await;
            h2.set(true);
        });
    };
    let is_hidden = *hidden.read();
    let show_word = !is_hidden || feedback_open;
    rsx! {
        div { class: "space-y-4",
            if show_word {
                div { class: "py-6 rounded-2xl bg-gradient-to-r from-violet-50 via-white to-fuchsia-50 border-2 border-violet-200 flex flex-col items-center gap-2",
                    div { class: "text-5xl sm:text-6xl font-extrabold tracking-wide text-violet-700 eq-pop", "{word}" }
                    div { class: "text-[11px] font-extrabold text-violet-400", if feedback_open { "刚才闪现的单词" } else { "记住它！马上藏起来" } }
                }
            } else {
                div { class: "py-5 rounded-2xl bg-violet-50 border-2 border-dashed border-violet-300 flex flex-col items-center gap-2",
                    div { class: "text-3xl", "🙈" }
                    div { class: "text-xs font-extrabold text-violet-500", "单词藏起来了，它就在下面 4 个词里" }
                    button {
                        class: "px-3.5 py-2 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 text-white text-xs font-extrabold shadow-sm",
                        onclick: move |ev| peek(ev),
                        "👀 再看一遍"
                    }
                }
            }
            div { class: "grid grid-cols-2 gap-3",
                for (idx, opt) in options.into_iter().enumerate() {
                    {
                        let option_selected = selected == Some(idx);
                        let fb_now = feedback_open;
                        let cls = match fb_now {
                            true if idx == correct_index => "py-5 px-3 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-center font-extrabold text-2xl eq-pop",
                            true if option_selected => "py-5 px-3 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-center font-extrabold text-2xl eq-shake",
                            true => "py-5 px-3 rounded-2xl border-2 border-slate-200 bg-white text-center font-extrabold text-2xl opacity-50",
                            false if option_selected => "py-5 px-3 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-center font-extrabold text-2xl",
                            false => "py-5 px-3 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-center font-extrabold text-2xl",
                        };
                        let locked = show_word || feedback_open;
                        rsx! {
                            button {
                                key: "sight-{idx}",
                                class: "{cls}",
                                disabled: locked,
                                onclick: move |_| {
                                    if !feedback_open {
                                        on_select.call(idx);
                                    }
                                },
                                "{opt}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Map,
    Lesson,
    Summary,
    ChallengeSummary,
    Book,
    Quest,
    Report,
}

/// 当前正在进行的「世界地图闯关」上下文：结算时据此判定是否通关并解锁下一关。
#[derive(Clone, Copy, PartialEq, Eq)]
struct QuestRun {
    subject: Subject,
    node_index: usize,
    is_boss: bool,
}

/// 重置确认弹窗的目标：单个关卡，或「重置全部进度」的两步确认。
#[derive(Clone, PartialEq)]
enum ResetTarget {
    Node {
        subject: Subject,
        node_id: String,
        title: String,
        question_ids: Vec<String>,
        hanzi_chars: Vec<String>,
    },
    AllFirst,
    AllSecond,
}

#[derive(Clone)]
struct FeedbackState {
    is_correct: bool,
    explanation: String,
    hint: Option<String>,
    practice: Option<Question>,
    is_retry: bool,
}

fn progress_key(bank_id: &str) -> String {
    if bank_id == BANKS[0].id {
        PROGRESS_KEY.to_string()
    } else {
        format!("{PROGRESS_KEY}_{bank_id}")
    }
}

fn load_progress(bank_id: &str) -> UserProgress {
    LocalStorage::get(progress_key(bank_id)).unwrap_or_default()
}

fn save_progress(bank_id: &str, progress: &UserProgress) {
    let _ = LocalStorage::set(progress_key(bank_id), progress);
}

fn current_day(today: &Signal<String>) -> String {
    let day = today.read().clone();
    if day.is_empty() {
        motivation::local_today()
    } else {
        day
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let initial_bank = load_bank_index();
    let mut bank_index = use_signal(move || initial_bank);
    let all_courses_signal = use_signal(load_all_lessons);
    let mut progress = use_signal(|| load_progress(BANKS[initial_bank].id));
    let mut filter = use_signal(|| Option::<Subject>::None);
    let mut view = use_signal(|| View::Map);
    let mut session = use_signal(|| Option::<LessonSession>::None);
    let mut feedback = use_signal(|| Option::<FeedbackState>::None);
    let mut speech_listening = use_signal(|| false);
    let mut speech_transcript = use_signal(|| Option::<String>::None);
    let mut speech_error = use_signal(|| Option::<String>::None);
    let mut mistake_book = use_signal(mistakes::MistakeBook::load);
    let mut mastery_store = use_signal(mastery::MasteryStore::load);
    let mut stats = use_signal(motivation::LearningStats::load);
    let mut new_badge = use_signal(|| Option::<String>::None);
    let mut today = use_signal(String::new);
    let mut combo = use_signal(game::ComboState::default);
    let mut star_store = use_signal(|| game::StarStore::load(BANKS[initial_bank].id));
    let mut run_xp = use_signal(|| 0u32);
    let mut run_wrong_ids = use_signal(Vec::<String>::new);
    let mut run_done_ids = use_signal(Vec::<String>::new);
    let mut run_started_at = use_signal(|| 0.0f64);
    let mut run_finished_at = use_signal(|| 0.0f64);
    let mut last_stars = use_signal(|| Option::<u8>::None);
    let initial_courses = all_courses_signal.read().clone();
    let mut quest_store = use_signal(|| quest::QuestStore::load_or_migrate(&initial_courses));
    let mut quest_run = use_signal(|| Option::<QuestRun>::None);
    let mut quest_world = use_signal(|| Option::<Subject>::None);
    let mut quest_segment = use_signal(|| Option::<usize>::None);
    let mut quest_notice = use_signal(|| Option::<String>::None);
    let mut hanzi_store = use_signal(hanzi::HanziStore::load);
    let mut hanzi_entries = use_signal(Vec::<hanzi::HanziEntry>::new);
    let mut hanzi_lessons = use_signal(Vec::<Lesson>::new);
    let mut hanzi_error = use_signal(|| Option::<String>::None);
    let mut reset_target = use_signal(|| Option::<ResetTarget>::None);
    let mut toast = use_signal(|| Option::<String>::None);
    let mut challenge_store = use_signal(daily_challenge::load_record);
    let mut challenge_run = use_signal(|| Option::<String>::None);
    let mut challenge_result = use_signal(|| Option::<DailyChallengeOutcome>::None);
    let mut chinese_world_cache = use_signal(|| quest::world_lessons_with(&initial_courses, Subject::Chinese, &[]));

    use_future(move || async move {
        match hanzi::load_world().await {
            Ok((entries, built)) => {
                {
                    let courses = all_courses_signal.read();
                    chinese_world_cache
                        .set(quest::world_lessons_with(&courses[..], Subject::Chinese, &built));
                }
                hanzi_lessons.set(built);
                hanzi_entries.set(entries);
            }
            Err(err) => hanzi_error.set(Some(err)),
        }
    });

    use_future(move || async move {
        let mut ev = dioxus::document::eval("dioxus.send(new Date().toLocaleDateString('en-CA'))");
        if let Ok(day) = ev.recv::<String>().await {
            today.set(day);
        }
    });

    // 各题型临时输入状态
    let mut selected_choice = use_signal(|| Option::<usize>::None);
    let mut pinyin_init = use_signal(|| Option::<String>::None);
    let mut pinyin_medial = use_signal(|| Option::<String>::None);
    let mut pinyin_final = use_signal(|| Option::<String>::None);
    let mut pinyin_tone = use_signal(|| Option::<u8>::None);
    let mut word_order = use_signal(Vec::<usize>::new);
    let mut word_build = use_signal(Vec::<usize>::new);
    let mut math_choice = use_signal(|| Option::<i32>::None);
    let mut trace_score = use_signal(|| Option::<u32>::None);

    let mut reset_inputs = move || {
        selected_choice.set(None);
        pinyin_init.set(None);
        pinyin_medial.set(None);
        pinyin_final.set(None);
        pinyin_tone.set(None);
        word_order.set(Vec::new());
        word_build.set(Vec::new());
        math_choice.set(None);
        trace_score.set(None);
        feedback.set(None);
        speech_listening.set(false);
        speech_transcript.set(None);
        speech_error.set(None);
    };

    let mut start_lesson = move |lesson: Lesson| {
        quest_run.set(None);
        challenge_run.set(None);
        let lesson = if mistakes::is_review_lesson(&lesson) {
            lesson
        } else {
            game::shuffle_lesson(&lesson)
        };
        let next_session = LessonSession::new(lesson);
        let cur_question = next_session.current().map(|q| q.question.clone());
        let next_question = next_session.upcoming().map(|q| q.question.clone());
        session.set(Some(next_session));
        reset_inputs();
        combo.set(game::ComboState::default());
        run_xp.set(0);
        run_wrong_ids.set(Vec::new());
        run_done_ids.set(Vec::new());
        run_started_at.set(game::now_ms());
        run_finished_at.set(0.0);
        last_stars.set(None);
        view.set(View::Lesson);
        if let Some(q) = cur_question {
            play_question_audio(&q);
        }
        if let Some(q) = next_question {
            prefetch_question_audio(&q);
        }
    };

    let bank_idx = *bank_index.read();
    let current_bank = &BANKS[bank_idx];
    let all_courses = all_courses_signal.read().clone();
    let lesson_prefix = format!("{}_", current_bank.id);
    let all_lessons: Vec<Lesson> = all_courses
        .iter()
        .filter(|l| l.id.starts_with(&lesson_prefix))
        .cloned()
        .collect();

    let mut switch_bank = move |idx: usize| {
        if *bank_index.peek() == idx {
            return;
        }
        audio::stop();
        bank_index.set(idx);
        let _ = LocalStorage::set(BANK_KEY, BANKS[idx].id);
        progress.set(load_progress(BANKS[idx].id));
        star_store.set(game::StarStore::load(BANKS[idx].id));
        session.set(None);
        reset_inputs();
        combo.set(game::ComboState::default());
        view.set(View::Map);
    };

    // 用错题拼一条复习关，复用 LessonSession 的答题流程
    let start_review_lesson = move |ids: Vec<String>, tag: String, title: String, subtitle: String| {
        let entries: Vec<mistakes::MistakeEntry> = {
            let book = mistake_book.read();
            ids.iter()
                .filter_map(|id| book.entries.iter().find(|e| &e.question_id == id).cloned())
                .collect()
        };
        let review_courses = all_courses_signal.read().clone();
        let mut start = start_lesson;
        if let Some(lesson) =
            mistakes::build_review_lesson(&review_courses, &entries, &tag, &title, &subtitle, 10)
        {
            start(lesson);
        }
    };
    let start_due_review = move |_ids: Vec<String>| {
        let day = today.read().clone();
        let due_ids: Vec<String> = mistakes::due_entries_sorted(&mistake_book.read().entries, &day)
            .into_iter()
            .map(|e| e.question_id)
            .collect();
        start_review_lesson(
            due_ids,
            format!("daily_{day}"),
            "每日复习关".to_string(),
            "按遗忘曲线复习今天到期的错题，连对后间隔会逐渐拉长".to_string(),
        );
    };

    // 进入一个已经解析好的世界地图节点关卡；返回是否成功进入，失败时由调用方给出提示。
    let mut launch_quest_lesson =
        move |subject: Subject, node_index: usize, is_boss: bool, lesson: Option<Lesson>| -> bool {
        let Some(lesson) = lesson else {
            return false;
        };
        let mut start = start_lesson;
        start(lesson);
        quest_run.set(Some(QuestRun {
            subject,
            node_index,
            is_boss,
        }));
        view.set(View::Lesson);
        true
    };

    // 按当前关卡列表重新解析某节点（结算页的「下一关 / 再挑战一次」用）。
    let mut start_quest_node = move |subject: Subject, node_index: usize| -> bool {
        let courses = all_courses_signal.read().clone();
        let lessons = {
            let hanzi = hanzi_lessons.read();
            quest::world_lessons_with(&courses, subject, &hanzi[..])
        };
        let is_boss = quest::is_boss(node_index, lessons.len());
        let lesson = if is_boss {
            quest::build_boss_lesson(
                subject,
                quest::segment_of(node_index),
                &lessons,
                quest::rand_below,
            )
        } else {
            lessons.get(node_index).cloned()
        };
        launch_quest_lesson(subject, node_index, is_boss, lesson)
    };

    let cur_bank_id = current_bank.id;
    let mut show_toast = move |msg: String| {
        toast.set(Some(msg.clone()));
        spawn(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(sleep_ms(2600)).await;
            let still_same = toast.read().as_deref() == Some(msg.as_str());
            if still_same {
                toast.set(None);
            }
        });
    };
    // 开始今天的每日挑战：从四科题库随机抽最多 10 题混合成一场；完成后当天不能再开。
    let mut start_challenge = move |_: ()| {
        let day = current_day(&today);
        if challenge_store.read().completed_on(&day) {
            show_toast("今天的每日挑战已经完成啦，明天再来刷新连续天数！".to_string());
            return;
        }
        let mut catalog = all_courses_signal.read().clone();
        catalog.extend(hanzi_lessons.read().iter().cloned());
        let Some(lesson) =
            daily_challenge::build_challenge_lesson(&catalog, &day, quest::rand_below)
        else {
            show_toast("题库暂时没有题目，稍后再来试试吧".to_string());
            return;
        };
        challenge_result.set(None);
        let mut start = start_lesson;
        start(lesson);
        challenge_run.set(Some(day));
    };
    let mut apply_lesson_reset =
        move |subject: Subject, node_id: &str, question_ids: &[String], hanzi_chars: &[String]| {
            reset::reset_lesson(subject, node_id, question_ids, hanzi_chars);
            quest_store.set(quest::QuestStore::load());
            mastery_store.set(mastery::MasteryStore::load());
            mistake_book.set(mistakes::MistakeBook::load());
            hanzi_store.set(hanzi::HanziStore::load());
            star_store.set(game::StarStore::load(cur_bank_id));
        };
    let mut apply_full_reset = move || {
        reset::reset_all_progress();
        quest_store.set(quest::QuestStore::load());
        mastery_store.set(mastery::MasteryStore::load());
        mistake_book.set(mistakes::MistakeBook::load());
        hanzi_store.set(hanzi::HanziStore::load());
        progress.set(load_progress(cur_bank_id));
        star_store.set(game::StarStore::load(cur_bank_id));
        stats.set(motivation::LearningStats::load());
        challenge_store.set(daily_challenge::load_record());
        challenge_run.set(None);
        challenge_result.set(None);
        quest_run.set(None);
        session.set(None);
        reset_inputs();
    };

    let cur_progress = progress.read().clone();
    let all_done = cur_progress.all_completed(&all_lessons);
    let mastery_snapshot = mastery_store.read().clone();
    let recommended = mastery::recommend_lesson(&all_lessons, &cur_progress, &mastery_snapshot)
        .cloned();
    let book_rows = mistakes::book_rows(
        &all_courses,
        &mistake_book.read().entries,
        today.read().as_str(),
    );
    let mistake_count = mistake_book.read().entries.len();
    let stats_snapshot = stats.read().clone();
    let day_key = current_day(&today);
    let challenge_available = all_courses
        .iter()
        .map(|l| l.questions.len())
        .sum::<usize>()
        + hanzi_lessons
            .read()
            .iter()
            .map(|l| l.questions.len())
            .sum::<usize>();
    let header_streak = stats_snapshot.current_streak(&day_key);
    let header_xp = stats_snapshot.total_xp();
    rsx! {
        style { dangerous_inner_html: CUSTOM_CSS }
        div {
            class: "eq-app min-h-screen bg-[#f7f9fc] text-[#3c3c3c] font-sans flex flex-col",
            onpointerdown: move |_| audio::retry_pending(),
            // 顶部状态栏
            header { class: "eq-header sticky top-0 z-20 bg-white border-b-2 border-slate-200 px-3 sm:px-4 min-h-16 flex items-center justify-between gap-2",
                button {
                    class: "flex items-center gap-1.5 sm:gap-2 font-extrabold text-base sm:text-lg text-slate-800 cursor-pointer shrink-0",
                    onclick: move |_| {
                        audio::stop();
                        view.set(View::Map)
                    },
                    span { class: "w-9 h-9 rounded-xl bg-[#58cc02] text-white flex items-center justify-center border-b-4 border-[#46a302]", "蓁" }
                    span { class: "hidden min-[380px]:inline", "蓁宝学堂" }
                }
                div { class: "flex items-center gap-1 sm:gap-2 text-xs sm:text-sm font-extrabold min-w-0",
                    button {
                        class: "px-1.5 sm:px-2.5 py-1 rounded-xl bg-sky-50 text-[#0284c7] cursor-pointer whitespace-nowrap",
                        title: "学习报告",
                        onclick: move |_| view.set(View::Report),
                        "📊"
                        span { class: "hidden sm:inline", " 学习报告" }
                    }
                    button {
                        class: "px-1.5 sm:px-2.5 py-1 rounded-xl bg-rose-50 text-rose-500 cursor-pointer whitespace-nowrap",
                        title: "错题本",
                        onclick: move |_| view.set(View::Book),
                        "📕"
                        span { class: "hidden sm:inline", " 错题本" }
                        " {mistake_count}"
                    }
                    span { class: "px-1.5 sm:px-2.5 py-1 rounded-xl bg-orange-50 text-[#ff9600]", "🔥 {header_streak}" }
                    span { class: "px-1.5 sm:px-2.5 py-1 rounded-xl bg-amber-50 text-amber-500", "⚡ {header_xp}" }
                    span { class: "px-1.5 sm:px-2.5 py-1 rounded-xl bg-sky-50 text-[#1cb0f6]", "🛡️ {cur_progress.shields}" }
                }
            }

            if let Some(badge) = new_badge.read().clone() {
                div { class: "eq-badge-toast fixed top-20 left-1/2 -translate-x-1/2 z-30 eq-pop bg-amber-100 border-2 border-amber-300 text-amber-800 rounded-2xl px-5 py-3 shadow-md flex items-center gap-3 font-extrabold w-max max-w-[calc(100vw-2rem)]",
                    span { "🏅 解锁新成就：{badge}" }
                    button { class: "text-amber-500 font-bold", onclick: move |_| new_badge.set(None), "✕" }
                }
            }

            if let Some(target) = reset_target.read().clone() {
                {
                    let (heading, body, cancel_label, confirm_label) = match target.clone() {
                        ResetTarget::Node { title, .. } => (
                            format!("确定要重置「{title}」吗？"),
                            "这一关的已通过/最佳成绩/星级、题目掌握度、本关错题和（汉字关）认字写字记录都会被清空，本关会重新变为可挑战。后面已经通关的关卡保持通关，不会回锁。".to_string(),
                            "取消".to_string(),
                            "确认重置".to_string(),
                        ),
                        ResetTarget::AllFirst => (
                            "确定要重置全部进度吗？".to_string(),
                            "将清空所有闯关进度、星级、掌握度、错题本、汉字认字/写字记录、每日挑战记录，以及学习统计（XP、打卡、成就）；每日目标等设置会保留。".to_string(),
                            "取消".to_string(),
                            "继续".to_string(),
                        ),
                        ResetTarget::AllSecond => (
                            "再次确认：清空全部学习进度".to_string(),
                            "此操作不可恢复！所有关卡进度、错题和汉字记录都会被清空（每日目标等设置保留）。".to_string(),
                            "返回".to_string(),
                            "确认清空".to_string(),
                        ),
                    };
                    rsx! {
                        div { class: "fixed inset-0 z-40 bg-slate-900/40 flex items-center justify-center p-4",
                            div { class: "bg-white rounded-3xl border-2 border-slate-200 max-w-md w-full p-6 space-y-4 shadow-xl",
                                div { class: "text-lg font-extrabold text-slate-800", "{heading}" }
                                div { class: "text-sm font-bold text-slate-500 leading-relaxed", "{body}" }
                                div { class: "flex justify-end gap-2",
                                    button {
                                        class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 text-sm font-extrabold cursor-pointer",
                                        onclick: move |_| reset_target.set(None),
                                        "{cancel_label}"
                                    }
                                    button {
                                        class: "px-4 py-2 rounded-2xl bg-rose-500 text-white text-sm font-extrabold border-b-4 border-rose-700 cursor-pointer",
                                        onclick: move |_| {
                                            match target.clone() {
                                                ResetTarget::Node { subject, node_id, title, question_ids, hanzi_chars } => {
                                                    apply_lesson_reset(subject, &node_id, &question_ids, &hanzi_chars);
                                                    reset_target.set(None);
                                                    show_toast(format!("已重置「{title}」"));
                                                }
                                                ResetTarget::AllFirst => {
                                                    reset_target.set(Some(ResetTarget::AllSecond));
                                                }
                                                ResetTarget::AllSecond => {
                                                    apply_full_reset();
                                                    reset_target.set(None);
                                                    show_toast("已清空全部学习进度（每日目标设置保留）".to_string());
                                                }
                                            }
                                        },
                                        "{confirm_label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if let Some(msg) = toast.read().clone() {
                div { class: "eq-toast fixed bottom-6 left-1/2 -translate-x-1/2 z-50 eq-pop bg-slate-800 text-white text-sm font-extrabold px-5 py-3 rounded-2xl shadow-lg w-max max-w-[calc(100vw-2rem)] text-center",
                    "{msg}"
                }
            }

            main { class: "flex-1 w-full max-w-3xl lg:max-w-6xl mx-auto px-3 sm:px-4 py-5 sm:py-6",
                match *view.read() {
                    View::Map => {
                        rsx! {
                            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-5 items-start",
                                // 左栏：4 张学科世界地图主入口
                                div { class: "space-y-5",
                                    div { class: "rounded-3xl border-2 border-amber-200 bg-gradient-to-r from-amber-50 via-white to-sky-50 p-6 space-y-1.5",
                                        h1 { class: "text-2xl font-extrabold text-slate-800", "🗺️ 选择世界，开始闯关" }
                                        p { class: "text-sm font-bold text-slate-500 leading-relaxed", "语文数学英语拼音全部题库都已放进四张世界地图：正确率 ≥80% 通关解锁下一关，每 8 关挑战一位 👑 Boss；击败本段 Boss，下一段才会出现在地图上。" }
                                    }
                                    daily_challenge::DailyChallengeCard {
                                        today: day_key.clone(),
                                        record: challenge_store.read().clone(),
                                        available: challenge_available,
                                        on_start: move |_| start_challenge(()),
                                    }
                                    div { class: "grid grid-cols-1 sm:grid-cols-2 gap-4",
                                        for world in quest::WORLDS.iter() {
                                            {
                                                let world_subject = world.subject;
                                                let cached_chinese = chinese_world_cache.read();
                                                let bank_world = if world_subject == Subject::Chinese {
                                                    Vec::new()
                                                } else {
                                                    quest::world_lessons_with(&all_courses, world_subject, &[])
                                                };
                                                let lessons: &[Lesson] = if world_subject == Subject::Chinese {
                                                    &cached_chinese[..]
                                                } else {
                                                    &bank_world[..]
                                                };
                                                let total = lessons.len();
                                                let prog = quest_store.read().world(world_subject);
                                                let passed = prog.passed_count();
                                                let bosses_total = quest::segment_count(total);
                                                let bosses = prog.defeated_bosses(world_subject, total);
                                                let next = prog.next_node(world_subject, &lessons);
                                                let complete = total > 0 && passed >= total;
                                                let pct = if total > 0 { (passed * 100 / total).min(100) } else { 0 };
                                                let header_cls = format!(
                                                    "bg-gradient-to-r {} p-5 text-white relative overflow-hidden",
                                                    world.card_class
                                                );
                                                let next_label = match next {
                                                    Some(n) if quest::is_boss(n, total) => format!("下一关：第 {} 关 · 👑 Boss 综合挑战", n + 1),
                                                    Some(n) => {
                                                        let title = quest::world_node_id(world_subject, &lessons, n)
                                                            .and_then(|id| lessons.iter().find(|l| l.id == id).map(|l| l.title.clone()))
                                                            .unwrap_or_default();
                                                        format!("下一关：第 {} 关 · {}", n + 1, title)
                                                    }
                                                    None => if complete { "🎉 这张地图已全部通关！".to_string() } else { "可以重新挑战已通过的关卡".to_string() },
                                                };
                                                let content_note = match world_subject {
                                                    Subject::English => "拼读 · 高频词 + 12 册英语",
                                                    Subject::Chinese => "汉字森林 学段一 240 关 + 语文 24 关 + 阅读 8 关 + 学段二 170 关 + 学段三 140 关",
                                                    Subject::Math => "课标新路径 5 段 · 40 关 · 400 题",
                                                    _ => "12 册全部题目",
                                                };
                                                rsx! {
                                                    button {
                                                        key: "{world.name}",
                                                        class: "text-left rounded-3xl border-2 border-slate-200 bg-white overflow-hidden shadow-sm hover:border-[#1cb0f6] hover:-translate-y-0.5 transition cursor-pointer flex flex-col",
                                                        onclick: move |_| {
                                                            audio::stop();
                                                            quest_notice.set(None);
                                                            quest_segment.set(None);
                                                            quest_world.set(Some(world_subject));
                                                            view.set(View::Quest);
                                                        },
                                                        div { class: "{header_cls}",
                                                            div { class: "flex items-center justify-between gap-3",
                                                                div {
                                                                    div { class: "text-2xl font-extrabold drop-shadow-sm", "{world.emoji} {world.name}" }
                                                                    div { class: "text-xs font-bold text-white/90 mt-0.5", "{world.subject.display_name()} · {world.tagline}" }
                                                                }
                                                                span { class: "text-4xl", "{world.emoji}" }
                                                            }
                                                        }
                                                        div { class: "p-5 space-y-3 flex-1 flex flex-col",
                                                            div { class: "flex items-center justify-between gap-2 text-xs font-extrabold",
                                                                span { class: "text-slate-500", "⭐ 已通过 {passed}/{total} 关" }
                                                                span { class: "text-amber-500", "👑 Boss {bosses}/{bosses_total}" }
                                                            }
                                                            div { class: "h-2.5 rounded-full bg-slate-100 overflow-hidden",
                                                                div { class: "h-full rounded-full bg-gradient-to-r from-amber-400 to-[#58cc02]", style: "width: {pct}%" }
                                                            }
                                                            div { class: "text-xs font-bold text-slate-500", "{next_label}" }
                                                            div { class: "mt-auto flex items-center justify-between gap-2 pt-1",
                                                                span { class: "px-2 py-0.5 rounded-lg bg-slate-100 text-[11px] font-extrabold text-slate-500", "{content_note}" }
                                                                span { class: "px-4 py-2 rounded-2xl bg-[#58cc02] text-white text-sm font-extrabold border-b-4 border-[#46a302]", "进入地图 →" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    div { class: "rounded-3xl border-2 border-sky-200 bg-gradient-to-r from-sky-50 to-white p-5 flex items-center justify-between gap-3 flex-wrap",
                                        div {
                                            div { class: "text-sm font-extrabold text-slate-700", "📊 家长学习周报" }
                                            div { class: "text-xs font-bold text-slate-400 mt-0.5", "按周查看做题数、正确率、新学会的字和错题 Top，给家长的一句建议" }
                                        }
                                        button {
                                            class: "px-4 py-2 rounded-2xl bg-[#1cb0f6] text-white text-sm font-extrabold border-b-4 border-[#0284c7] cursor-pointer",
                                            onclick: move |_| view.set(View::Report),
                                            "查看学习报告 →"
                                        }
                                    }
                                    div { class: "rounded-3xl border-2 border-slate-200 bg-white p-5 flex items-center justify-between gap-3 flex-wrap",
                                        div {
                                            div { class: "text-sm font-extrabold text-slate-700", "🧹 进度管理" }
                                            div { class: "text-xs font-bold text-slate-400 mt-0.5", "想从头再练？可以清空全部闯关进度、错题和汉字记录（每日目标等设置会保留）" }
                                        }
                                        button {
                                            class: "px-4 py-2 rounded-2xl bg-white border-2 border-rose-200 text-rose-500 text-sm font-extrabold hover:bg-rose-50 cursor-pointer",
                                            onclick: move |_| reset_target.set(Some(ResetTarget::AllFirst)),
                                            "重置全部进度"
                                        }
                                    }
                                }

                                // 右栏：今日推荐 / 每日复习 / 学习激励——今日目标 / 连续打卡 / 近 7 天 / 成就徽章
                                div { class: "space-y-5",
                                    if let Some(rec) = recommended.clone() {
                                        {
                                            let (m, t) = mastery::lesson_progress(&mastery_snapshot, &rec);
                                            let start_rec = rec.clone();
                                            rsx! {
                                                div { class: "bg-gradient-to-r from-[#e8f7ff] to-[#f0fff4] rounded-3xl border-2 border-[#1cb0f6] p-5 space-y-3",
                                                    div { class: "text-xs font-extrabold text-[#0284c7]", "✨ 今日推荐" }
                                                    div { class: "text-lg font-extrabold text-slate-800", "{rec.subject.display_name()} · {rec.title}" }
                                                    div { class: "text-xs font-semibold text-slate-500", "当前掌握 {m}/{t} 题，先把这一关补牢吧" }
                                                    button {
                                                        class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold text-sm border-b-4 border-[#46a302]",
                                                        onclick: move |_| start_lesson(start_rec.clone()),
                                                        "开始今日推荐 →"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    // 每日复习关入口（有待复习错题时优先展示）
                                    mistakes::ReviewHomeCard {
                                        rows: book_rows.clone(),
                                        today_ready: !today.read().is_empty(),
                                        on_start: move |ids: Vec<String>| start_due_review(ids),
                                        on_open_book: move |_| view.set(View::Book),
                                    }
                                    motivation::MotivationPanel {
                                        stats: stats_snapshot.clone(),
                                        today: day_key.clone(),
                                        on_set_goal: move |goal: u32| {
                                            let day = current_day(&today);
                                            let newly = stats.write().set_goal(goal, &day);
                                            if let Some(a) = newly.last() {
                                                new_badge.set(Some(a.title().to_string()));
                                            }
                                        },
                                    }
                                }
                            }
                        }
                    }

                    View::Quest => {
                        let Some(subject) = *quest_world.read() else {
                            return rsx! {
                                div { class: "space-y-5",
                                    button {
                                        class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm",
                                        onclick: move |_| {
                                            audio::stop();
                                            view.set(View::Map);
                                        },
                                        "🏠 返回首页"
                                    }
                                }
                            };
                        };
                        let meta = quest::world_meta(subject);
                        let cached_chinese = chinese_world_cache.read();
                        let bank_world = if subject == Subject::Chinese {
                            Vec::new()
                        } else {
                            quest::world_lessons_with(&all_courses, subject, &[])
                        };
                        let lessons: &[Lesson] = if subject == Subject::Chinese {
                            &cached_chinese[..]
                        } else {
                            &bank_world[..]
                        };
                        let total = lessons.len();
                        let prog = quest_store.read().world(subject);
                        let passed_count = prog.passed_count();
                        let total_segments = quest::segment_count(total);
                        let bosses = prog.defeated_bosses(subject, total);
                        let all_clear = total > 0 && passed_count >= total;
                        let revealed = prog.revealed_segments(subject, &lessons);
                        let default_segment = prog
                            .next_node(subject, &lessons)
                            .map(quest::segment_of)
                            .unwrap_or(0);
                        let active_segment =
                            quest::active_segment(*quest_segment.read(), default_segment, revealed);
                        let (rec1, writ1) = hanzi_store.read().counts(1);
                        let (rec2, writ2) = hanzi_store.read().counts(2);
                        let (rec3, writ3) = hanzi_store.read().counts(3);
                        let rec_stage2 = rec1 >= hanzi::STAGE1_RECOGNITION_CHARS;
                        let rec_stage3 = rec2
                            >= hanzi::STAGE1_RECOGNITION_CHARS + hanzi::STAGE2_RECOGNITION_CHARS;
                        let writ_stage2 = writ1 >= hanzi::STAGE1_WRITING_CHARS;
                        let writ_stage3 = writ2
                            >= hanzi::STAGE1_WRITING_CHARS + hanzi::STAGE2_WRITING_CHARS;
                        let (recognized, rec_pct, rec_label, rec_goal, rec_note) = if rec_stage3 {
                            let done = rec3.saturating_sub(
                                hanzi::STAGE1_RECOGNITION_CHARS + hanzi::STAGE2_RECOGNITION_CHARS,
                            );
                            (
                                rec3,
                                ((done as u32 * 100) / hanzi::STAGE3_RECOGNITION_CHARS as u32)
                                    .min(100),
                                "第三学段",
                                3000usize,
                                "前两学段已达标（2500 字）· 第三学段目标 3000 字（新增 500 字）",
                            )
                        } else if rec_stage2 {
                            let done = rec2.saturating_sub(hanzi::STAGE1_RECOGNITION_CHARS);
                            (
                                rec2,
                                ((done as u32 * 100) / 900).min(100),
                                "第二学段",
                                2500usize,
                                "第一学段已达标（1600 字）· 第二学段目标 2500 字（新增 900 字）",
                            )
                        } else {
                            (
                                rec1,
                                ((rec1 as u32 * 100) / 1600).min(100),
                                "第一学段",
                                1600usize,
                                "第一学段（1–2 年级）：认识 1600 字 · 会写 800 字",
                            )
                        };
                        let (written, writ_pct, writ_label, writ_goal) = if writ_stage3 {
                            let done = writ3.saturating_sub(
                                hanzi::STAGE1_WRITING_CHARS + hanzi::STAGE2_WRITING_CHARS,
                            );
                            (
                                writ3,
                                ((done as u32 * 100) / hanzi::STAGE3_WRITING_CHARS as u32).min(100),
                                "第三学段",
                                2500usize,
                            )
                        } else if writ_stage2 {
                            let done = writ2.saturating_sub(hanzi::STAGE1_WRITING_CHARS);
                            (
                                writ2,
                                ((done as u32 * 100) / 800).min(100),
                                "第二学段",
                                1600usize,
                            )
                        } else {
                            (
                                writ1,
                                ((writ1 as u32 * 100) / 800).min(100),
                                "第一学段",
                                800usize,
                            )
                        };
                        let rec_done_note = if rec_stage3 && rec3 >= 3000 {
                            "三学段已达标：认识 3000 字"
                        } else {
                            rec_note
                        };
                        let writ_done_note = if writ_stage3 && writ3 >= 2500 {
                            "三学段已达标：会写 2500 字"
                        } else {
                            ""
                        };
                        let header_class = format!(
                            "rounded-3xl bg-gradient-to-r {} p-6 text-white shadow-sm",
                            meta.card_class
                        );
                        rsx! {
                            div { class: "space-y-5",
                                div { class: "flex items-center justify-between gap-2 flex-wrap",
                                    button {
                                        class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm",
                                        onclick: move |_| {
                                            audio::stop();
                                            quest_world.set(None);
                                            view.set(View::Map);
                                        },
                                        "🏠 返回首页"
                                    }
                                    span { class: "text-xs font-bold text-slate-400", "闯关进度按关卡 id 保存，不再按年级册子区分" }
                                }
                                div { class: "{header_class}",
                                    div { class: "flex items-center justify-between gap-3 flex-wrap",
                                        div {
                                            div { class: "text-xs font-extrabold text-white/85", "🗺️ 世界地图 · {meta.subject.display_name()}" }
                                            div { class: "text-3xl font-extrabold", "{meta.emoji} {meta.name}" }
                                            div { class: "text-sm font-bold text-white/90 mt-1", "{meta.tagline}" }
                                        }
                                        div { class: "text-right text-xs font-extrabold text-white/95 space-y-1",
                                            div { "⭐ 已通过 {passed_count}/{total} 关" }
                                            div { "👑 击败 Boss {bosses}/{total_segments}" }
                                        }
                                    }
                                    if subject == Subject::Chinese {
                                        div { class: "mt-4 space-y-2",
                                            div { class: "text-xs font-extrabold text-white/85", "{rec_done_note}" }
                                            div {
                                                div { class: "flex items-center justify-between text-xs font-extrabold",
                                                    span { "🌱 已认识 {recognized} / {rec_goal}（{rec_label}）" }
                                                    span { "{rec_pct}%" }
                                                }
                                                div { class: "mt-1 h-2.5 rounded-full bg-white/30 overflow-hidden",
                                                    div { class: "h-full rounded-full bg-lime-200", style: "width: {rec_pct}%" }
                                                }
                                            }
                                            div {
                                                div { class: "flex items-center justify-between text-xs font-extrabold",
                                                    span { "✏️ 会写 {written} / {writ_goal}（{writ_label}）" }
                                                    span { "{writ_pct}%" }
                                                }
                                                div { class: "mt-1 h-2.5 rounded-full bg-white/30 overflow-hidden",
                                                    div { class: "h-full rounded-full bg-amber-200", style: "width: {writ_pct}%" }
                                                }
                                            }
                                            if !writ_done_note.is_empty() {
                                                div { class: "text-xs font-extrabold text-white/85", "{writ_done_note}" }
                                            }
                                        }
                                    }
                                }
                                if let Some(notice) = quest_notice.read().clone() {
                                    div { class: "rounded-2xl bg-amber-50 border-2 border-amber-200 p-4 text-sm font-extrabold text-amber-800 flex items-center justify-between gap-3 flex-wrap",
                                        span { "{notice}" }
                                        button {
                                            class: "px-3 py-1.5 rounded-xl bg-white border-2 border-amber-300 text-amber-800 text-xs font-extrabold",
                                            onclick: move |_| quest_notice.set(None),
                                            "知道了"
                                        }
                                    }
                                }
                                if subject == Subject::Chinese {
                                    if let Some(err) = hanzi_error.read().clone() {
                                        div { class: "rounded-2xl bg-rose-50 border-2 border-rose-200 p-4 text-sm font-extrabold text-rose-600 flex items-center justify-between gap-3 flex-wrap",
                                            span { "汉字森林字表加载失败：{err}（暂时只能玩下面 12 册语文关卡，可重试加载）" }
                                            button {
                                                class: "px-3 py-1.5 rounded-xl bg-white border-2 border-rose-300 text-rose-600 text-xs font-extrabold",
                                                onclick: move |_| {
                                                    hanzi_error.set(None);
                                                    spawn(async move {
                                                        match hanzi::load_world().await {
                                                            Ok((entries, built)) => {
                                                                {
                                                                    let courses = all_courses_signal.read();
                                                                    chinese_world_cache
                                                                        .set(quest::world_lessons_with(&courses[..], Subject::Chinese, &built));
                                                                }
                                                                hanzi_lessons.set(built);
                                                                hanzi_entries.set(entries);
                                                            }
                                                            Err(err) => hanzi_error.set(Some(err)),
                                                        }
                                                    });
                                                },
                                                "重试加载"
                                            }
                                        }
                                    } else if hanzi_lessons.read().is_empty() {
                                        div { class: "rounded-2xl bg-white border-2 border-slate-200 p-4 text-sm font-extrabold text-slate-500", "正在加载汉字森林字表（第一学段 1600 字 + 第二学段 900 字 + 第三学段 500 字），暂时先显示 12 册语文关卡…" }
                                    }
                                }
                                if all_clear {
                                    div { class: "eq-pop rounded-2xl bg-amber-100 border-2 border-amber-300 text-amber-800 text-sm font-extrabold px-4 py-3 text-center", "🎉 这张世界地图已全部通关，所有 Boss 都被你击败啦！" }
                                }
                                if revealed > 1 {
                                    div { class: "flex items-center justify-between gap-2 flex-wrap",
                                        button {
                                            class: if active_segment == 0 { "px-3 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-400 text-xs font-extrabold cursor-not-allowed" } else { "px-3 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 text-xs font-extrabold cursor-pointer hover:bg-slate-50" },
                                            disabled: active_segment == 0,
                                            onclick: move |_| {
                                                if active_segment > 0 {
                                                    quest_segment.set(Some(active_segment - 1));
                                                }
                                            },
                                            "← 上一段"
                                        }
                                        span { class: "text-xs font-extrabold text-slate-500", "第 {active_segment + 1} 段 · 已解锁 {revealed} / {total_segments} 段" }
                                        button {
                                            class: if active_segment + 1 >= revealed { "px-3 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-400 text-xs font-extrabold cursor-not-allowed" } else { "px-3 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 text-xs font-extrabold cursor-pointer hover:bg-slate-50" },
                                            disabled: active_segment + 1 >= revealed,
                                            onclick: move |_| {
                                                if active_segment + 1 < revealed {
                                                    quest_segment.set(Some(active_segment + 1));
                                                }
                                            },
                                            "下一段 →"
                                        }
                                    }
                                }
                                for segment in active_segment..(active_segment + 1).min(revealed) {
                                    {
                                        let (start, end) = quest::segment_range_total(segment, total);
                                        let defeated = prog.boss_defeated(subject, segment);
                                        let seg_cls = if defeated {
                                            "rounded-3xl border-2 border-amber-300 bg-gradient-to-br from-amber-50/70 via-white to-yellow-50/70 p-4 space-y-3"
                                        } else {
                                            "rounded-3xl border-2 border-slate-200 bg-white p-4 space-y-3"
                                        };
                                        rsx! {
                                            div { key: "seg-{segment}", class: "{seg_cls}",
                                                div { class: "flex items-center justify-between gap-2 flex-wrap",
                                                    div { class: "text-sm font-extrabold text-slate-700", "第 {segment + 1} 段 · 第 {start + 1}–{end} 关" }
                                                    span {
                                                        class: if defeated { "px-2.5 py-1 rounded-xl bg-amber-100 text-amber-700 text-xs font-extrabold" } else { "px-2.5 py-1 rounded-xl bg-slate-100 text-slate-500 text-xs font-extrabold" },
                                                        if defeated { "👑 已击败 Boss" } else { "👑 Boss 守护中" }
                                                    }
                                                }
                                                div { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3",
                                                    for node_index in start..end {
                                                        {
                                                            let boss = quest::is_boss(node_index, total);
                                                            let node_id = quest::world_node_id(subject, &lessons, node_index).unwrap_or_default();
                                                            let passed = prog.is_passed(&node_id);
                                                            let unlocked = prog.is_unlocked(subject, &lessons, node_index);
                                                            let best = prog.best_accuracy(&node_id);
                                                            let lesson = if boss { None } else { lessons.get(node_index).cloned() };
                                                            let title = if boss {
                                                                "Boss 综合挑战".to_string()
                                                            } else {
                                                                lesson
                                                                    .as_ref()
                                                                    .map(|l| l.title.clone())
                                                                    .unwrap_or_else(|| format!("第 {} 关", node_index + 1))
                                                            };
                                                            let subtitle = if boss {
                                                                format!("本段 {} 关混合 · 10 题", end - start)
                                                            } else {
                                                                lesson
                                                                    .as_ref()
                                                                    .map(|l| format!("{} · {} 题", l.subtitle, l.questions.len()))
                                                                    .unwrap_or_default()
                                                            };
                                                            let hanzi_preview = if subject == Subject::Chinese && !boss {
                                                                lesson.as_ref().filter(|l| hanzi::is_hanzi_lesson(&l.id)).map(|l| hanzi::level_chars(l).join(" "))
                                                            } else {
                                                                None
                                                            };
                                                            let card_cls = if boss {
                                                                if passed {
                                                                    "text-left rounded-2xl border-2 border-amber-400 bg-gradient-to-br from-amber-50 via-yellow-50 to-orange-100 p-4 shadow-[0_4px_0_0_#f59e0b] cursor-pointer"
                                                                } else if unlocked {
                                                                    "text-left rounded-2xl border-2 border-amber-400 bg-gradient-to-br from-amber-50 via-yellow-50 to-orange-100 p-4 shadow-[0_4px_0_0_#fbbf24] hover:from-amber-100 cursor-pointer"
                                                                } else {
                                                                    "text-left rounded-2xl border-2 border-amber-200 bg-amber-50/50 p-4 opacity-60"
                                                                }
                                                            } else if passed {
                                                                "text-left rounded-2xl border-2 border-emerald-300 bg-emerald-50 p-4 cursor-pointer"
                                                            } else if unlocked {
                                                                "text-left rounded-2xl border-2 border-slate-200 bg-white hover:border-[#1cb0f6] hover:bg-sky-50 p-4 cursor-pointer"
                                                            } else {
                                                                "text-left rounded-2xl border-2 border-slate-200 bg-slate-50 p-4 opacity-60"
                                                            };
                                                            let badge_cls = if boss {
                                                                "w-9 h-9 rounded-xl bg-amber-400 text-white flex items-center justify-center text-base font-extrabold shrink-0"
                                                            } else if passed {
                                                                "w-9 h-9 rounded-xl bg-[#58cc02] text-white flex items-center justify-center text-sm font-extrabold shrink-0"
                                                            } else if unlocked {
                                                                "w-9 h-9 rounded-xl bg-sky-100 text-[#0284c7] flex items-center justify-center text-sm font-extrabold shrink-0"
                                                            } else {
                                                                "w-9 h-9 rounded-xl bg-slate-200 text-slate-500 flex items-center justify-center text-sm font-extrabold shrink-0"
                                                            };
                                                            let status_cls = if passed {
                                                                "text-[11px] font-extrabold text-emerald-600"
                                                            } else if unlocked {
                                                                "text-[11px] font-extrabold text-[#0284c7]"
                                                            } else {
                                                                "text-[11px] font-extrabold text-slate-400"
                                                            };
                                                            let mastery_text = if boss {
                                                                None
                                                            } else {
                                                                lesson.as_ref().map(|l| {
                                                                    let (m, t) = mastery::lesson_progress(&mastery_snapshot, l);
                                                                    format!("已掌握 {m}/{t}")
                                                                })
                                                            };
                                                            let lock_hint = if boss {
                                                                format!("完成本段前 {} 关解锁", end - start - 1)
                                                            } else {
                                                                "完成上一关解锁".to_string()
                                                            };
                                                            let click_lesson = lesson.clone();
                                                            let click_boss = boss;
                                                            let click_segment = if boss {
                                                                Some(lessons.get(start..end).map(|seg| seg.to_vec()).unwrap_or_default())
                                                            } else {
                                                                None
                                                            };
                                                            let mastery_done = lesson
                                                                .as_ref()
                                                                .map(|l| mastery::lesson_progress(&mastery_snapshot, l).0)
                                                                .unwrap_or(0);
                                                            let hanzi_touched = lesson
                                                                .as_ref()
                                                                .filter(|l| hanzi::is_hanzi_lesson(&l.id))
                                                                .is_some_and(|l| {
                                                                    let (r, w) = hanzi_store.read().progress_of(&hanzi::level_chars(l));
                                                                    r > 0 || w > 0
                                                                });
                                                            let has_progress = passed || best.is_some() || mastery_done > 0 || hanzi_touched;
                                                            let reset_node_id = node_id.clone();
                                                            let reset_title = title.clone();
                                                            let reset_question_ids: Vec<String> = lesson
                                                                .as_ref()
                                                                .map(|l| l.questions.iter().map(|q| q.id.clone()).collect())
                                                                .unwrap_or_default();
                                                            let reset_hanzi_chars: Vec<String> = lesson
                                                                .as_ref()
                                                                .filter(|l| hanzi::is_hanzi_lesson(&l.id))
                                                                .map(hanzi::level_chars)
                                                                .unwrap_or_default();
                                                            rsx! {
                                                                div {
                                                                    key: "node-{node_id}",
                                                                    class: "{card_cls}",
                                                                    onclick: move |_| {
                                                                        if unlocked {
                                                                            quest_notice.set(None);
                                                                            let lesson_to_start = if click_boss {
                                                                                click_segment.as_deref().and_then(|seg| {
                                                                                    quest::build_boss_lesson_from_segment(
                                                                                        subject,
                                                                                        quest::segment_of(node_index),
                                                                                        seg,
                                                                                        quest::rand_below,
                                                                                    )
                                                                                })
                                                                            } else {
                                                                                click_lesson.clone()
                                                                            };
                                                                            if !launch_quest_lesson(subject, node_index, click_boss, lesson_to_start) {
                                                                                quest_notice.set(Some("这一关的题目还没准备好，请稍候再试；如果一直进不去，请刷新页面重试。".to_string()));
                                                                            }
                                                                        }
                                                                    },
                                                                    div { class: "flex items-start justify-between gap-2",
                                                                        span { class: "{badge_cls}", if boss { "👑" } else { "{node_index + 1}" } }
                                                                        div { class: "flex items-center gap-1",
                                                                            span {
                                                                                class: "{status_cls}",
                                                                                if passed { "⭐ 已通过" } else if unlocked { "▶ 可挑战" } else { "🔒 未解锁" }
                                                                            }
                                                                            if has_progress {
                                                                                button {
                                                                                    class: "w-8 h-8 rounded-lg bg-white/90 border border-slate-200 text-slate-400 text-xs font-extrabold hover:text-rose-500 hover:border-rose-300 cursor-pointer shrink-0 flex items-center justify-center",
                                                                                    title: "重置这一关",
                                                                                    onclick: move |evt: MouseEvent| {
                                                                                        evt.stop_propagation();
                                                                                        reset_target.set(Some(ResetTarget::Node {
                                                                                            subject,
                                                                                            node_id: reset_node_id.clone(),
                                                                                            title: reset_title.clone(),
                                                                                            question_ids: reset_question_ids.clone(),
                                                                                            hanzi_chars: reset_hanzi_chars.clone(),
                                                                                        }));
                                                                                    },
                                                                                    "↻"
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    div { class: if boss { "text-base font-extrabold text-amber-800 mt-2" } else { "text-base font-extrabold text-slate-800 mt-2" }, "{title}" }
                                                                    div { class: "text-[11px] font-semibold text-slate-500 mt-0.5 line-clamp-2", "{subtitle}" }
                                                                    if let Some(chars_text) = hanzi_preview {
                                                                        div { class: "mt-1.5 text-xs font-extrabold text-emerald-700 tracking-wide", "{chars_text}" }
                                                                    }
                                                                    if let Some(mt) = mastery_text {
                                                                        div { class: "mt-1 text-[11px] font-extrabold text-emerald-600", "{mt}" }
                                                                    }
                                                                    div { class: "mt-2 flex items-center justify-between gap-2 text-[11px] font-extrabold",
                                                                        if let Some(acc) = best {
                                                                            span { class: "text-amber-600", "最佳 {acc}%" }
                                                                        } else {
                                                                            span { class: "text-slate-400", "通关线 80%" }
                                                                        }
                                                                        if !unlocked {
                                                                            span { class: "text-slate-400", "{lock_hint}" }
                                                                        } else if !passed {
                                                                            span { class: "text-[#58cc02]", "开始 →" }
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
                                if revealed < total_segments {
                                    div { class: "rounded-3xl border-2 border-dashed border-slate-300 bg-gradient-to-r from-slate-100 via-white to-slate-100 p-6 text-center space-y-1.5",
                                        div { class: "text-3xl", "🌫️" }
                                        div { class: "text-sm font-extrabold text-slate-500", "更多关卡即将解锁" }
                                        div { class: "text-xs font-bold text-slate-400", "击败第 {revealed} 段 Boss（正确率 ≥80%），第 {revealed + 1} 段就会出现在地图上 · 还有 {total_segments - revealed} 段等待探索" }
                                    }
                                }
                            }
                        }
                    }

                    View::Lesson => {
                        let Some(sess) = session.read().clone() else {
                            return rsx! { div { "未找到关卡" } };
                        };
                        let Some(queued) = sess.current().cloned() else {
                            return rsx! { div { "正在结算..." } };
                        };
                        let q = queued.question.clone();
                        let q_subject = all_courses
                            .iter()
                            .chain(hanzi_lessons.read().iter())
                            .find_map(|l| {
                                l.questions
                                    .iter()
                                    .any(|qq| qq.id == q.id)
                                    .then_some(l.subject)
                            })
                            .unwrap_or(sess.lesson.subject);
                        let q_audio_key = q.audio_key.clone();
                        let q_speak_text = q.speak_text.clone();
                        let q_speak_lang = q.speak_lang.clone();
                        let prompt_key = q.prompt_audio_key.clone();
                        let prompt_text = q.payload.prompt().to_string();
                        let preview_key = q_audio_key.clone();
                        let preview_text = q_speak_text.clone();
                        let preview_lang = q_speak_lang.clone();
                        let reveal_key = q_audio_key.clone();
                        let reveal_text = q_speak_text.clone();
                        let reveal_lang = q_speak_lang.clone();
                        let check_key = q_audio_key.clone();
                        let check_text = q_speak_text.clone();
                        let check_lang = q_speak_lang.clone();
                        let check_play_after = q.play_after_answer;
                        let mic_lang = q_speak_lang.clone();
                        let pct = sess.progress_percent().max(8);
                        let fb = feedback.read().clone();
                        let combo_now = *combo.read();
                        let trace_target = tracing::target_char(q_subject, &q);
                        let trace_enabled = q.hanzi.is_some();
                        let trace_char_for_cb = trace_target.clone().unwrap_or_default();

                        // 判断是否可以提交
                        let can_check = match &q.payload {
                            QuestionPayload::MultipleChoice { .. }
                            | QuestionPayload::ListeningChoice { .. } => {
                                selected_choice.read().is_some()
                            }
                            QuestionPayload::PinyinBuild { medial, .. } => {
                                pinyin_init.read().is_some()
                                    && (medial.is_none() || pinyin_medial.read().is_some())
                                    && pinyin_final.read().is_some()
                                    && pinyin_tone.read().is_some()
                            }
                            QuestionPayload::WordOrder { tokens, .. } => {
                                word_order.read().len() == tokens.len()
                            }
                            QuestionPayload::WordBuild { answer, .. } => {
                                word_build.read().len() == answer.len()
                            }
                            QuestionPayload::MathInput { .. } => math_choice.read().is_some(),
                            QuestionPayload::NumberLine { .. }
                            | QuestionPayload::MakeTen { .. } => math_choice.read().is_some(),
                            QuestionPayload::ShapeChoice { .. } => selected_choice.read().is_some(),
                            QuestionPayload::ReadAloud { .. } => speech_transcript.read().is_some(),
                            QuestionPayload::PinyinReading { .. }
                            | QuestionPayload::StoryRead { .. }
                            | QuestionPayload::PassageReading { .. } => selected_choice.read().is_some(),
                            QuestionPayload::TraceWrite { .. } => trace_score.read().is_some(),
                        };

                        rsx! {
                            div { class: "max-w-2xl mx-auto space-y-5",
                                // 进度条
                                div { class: "flex items-center gap-3",
                                    button {
                                        class: "w-10 h-10 rounded-full hover:bg-slate-200 font-bold text-slate-500",
                                        onclick: move |_| {
                                            audio::stop();
                                            if let Some(qr) = *quest_run.read() {
                                                quest_segment.set(Some(quest::segment_of(qr.node_index)));
                                                quest_world.set(Some(qr.subject));
                                                view.set(View::Quest);
                                            } else {
                                                challenge_run.set(None);
                                                view.set(View::Map);
                                            }
                                        },
                                        "✕"
                                    }
                                    div { class: "flex-1 h-4 bg-slate-200 rounded-full overflow-hidden",
                                        div {
                                            class: "h-full bg-[#58cc02] transition-all",
                                            style: "width: {pct}%",
                                        }
                                    }
                                    if combo_now.is_hot() {
                                        span { class: "eq-pop px-2.5 py-1 rounded-xl bg-orange-100 text-orange-600 text-xs font-extrabold shrink-0", "🔥 连击 ×{combo_now.current}" }
                                    }
                                    span { class: "text-xs font-extrabold text-slate-500", "剩 {sess.remaining()}/{sess.initial_total()}" }
                                }

                                // 题目卡
                                div { class: "bg-white rounded-3xl border-2 border-slate-200 p-4 sm:p-6 space-y-4",
                                    div { class: "flex items-center justify-between gap-2",
                                        if challenge_run.read().is_some() {
                                            span { class: "text-xs font-extrabold px-3 py-1 rounded-xl bg-orange-50 text-orange-500",
                                                "⚡ 每日挑战 · 四科混合"
                                            }
                                        } else {
                                            span { class: "text-xs font-extrabold px-3 py-1 rounded-xl bg-sky-50 text-[#0284c7]",
                                                "{sess.lesson.subject.icon()} {sess.lesson.subject.display_name()} · {sess.lesson.title}"
                                            }
                                        }
                                        if queued.is_retry {
                                            span { class: "text-xs font-extrabold px-2.5 py-1 rounded-xl bg-amber-100 text-amber-700", "错题再练一次" }
                                        }
                                    }

                                    h2 { class: "text-xl sm:text-2xl font-extrabold text-slate-800", "{q.payload.prompt()}" }

                                    // 发音条：作答前朗读题目（audio_only 题播题目音频，其他题播题干）；
                                    // 答案音频与 phonetic 提示在提交答案后揭示。
                                    if q.phonetic.is_some() || q.audio_key.is_some() || q.speak_text.is_some() || !q.payload.prompt().trim().is_empty() {
                                        {
                                            let is_read_aloud = matches!(&q.payload, QuestionPayload::ReadAloud { .. });
                                            rsx! {
                                                div { class: "flex flex-wrap items-center gap-2",
                                                    if fb.is_some() {
                                                        if q.audio_key.is_some() || q.speak_text.is_some() {
                                                            button {
                                                                class: "px-3.5 py-2 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 active:translate-y-0.5 text-white text-xs font-extrabold shadow-sm flex items-center gap-1.5",
                                                                onclick: move |_| {
                                                                    audio::play(
                                                                        reveal_key.as_deref(),
                                                                        reveal_text.as_deref(),
                                                                        &reveal_lang,
                                                                    );
                                                                },
                                                                "🔊 听发音"
                                                            }
                                                        }
                                                        if let Some(phonetic) = q.phonetic.clone() {
                                                            span { class: "px-3 py-1.5 rounded-xl bg-amber-50 border border-amber-200 text-amber-800 text-xs font-extrabold", "{phonetic}" }
                                                        }
                                                    } else {
                                                        if is_read_aloud || q.audio_only {
                                                            button {
                                                                class: "px-3.5 py-2 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 active:translate-y-0.5 text-white text-xs font-extrabold shadow-sm flex items-center gap-1.5",
                                                                onclick: move |_| {
                                                                    audio::play(
                                                                        preview_key.as_deref(),
                                                                        preview_text.as_deref(),
                                                                        &preview_lang,
                                                                    );
                                                                },
                                                                if is_read_aloud { "🔊 听示范" } else { "🔊 听题目" }
                                                            }
                                                        } else {
                                                            button {
                                                                class: "px-3.5 py-2 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 active:translate-y-0.5 text-white text-xs font-extrabold shadow-sm flex items-center gap-1.5",
                                                                onclick: move |_| {
                                                                    audio::play_prompt(
                                                                        prompt_key.as_deref(),
                                                                        &prompt_text,
                                                                    );
                                                                },
                                                                "🔊 听题目"
                                                            }
                                                        }
                                                        if !q.hint_after_answer {
                                                            if let Some(phonetic) = q.phonetic.clone() {
                                                                span { class: "px-3 py-1.5 rounded-xl bg-amber-50 border border-amber-200 text-amber-800 text-xs font-extrabold", "{phonetic}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    // 动态题型渲染
                                    match q.payload.clone() {
                                        QuestionPayload::MultipleChoice { options, correct_index, hint_visual, option_icons, sight_word, flash_ms, dialogue, passage, .. } => rsx! {
                                            div { class: "space-y-4",
                                                if let Some(visual) = hint_visual.as_ref() {
                                                    {render_math_visual(visual)}
                                                }
                                                if let Some(lines) = dialogue.clone() {
                                                    div { class: "space-y-2",
                                                        for (i, line) in lines.into_iter().enumerate() {
                                                            {
                                                                let is_first = i % 2 == 0;
                                                                let row_cls = if is_first { "flex justify-start" } else { "flex justify-end" };
                                                                let bubble_cls = if is_first {
                                                                    "max-w-[85%] px-4 py-2.5 rounded-2xl rounded-tl-sm border-2 border-sky-200 bg-sky-50 text-slate-800 font-extrabold text-base sm:text-lg"
                                                                } else {
                                                                    "max-w-[85%] px-4 py-2.5 rounded-2xl rounded-tr-sm border-2 border-[#58cc02] bg-[#d7ffb8] text-slate-800 font-extrabold text-base sm:text-lg"
                                                                };
                                                                rsx! {
                                                                    div { key: "dialogue-{i}", class: "{row_cls}",
                                                                        div { class: "{bubble_cls}", "{line}" }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                if let Some(text) = passage.clone() {
                                                    div { class: "rounded-2xl border-2 border-sky-200 bg-sky-50/70 p-4 text-base sm:text-lg font-bold text-slate-700 leading-relaxed whitespace-pre-line", "{text}" }
                                                }
                                                if let Some(word) = sight_word {
                                                    SightFlashQuestion {
                                                        key: "{q.id}",
                                                        word: word.clone(),
                                                        flash_ms: flash_ms.unwrap_or(1500),
                                                        options: options.clone(),
                                                        correct_index,
                                                        selected: *selected_choice.read(),
                                                        feedback_open: fb.is_some(),
                                                        on_select: move |idx| selected_choice.set(Some(idx)),
                                                    }
                                                } else {
                                                    div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                                                        for (idx, opt) in options.clone().into_iter().enumerate() {
                                                            {
                                                                let selected = *selected_choice.read() == Some(idx);
                                                                let fb_now = feedback.read().clone();
                                                                let icon = option_icons.clone().as_ref().and_then(|v| v.get(idx)).cloned();
                                                                let cls = match fb_now {
                                                                    Some(_) if idx == correct_index => "p-4 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-left font-extrabold text-lg eq-pop",
                                                                    Some(_) if selected => "p-4 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-left font-extrabold text-lg eq-shake",
                                                                    Some(_) => "p-4 rounded-2xl border-2 border-slate-200 bg-white text-left font-extrabold text-lg opacity-50",
                                                                    None if selected => "p-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold text-lg",
                                                                    None => "p-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold text-lg",
                                                                };
                                                                rsx! {
                                                                    button {
                                                                        key: "{idx}",
                                                                        class: "{cls}",
                                                                        onclick: move |_| {
                                                                            if feedback.read().is_none() {
                                                                                selected_choice.set(Some(idx));
                                                                            }
                                                                        },
                                                                        if let Some(icon) = icon {
                                                                            span { class: "block text-center text-4xl sm:text-5xl leading-none", "{icon}" }
                                                                        } else {
                                                                            "{idx + 1}. {opt}"
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        QuestionPayload::PinyinBuild { initials, medial, finals, tones, .. } => {
                                            let preview = compose_pinyin_with_medial(
                                                pinyin_init.read().as_deref(),
                                                pinyin_medial.read().as_deref(),
                                                pinyin_final.read().as_deref(),
                                                *pinyin_tone.read(),
                                            );
                                            rsx! {
                                                div { class: "space-y-3",
                                                    div { class: "py-4 rounded-2xl bg-amber-50 border-2 border-dashed border-amber-300 text-center text-4xl font-extrabold text-slate-800", "{preview}" }
                                                    div { class: "grid grid-cols-4 gap-2",
                                                        for init in initials {
                                                            {
                                                                let v = init.clone();
                                                                let selected = pinyin_init.read().as_deref() == Some(v.as_str());
                                                                rsx! {
                                                                    button {
                                                                        key: "init-{init}",
                                                                        class: if selected { "py-2.5 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold" } else { "py-2.5 rounded-xl border-2 border-slate-200 bg-white font-extrabold" },
                                                                        onclick: move |_| pinyin_init.set(Some(v.clone())),
                                                                        "{init}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if let Some(medials) = medial {
                                                        div { class: "grid grid-cols-3 gap-2",
                                                            for med in medials {
                                                                {
                                                                    let v = med.clone();
                                                                    let selected = pinyin_medial.read().as_deref() == Some(v.as_str());
                                                                    rsx! {
                                                                        button {
                                                                            key: "medial-{med}",
                                                                            class: if selected { "py-2.5 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold" } else { "py-2.5 rounded-xl border-2 border-slate-200 bg-white font-extrabold" },
                                                                            onclick: move |_| pinyin_medial.set(Some(v.clone())),
                                                                            "{med}"
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    div { class: "grid grid-cols-4 gap-2",
                                                        for fin in finals {
                                                            {
                                                                let v = fin.clone();
                                                                let selected = pinyin_final.read().as_deref() == Some(v.as_str());
                                                                rsx! {
                                                                    button {
                                                                        key: "fin-{fin}",
                                                                        class: if selected { "py-2.5 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold" } else { "py-2.5 rounded-xl border-2 border-slate-200 bg-white font-extrabold" },
                                                                        onclick: move |_| pinyin_final.set(Some(v.clone())),
                                                                        "{fin}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    div { class: "grid grid-cols-4 gap-2",
                                                        for tone in tones {
                                                            button {
                                                                key: "tone-{tone}",
                                                                class: if *pinyin_tone.read() == Some(tone) { "py-2.5 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold text-sm" } else { "py-2.5 rounded-xl border-2 border-slate-200 bg-white font-extrabold text-sm" },
                                                                onclick: move |_| pinyin_tone.set(Some(tone)),
                                                                "第 {tone} 声"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        QuestionPayload::WordOrder { tokens, .. } => rsx! {
                                            div { class: "space-y-4",
                                                div { class: "min-h-16 p-3 rounded-2xl border-2 border-dashed border-sky-300 bg-sky-50 flex flex-wrap gap-2",
                                                    for idx in word_order.read().iter().copied() {
                                                        button {
                                                            key: "ans-{idx}",
                                                            class: "px-4 py-2 rounded-xl bg-white border-2 border-[#1cb0f6] font-extrabold",
                                                            onclick: move |_| {
                                                                word_order.write().retain(|&i| i != idx);
                                                            },
                                                            "{tokens[idx]}"
                                                        }
                                                    }
                                                }
                                                div { class: "flex flex-wrap gap-2",
                                                    for (idx, tok) in tokens.iter().enumerate() {
                                                        {
                                                            let used = word_order.read().contains(&idx);
                                                            rsx! {
                                                                button {
                                                                    key: "pool-{idx}",
                                                                    disabled: used,
                                                                    class: if used { "px-4 py-2 rounded-xl bg-slate-100 text-slate-300 font-extrabold" } else { "px-4 py-2 rounded-xl bg-white border-2 border-slate-200 hover:border-[#1cb0f6] font-extrabold" },
                                                                    onclick: move |_| word_order.write().push(idx),
                                                                    "{tok}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        QuestionPayload::MathInput { choices, answer, hint_visual, .. } => rsx! {
                                            div { class: "space-y-4",
                                                if let Some(visual) = hint_visual.as_ref() {
                                                    {render_math_visual(visual)}
                                                }
                                                div { class: "grid grid-cols-2 sm:grid-cols-4 gap-3",
                                                    for num in choices {
                                                        {
                                                            let selected = *math_choice.read() == Some(num);
                                                            let fb_now = feedback.read().clone();
                                                            let cls = match fb_now {
                                                                Some(_) if num == answer => "py-4 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] font-extrabold text-2xl eq-pop",
                                                                Some(_) if selected => "py-4 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] font-extrabold text-2xl eq-shake",
                                                                Some(_) => "py-4 rounded-2xl border-2 border-slate-200 bg-white font-extrabold text-2xl opacity-50",
                                                                None if selected => "py-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold text-2xl",
                                                                None => "py-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 font-extrabold text-2xl",
                                                            };
                                                            rsx! {
                                                                button {
                                                                    key: "num-{num}",
                                                                    class: "{cls}",
                                                                    onclick: move |_| {
                                                                        if feedback.read().is_none() {
                                                                            math_choice.set(Some(num));
                                                                        }
                                                                    },
                                                                    "{num}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        QuestionPayload::NumberLine { min, max, step, answer, start, hint_visual, .. } => rsx! {
                                            div { class: "space-y-4",
                                                if let Some(visual) = hint_visual.as_ref() {
                                                    {render_math_visual(visual)}
                                                }
                                                math_interact::NumberLineQuestion {
                                                    key: "{q.id}",
                                                    min: min,
                                                    max: max,
                                                    step: step,
                                                    answer: answer,
                                                    start: start,
                                                    selected: *math_choice.read(),
                                                    feedback_correct: feedback.read().as_ref().map(|f| f.is_correct),
                                                    on_select: move |v: i32| {
                                                        if feedback.read().is_none() {
                                                            math_choice.set(Some(v));
                                                        }
                                                    },
                                                }
                                            }
                                        },
                                        QuestionPayload::MakeTen { left, right, emoji, .. } => rsx! {
                                            math_interact::MakeTenQuestion {
                                                key: "{q.id}",
                                                left: left,
                                                right: right,
                                                emoji: emoji.clone().unwrap_or_else(|| "🍎".to_string()),
                                                selected: *math_choice.read(),
                                                feedback_correct: feedback.read().as_ref().map(|f| f.is_correct),
                                                on_select: move |n: i32| {
                                                    if feedback.read().is_none() {
                                                        math_choice.set(Some(n));
                                                    }
                                                },
                                            }
                                        },
                                        QuestionPayload::ShapeChoice { svg, options, correct_index, option_icons, .. } => rsx! {
                                            math_interact::ShapeChoiceQuestion {
                                                key: "{q.id}",
                                                svg: svg.clone(),
                                                options: options.clone(),
                                                correct_index: correct_index,
                                                option_icons: option_icons.clone(),
                                                selected: *selected_choice.read(),
                                                feedback_open: feedback.read().is_some(),
                                                on_select: move |idx: usize| {
                                                    if feedback.read().is_none() {
                                                        selected_choice.set(Some(idx));
                                                    }
                                                },
                                            }
                                        },
                                        QuestionPayload::ListeningChoice { options, correct_index, option_icons, .. } => rsx! {
                                            div { class: "space-y-4",
                                                div { class: "flex items-center gap-2 text-xs font-extrabold text-sky-600",
                                                    span { class: "px-2.5 py-1 rounded-xl bg-sky-50 border border-sky-200", "🎧 听力题" }
                                                    span { "先听音频，再选出你听到的内容" }
                                                }
                                                div { class: "grid grid-cols-2 gap-3",
                                                    for (idx, opt) in options.clone().into_iter().enumerate() {
                                                        {
                                                            let selected = *selected_choice.read() == Some(idx);
                                                            let fb_now = feedback.read().clone();
                                                            let icon = option_icons.clone().as_ref().and_then(|v| v.get(idx)).cloned();
                                                            let cls = match fb_now {
                                                                Some(_) if idx == correct_index => "p-4 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-left font-extrabold text-lg eq-pop",
                                                                Some(_) if selected => "p-4 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-left font-extrabold text-lg eq-shake",
                                                                Some(_) => "p-4 rounded-2xl border-2 border-slate-200 bg-white text-left font-extrabold text-lg opacity-50",
                                                                None if selected => "p-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold text-lg",
                                                                None => "p-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold text-lg",
                                                            };
                                                            rsx! {
                                                                button {
                                                                    key: "{idx}",
                                                                    class: "{cls}",
                                                                    onclick: move |_| {
                                                                        if feedback.read().is_none() {
                                                                            selected_choice.set(Some(idx));
                                                                        }
                                                                    },
                                                                    if let Some(icon) = icon {
                                                                        span { class: "block text-center text-4xl sm:text-5xl leading-none", "{icon}" }
                                                                    } else {
                                                                        "{idx + 1}. {opt}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        QuestionPayload::StoryRead { title, audio_key, pages, question, .. } => {
                                            let story_text = pages
                                                .iter()
                                                .map(|page| page.text.as_str())
                                                .collect::<Vec<_>>()
                                                .join(" ");
                                            rsx! {
                                                reading::StoryReadView {
                                                    key: "{q.id}",
                                                    title: title.clone(),
                                                    story_audio_key: audio_key.clone(),
                                                    story_text,
                                                    pages: pages.clone(),
                                                    question: question.clone(),
                                                    selected: *selected_choice.read(),
                                                    answered: feedback.read().is_some(),
                                                    on_select: move |idx: usize| {
                                                        if feedback.read().is_none() {
                                                            selected_choice.set(Some(idx));
                                                        }
                                                    },
                                                }
                                            }
                                        },
                                        QuestionPayload::PinyinReading { passages, question, .. } => rsx! {
                                            reading::PinyinReadingView {
                                                key: "{q.id}",
                                                passages: passages.clone(),
                                                question: question.clone(),
                                                selected: *selected_choice.read(),
                                                answered: feedback.read().is_some(),
                                                on_select: move |idx: usize| {
                                                    if feedback.read().is_none() {
                                                        selected_choice.set(Some(idx));
                                                    }
                                                },
                                            }
                                        },
                                        QuestionPayload::PassageReading { title, audio_key, lines, question, .. } => {
                                            let reading_text = lines
                                                .iter()
                                                .map(|line| line.hanzi.as_str())
                                                .collect::<Vec<_>>()
                                                .join("");
                                            rsx! {
                                                reading::PassageReadingView {
                                                    key: "{q.id}",
                                                    title: title.clone(),
                                                    reading_audio_key: audio_key.clone(),
                                                    reading_text,
                                                    lines: lines.clone(),
                                                    question: question.clone(),
                                                    selected: *selected_choice.read(),
                                                    answered: feedback.read().is_some(),
                                                    on_select: move |idx: usize| {
                                                        if feedback.read().is_none() {
                                                            selected_choice.set(Some(idx));
                                                        }
                                                    },
                                                }
                                            }
                                        },
                                        QuestionPayload::WordBuild { tiles, answer, picture_emoji, audio_word, .. } => {
                                            let chosen = word_build.read().clone();
                                            let fb_now = feedback.read().clone();
                                            let is_correct_now = fb_now.as_ref().is_some_and(|f| f.is_correct);
                                            let locked = fb_now.is_some();
                                            let slot_count = answer.len();
                                            let speak_key = q.audio_key.clone();
                                            let speak_text_w = q.speak_text.clone().or_else(|| Some(audio_word.clone()));
                                            let speak_lang_w = q.speak_lang.clone();
                                            let replay_key = speak_key.clone();
                                            let replay_text = speak_text_w.clone();
                                            let replay_lang = speak_lang_w.clone();
                                            rsx! {
                                                div { class: "space-y-4",
                                                    if let Some(emoji) = picture_emoji.clone() {
                                                        div { class: "flex flex-col items-center gap-1",
                                                            div { class: "w-24 h-24 rounded-3xl bg-amber-50 border-2 border-amber-200 flex items-center justify-center text-6xl eq-pop", "{emoji}" }
                                                        }
                                                    }
                                                    div { class: "flex flex-wrap justify-center gap-2",
                                                        for pos in 0..slot_count {
                                                            {
                                                                let filled = chosen.get(pos).and_then(|&i| tiles.get(i)).cloned();
                                                                let cls = if is_correct_now {
                                                                    "w-14 h-14 sm:w-16 sm:h-16 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] flex items-center justify-center text-3xl font-extrabold text-[#46a302] eq-pop"
                                                                } else if fb_now.is_some() {
                                                                    "w-14 h-14 sm:w-16 sm:h-16 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] flex items-center justify-center text-3xl font-extrabold text-rose-500"
                                                                } else if filled.is_some() {
                                                                    "w-14 h-14 sm:w-16 sm:h-16 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 flex items-center justify-center text-3xl font-extrabold text-slate-800"
                                                                } else {
                                                                    "w-14 h-14 sm:w-16 sm:h-16 rounded-2xl border-2 border-dashed border-slate-300 bg-white flex items-center justify-center text-3xl font-extrabold text-slate-300"
                                                                };
                                                                rsx! {
                                                                    button {
                                                                        key: "slot-{pos}",
                                                                        class: "{cls}",
                                                                        style: if is_correct_now { format!("animation-delay: {}ms", pos * 160) } else { String::new() },
                                                                        onclick: move |_| {
                                                                            if !locked {
                                                                                let mut c = word_build.write();
                                                                                if pos < c.len() {
                                                                                    c.remove(pos);
                                                                                }
                                                                            }
                                                                        },
                                                                        if let Some(letter) = filled { "{letter}" } else { "_" }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    div { class: "flex flex-wrap justify-center gap-2",
                                                        for (idx, tile) in tiles.clone().into_iter().enumerate() {
                                                            {
                                                                let used = chosen.contains(&idx);
                                                                let cls = if used {
                                                                    "w-12 h-12 sm:w-14 sm:h-14 rounded-xl bg-slate-100 border-2 border-slate-200 text-slate-300 flex items-center justify-center text-2xl font-extrabold"
                                                                } else {
                                                                    "w-12 h-12 sm:w-14 sm:h-14 rounded-xl bg-white border-2 border-slate-300 border-b-4 hover:border-[#1cb0f6] active:translate-y-0.5 flex items-center justify-center text-2xl font-extrabold text-slate-800 cursor-pointer"
                                                                };
                                                                rsx! {
                                                                    button {
                                                                        key: "tile-{idx}",
                                                                        class: "{cls}",
                                                                        disabled: used || locked || chosen.len() >= slot_count,
                                                                        onclick: move |_| {
                                                                            if !locked && !used && word_build.read().len() < slot_count {
                                                                                word_build.write().push(idx);
                                                                            }
                                                                        },
                                                                        "{tile}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    div { class: "flex justify-center",
                                                        button {
                                                            class: "px-4 py-2 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 text-white text-xs font-extrabold shadow-sm",
                                                            onclick: move |_| {
                                                                audio::play(replay_key.as_deref(), replay_text.as_deref(), &replay_lang);
                                                            },
                                                            "🔊 再听一遍"
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        QuestionPayload::ReadAloud { target_text, min_score, .. } => {
                                            let transcript = speech_transcript.read().clone();
                                            let recognized_score = transcript
                                                .as_deref()
                                                .map(|t| speech_score(t, &target_text));
                                            let listening_now = *speech_listening.read();
                                            let err_now = speech_error.read().clone();
                                            let fallback_text = target_text.clone();
                                            rsx! {
                                                div { class: "space-y-4",
                                                    div { class: "py-5 px-4 rounded-2xl bg-amber-50 border-2 border-dashed border-amber-300 text-center text-2xl sm:text-3xl font-extrabold text-slate-800", "{target_text}" }
                                                    div { class: "text-center text-xs font-bold text-slate-500", "点“开始跟读”，然后大声读出上面的内容" }
                                                    div { class: "flex flex-wrap justify-center gap-2",
                                                        button {
                                                            class: "px-4 py-2.5 rounded-2xl bg-[#1cb0f6] hover:bg-sky-500 text-white font-extrabold text-sm border-b-4 border-sky-600",
                                                            disabled: listening_now || feedback.read().is_some(),
                                                            onclick: move |_| {
                                                                if *speech_listening.read() {
                                                                    return;
                                                                }
                                                                speech_transcript.set(None);
                                                                speech_error.set(None);
                                                                speech_listening.set(true);
                                                                let lang = mic_lang.clone();
                                                                let mut transcript_sig = speech_transcript;
                                                                let mut error_sig = speech_error;
                                                                let mut listening_sig = speech_listening;
                                                                spawn(async move {
                                                                    match speech::recognize(&lang).await {
                                                                        Ok(text) => transcript_sig.set(Some(text)),
                                                                        Err(err) => error_sig.set(Some(err)),
                                                                    }
                                                                    listening_sig.set(false);
                                                                });
                                                            },
                                                            if listening_now { "🎤 正在听…" } else { "🎤 开始跟读" }
                                                        }
                                                    }
                                                    if let Some(t) = transcript.as_ref() {
                                                        div { class: "p-3 rounded-2xl bg-sky-50 border-2 border-sky-200 text-center space-y-1",
                                                            div { class: "text-xs font-bold text-slate-500", "听到的是" }
                                                            div { class: "text-lg font-extrabold text-slate-800", "“{t}”" }
                                                            if let Some(score) = recognized_score {
                                                                div {
                                                                    class: if score >= min_score { "text-sm font-extrabold text-[#46a302]" } else { "text-sm font-extrabold text-rose-500" },
                                                                    "跟读得分：{score} 分（{min_score} 分过关）"
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if let Some(err) = err_now {
                                                        div { class: "p-3 rounded-2xl bg-amber-50 border-2 border-amber-200 space-y-2 text-center",
                                                            div { class: "text-xs font-extrabold text-amber-800", "{err}" }
                                                            button {
                                                                class: "px-3.5 py-2 rounded-xl bg-white border-2 border-amber-300 text-amber-800 text-xs font-extrabold",
                                                                onclick: move |_| {
                                                                    speech_transcript.set(Some(fallback_text.clone()));
                                                                    speech_error.set(None);
                                                                },
                                                                if speech::allows_fallback(&err) { "我读完了（自评）" } else { "听不清？我读完了" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        QuestionPayload::TraceWrite { hint_emoji, min_score, .. } => rsx! {
                                            div { class: "space-y-2 rounded-2xl bg-amber-50 border-2 border-dashed border-amber-300 p-4 text-center",
                                                div { class: "text-2xl", "{hint_emoji.clone().unwrap_or_default()}" }
                                                div { class: "text-sm font-extrabold text-amber-800", "在下面的米字格里按笔顺描一描" }
                                                div { class: "text-xs font-bold text-amber-600", "描红得分达到 {min_score} 分就过关啦" }
                                            }
                                        },
                                    }
                                }

                                // 语文/拼音题目：汉字描红与笔顺练习
                                if let Some(ch) = trace_target.clone() {
                                    tracing::TracingPanel {
                                        key: "{q.id}",
                                        character: ch,
                                        dom_key: format!("q_{}", q.id),
                                        on_score: move |score: u32| {
                                            if trace_enabled {
                                                trace_score.set(Some(score));
                                            }
                                            if trace_enabled && score >= hanzi::TRACE_PASS_SCORE {
                                                let day = current_day(&today);
                                                let entries = hanzi_entries.read().clone();
                                                let (sr, sw) = entries
                                                    .iter()
                                                    .find(|e| e.c == trace_char_for_cb)
                                                    .map(|e| (e.stage_r, e.stage_w))
                                                    .unwrap_or((1, 1));
                                                let mut hstore = hanzi_store.write();
                                                hstore.record_trace(&trace_char_for_cb, sr, sw, score, &day);
                                                hstore.save();
                                            }
                                        }
                                    }
                                }

                                // 反馈与主按钮
                                if let Some(f) = fb {
                                    div {
                                        class: if f.is_correct { "eq-pop p-4 rounded-2xl bg-[#d7ffb8] border-2 border-[#58cc02] space-y-3" } else { "eq-shake p-4 rounded-2xl bg-[#ffdfe0] border-2 border-[#ff4b4b] space-y-3" },
                                        div { class: "flex items-start gap-3",
                                            div {
                                                class: if f.is_correct { "eq-pulse w-14 h-14 rounded-full bg-[#58cc02] text-white flex items-center justify-center text-3xl shrink-0" } else { "w-14 h-14 rounded-full bg-[#ff4b4b] text-white flex items-center justify-center text-3xl shrink-0" },
                                                if f.is_correct { "🎉" } else { "💪" }
                                            }
                                            div { class: "flex-1 min-w-0",
                                                div { class: "font-extrabold flex items-center gap-2 flex-wrap",
                                                    if f.is_correct { "答对啦！真聪明！" } else { "差一点点，看看讲解，再学一次就记住啦！" }
                                                    if f.is_correct {
                                                        span { class: "eq-float px-2 py-0.5 rounded-lg bg-white/70 text-[#46a302] text-xs font-extrabold", "+{motivation::XP_PER_CORRECT + combo_now.bonus_xp()} XP" }
                                                    }
                                                    if f.is_correct && combo_now.is_hot() {
                                                        span { class: "eq-pop px-2 py-0.5 rounded-lg bg-orange-500/90 text-white text-xs font-extrabold", "🔥 连击 ×{combo_now.current} · 加成 +{combo_now.bonus_xp()} XP" }
                                                    }
                                                }
                                                if f.is_correct {
                                                    div { class: "text-xs mt-1 font-semibold text-[#2f7a00]", "{f.explanation}" }
                                                }
                                            }
                                        }
                                        if !f.is_correct {
                                            div { class: "p-3 rounded-2xl bg-white/80 border border-rose-200 space-y-1.5",
                                                div { class: "text-xs font-extrabold text-rose-500", "📖 题目讲解" }
                                                div { class: "text-sm font-bold text-slate-800 leading-relaxed", "{f.explanation}" }
                                                if let Some(hint) = f.hint.clone() {
                                                    div { class: "text-xs font-semibold text-amber-700", "💡 {hint}" }
                                                }
                                            }
                                        }
                                        div { class: "flex flex-wrap items-center justify-end gap-2",
                                        if !f.is_correct {
                                            if let Some(pq) = f.practice.clone() {
                                                {
                                                    let pq_click = pq.clone();
                                                    rsx! {
                                                        button {
                                                            class: "px-4 py-3 rounded-2xl bg-white border-2 border-[#1cb0f6] text-[#0284c7] font-extrabold text-sm",
                                                            onclick: move |_| {
                                                                let practice = pq_click.clone();
                                                                if let Some(s) = session.write().as_mut() {
                                                                    s.advance(false);
                                                                    s.inject_practice(practice.clone());
                                                                }
                                                                reset_inputs();
                                                                play_question_audio(&practice);
                                                                if let Some(s) = session.read().as_ref() {
                                                                    if let Some(up) = s.upcoming() {
                                                                        prefetch_question_audio(&up.question);
                                                                    }
                                                                }
                                                            },
                                                            "再练一道 →"
                                                        }
                                                    }
                                                }
                                            } else {
                                                span { class: "text-xs font-bold text-slate-500", "本关同类题已做完啦" }
                                            }
                                        }
                                        button {
                                            class: if f.is_correct { "px-5 py-3 rounded-2xl bg-[#58cc02] text-white font-extrabold shrink-0 border-b-4 border-[#46a302]" } else { "px-5 py-3 rounded-2xl bg-[#ff9600] text-white font-extrabold shrink-0 border-b-4 border-[#d67c00]" },
                                            onclick: move |_| {
                                                let was_ok = f.is_correct;
                                                let mut finished = false;
                                                let mut next_question: Option<Question> = None;
                                                if let Some(s) = session.write().as_mut() {
                                                    s.advance(was_ok);
                                                    finished = s.is_finished();
                                                    if let Some(cur) = s.current() {
                                                        next_question = Some(cur.question.clone());
                                                    }
                                                }
                                                reset_inputs();
                                                if finished {
                                                    audio::stop();
                                                    let summary_opt = session.read().as_ref().map(|s| s.summary());
                                                    let review_lesson = session
                                                        .read()
                                                        .as_ref()
                                                        .is_some_and(|s| mistakes::is_review_lesson(&s.lesson));
                                                    let mut stars_now = None;
                                                    let quest_now = *quest_run.read();
                                                    let challenge_now = challenge_run.read().clone();
                                                    if let Some(sum) = summary_opt {
                                                        let st = game::stars_for_accuracy(sum.first_try_accuracy);
                                                        stars_now = Some(st);
                                                        if let Some(qr) = quest_now {
                                                            let played_id = session
                                                                .read()
                                                                .as_ref()
                                                                .map(|s| s.lesson.id.clone())
                                                                .unwrap_or_default();
                                                            let node_id = if qr.is_boss {
                                                                Some(quest::boss_id(
                                                                    qr.subject,
                                                                    quest::segment_of(qr.node_index),
                                                                ))
                                                            } else if !played_id.is_empty() {
                                                                Some(played_id)
                                                            } else {
                                                                None
                                                            };
                                                            if let Some(node_id) = node_id {
                                                                quest_store.write().record_result(
                                                                    qr.subject,
                                                                    &node_id,
                                                                    sum.first_try_accuracy,
                                                                );
                                                                quest_store.read().save();
                                                            }
                                                            let day = current_day(&today);
                                                            let newly = stats.write().record_lesson_complete(&day);
                                                            if let Some(a) = newly.last() {
                                                                new_badge.set(Some(a.title().to_string()));
                                                            }
                                                        } else if let Some(challenge_day) = challenge_now.clone() {
                                                            // 每日挑战只记挑战成绩与连续天数，
                                                            // 不写世界地图/关卡进度与星级（不影响主线解锁）。
                                                            let (total, correct) = session
                                                                .read()
                                                                .as_ref()
                                                                .map(|s| {
                                                                    (
                                                                        s.lesson.questions.len() as u32,
                                                                        s.first_try_correct() as u32,
                                                                    )
                                                                })
                                                                .unwrap_or((0, 0));
                                                            let outcome = {
                                                                let mut record = challenge_store.write();
                                                                let outcome =
                                                                    record.record(&challenge_day, total, correct);
                                                                daily_challenge::save_record(&record);
                                                                outcome
                                                            };
                                                            challenge_result.set(Some(outcome));
                                                        } else if !review_lesson {
                                                            if let Some(s) = session.read().as_ref() {
                                                                let mut store = star_store.write();
                                                                store.record(&s.lesson.id, st);
                                                                store.save(current_bank.id);
                                                            }
                                                            if let Some(s) = session.read().as_ref() {
                                                                let mut p = progress.write();
                                                                p.record_lesson_complete(&s.lesson);
                                                                save_progress(current_bank.id, &p);
                                                            }
                                                            let day = current_day(&today);
                                                            let newly = stats.write().record_lesson_complete(&day);
                                                            if let Some(a) = newly.last() {
                                                                new_badge.set(Some(a.title().to_string()));
                                                            }
                                                        }
                                                    }
                                                    last_stars.set(stars_now);
                                                    run_finished_at.set(game::now_ms());
                                                    view.set(if challenge_now.is_some() {
                                                        View::ChallengeSummary
                                                    } else {
                                                        View::Summary
                                                    });
                                                } else if let Some(nq) = next_question {
                                                    play_question_audio(&nq);
                                                    if let Some(s) = session.read().as_ref() {
                                                        if let Some(up) = s.upcoming() {
                                                            prefetch_question_audio(&up.question);
                                                        }
                                                    }
                                                }
                                            },
                                            if f.is_correct { "下一题" } else { "继续" }
                                        }
                                        }
                                    }
                                } else {
                                    div { class: "flex justify-end",
                                        button {
                                            disabled: !can_check,
                                            class: "px-6 py-3 rounded-2xl bg-[#58cc02] disabled:opacity-50 text-white font-extrabold border-b-4 border-[#46a302]",
                                            onclick: move |_| {
                                                audio::stop();
                                                let answer = match &q.payload {
                                                    QuestionPayload::MultipleChoice { .. }
                                                    | QuestionPayload::ListeningChoice { .. }
                                                    | QuestionPayload::PinyinReading { .. }
                                                    | QuestionPayload::StoryRead { .. }
                                                    | QuestionPayload::PassageReading { .. } => {
                                                        Answer::Choice(selected_choice.read().unwrap_or(0))
                                                    }
                                                    QuestionPayload::ReadAloud { .. } => Answer::ReadAloud {
                                                        transcript: speech_transcript.read().clone().unwrap_or_default(),
                                                    },
                                                    QuestionPayload::PinyinBuild { .. } => Answer::Pinyin {
                                                        initial: pinyin_init.read().clone().unwrap_or_default(),
                                                        medial: pinyin_medial.read().clone(),
                                                        final_vowel: pinyin_final.read().clone().unwrap_or_default(),
                                                        tone: pinyin_tone.read().unwrap_or(1),
                                                    },
                                                    QuestionPayload::WordOrder { .. } => {
                                                        Answer::WordOrder(word_order.read().clone())
                                                    }
                                                    QuestionPayload::WordBuild { tiles, .. } => {
                                                        let chosen = word_build.read().clone();
                                                        Answer::WordBuild(
                                                            chosen
                                                                .iter()
                                                                .filter_map(|&i| tiles.get(i).cloned())
                                                                .collect(),
                                                        )
                                                    }
                                                    QuestionPayload::MathInput { .. }
                                                    | QuestionPayload::NumberLine { .. }
                                                    | QuestionPayload::MakeTen { .. } => {
                                                        Answer::Math(math_choice.read().unwrap_or(0))
                                                    }
                                                    QuestionPayload::ShapeChoice { .. } => {
                                                        Answer::Choice(selected_choice.read().unwrap_or(0))
                                                    }
                                                    QuestionPayload::TraceWrite { .. } => Answer::Trace {
                                                        score: trace_score.read().unwrap_or(0),
                                                    },
                                                };
                                                let checked = session
                                                    .write()
                                                    .as_mut()
                                                    .and_then(|s| s.check_answer(&answer));
                                                if let Some(ok) = checked {
                                                    let reviewing = session
                                                        .read()
                                                        .as_ref()
                                                        .is_some_and(|s| mistakes::is_review_lesson(&s.lesson));
                                                    let combo_bonus = combo.write().on_answer(ok);
                                                    if !ok {
                                                        word_build.set(Vec::new());
                                                    }
                                                    if ok {
                                                        *run_xp.write() += motivation::XP_PER_CORRECT + combo_bonus;
                                                    } else {
                                                        let mut wrong = run_wrong_ids.write();
                                                        if !wrong.iter().any(|id| id == &q.id) {
                                                            wrong.push(q.id.clone());
                                                        }
                                                    }
                                                    let day = current_day(&today);
                                                    if let Some(chars) = q.hanzi.clone() {
                                                        let entries = hanzi_entries.read().clone();
                                                        let mut hstore = hanzi_store.write();
                                                        for ch in chars {
                                                            let (sr, sw) = entries
                                                                .iter()
                                                                .find(|e| e.c == ch)
                                                                .map(|e| (e.stage_r, e.stage_w))
                                                                .unwrap_or((1, 0));
                                                            hstore.record_recognition(&ch, sr, sw, ok, &day);
                                                        }
                                                        hstore.save();
                                                    }
                                                    let mut newly = stats.write().record_answer_with(&day, q_subject, ok);
                                                    if combo_bonus > 0 {
                                                        newly.extend(stats.write().record_combo_bonus(&day, combo_bonus));
                                                    }
                                                    if let Some(a) = newly.last() {
                                                        new_badge.set(Some(a.title().to_string()));
                                                    }
                                                    let mut done_ids = run_done_ids.read().clone();
                                                    if !done_ids.iter().any(|id| id == &q.id) {
                                                        done_ids.push(q.id.clone());
                                                    }
                                                    run_done_ids.set(done_ids.clone());
                                                    let mastery_lesson_id = if q.node_id.is_empty() {
                                                        session
                                                            .read()
                                                            .as_ref()
                                                            .map(|s| s.lesson.id.clone())
                                                            .unwrap_or_default()
                                                    } else {
                                                        q.node_id.clone()
                                                    };
                                                    mastery_store
                                                        .write()
                                                        .record(&mastery_lesson_id, &q.id, ok);
                                                    mastery_store.read().save();
                                                    let practice = if ok || challenge_run.read().is_some() {
                                                        None
                                                    } else {
                                                        let fallback_lesson =
                                                            session.read().as_ref().map(|s| s.lesson.clone());
                                                        fallback_lesson.as_ref().and_then(|lesson| {
                                                            mastery::pick_practice_question(
                                                                &all_courses,
                                                                lesson,
                                                                &q,
                                                                &done_ids,
                                                            )
                                                        })
                                                    };
                                                    let mut mastered = false;
                                                    let mut book_cleared = false;
                                                    {
                                                        let mut book = mistake_book.write();
                                                        if ok {
                                                            if reviewing {
                                                                mastered = book.record_correct(&q.id, &day);
                                                            }
                                                        } else {
                                                            book.record_wrong(&q.id, q_subject, &day);
                                                        }
                                                        book_cleared = mastered && book.entries.is_empty();
                                                        book.save();
                                                    }
                                                    if book_cleared {
                                                        let newly = stats.write().record_mistake_clear(&day);
                                                        if let Some(a) = newly.last() {
                                                            new_badge.set(Some(a.title().to_string()));
                                                        }
                                                    }
                                                    let explanation = if matches!(&q.payload, QuestionPayload::ReadAloud { .. }) {
                                                        let score = speech_transcript
                                                            .read()
                                                            .as_deref()
                                                            .map(|t| speech_score(t, q.speak_text.as_deref().unwrap_or("")))
                                                            .unwrap_or(0);
                                                        format!("{} 跟读得分：{} 分。", q.explanation, score)
                                                    } else if mastered {
                                                        format!("{} 🎉 按遗忘曲线全部过关，移出错题本！", q.explanation)
                                                    } else {
                                                        q.explanation.clone()
                                                    };
                                                    feedback.set(Some(FeedbackState {
                                                        is_correct: ok,
                                                        explanation,
                                                        hint: if ok { None } else { q.mistake_hint.clone() },
                                                        practice,
                                                        is_retry: queued.is_retry,
                                                    }));
                                                    if check_play_after {
                                                        audio::play(
                                                            check_key.as_deref(),
                                                            check_text.as_deref(),
                                                            &check_lang,
                                                        );
                                                    }
                                                }
                                            },
                                            "检查答案"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    View::Book => {
                        rsx! {
                            mistakes::MistakeBookView {
                                rows: book_rows.clone(),
                                on_redo: move |ids: Vec<String>| {
                                    let first = ids.first().cloned().unwrap_or_default();
                                    let day = today.read().clone();
                                    start_review_lesson(
                                        ids,
                                        format!("redo_{first}_{day}"),
                                        "错题重做".to_string(),
                                        "把错题再做一遍，答对后会按遗忘曲线安排下次复习".to_string(),
                                    );
                                },
                                on_redo_due: move |ids: Vec<String>| start_due_review(ids),
                                on_remove: move |id: String| {
                                    mistake_book.write().remove(&id);
                                    mistake_book.read().save();
                                    if mistake_book.read().entries.is_empty() {
                                        let day = current_day(&today);
                                        let newly = stats.write().record_mistake_clear(&day);
                                        if let Some(a) = newly.last() {
                                            new_badge.set(Some(a.title().to_string()));
                                        }
                                    }
                                },
                                on_clear: move |_| {
                                    let had_entries = !mistake_book.read().entries.is_empty();
                                    mistake_book.write().clear();
                                    mistake_book.read().save();
                                    if had_entries {
                                        let day = current_day(&today);
                                        let newly = stats.write().record_mistake_clear(&day);
                                        if let Some(a) = newly.last() {
                                            new_badge.set(Some(a.title().to_string()));
                                        }
                                    }
                                },
                                on_back: move |_| view.set(View::Map),
                            }
                        }
                    }

                    View::Report => {
                        let mut catalog = all_courses.clone();
                        catalog.extend(hanzi_lessons.read().iter().cloned());
                        rsx! {
                            report::ReportView {
                                today: day_key.clone(),
                                stats: stats_snapshot.clone(),
                                mastery: mastery_snapshot.clone(),
                                book: mistake_book.read().clone(),
                                hanzi: hanzi_store.read().clone(),
                                lessons: catalog,
                                on_back: move |_| {
                                    audio::stop();
                                    view.set(View::Map);
                                },
                            }
                        }
                    }

                    View::ChallengeSummary => {
                        let outcome = challenge_result.read().clone();
                        let earned_xp = *run_xp.read();
                        let elapsed = game::format_duration(*run_finished_at.read() - *run_started_at.read());
                        let wrong_ids = run_wrong_ids.read().clone();
                        let wrong_count = wrong_ids.len();
                        match outcome {
                            Some(out) => {
                                let retry_tag = format!("challenge_wrong_{}", out.day);
                                rsx! {
                                div { class: "max-w-md mx-auto text-center bg-white rounded-3xl border-2 border-slate-200 p-7 space-y-5",
                                    div { class: "text-5xl", "⚡" }
                                    h2 { class: "text-2xl font-extrabold text-slate-800", "每日挑战完成！" }
                                    div { class: "flex items-center justify-center gap-2 text-5xl leading-none",
                                        for i in 1..=3u8 {
                                            span {
                                                key: "challenge-star-{i}",
                                                class: if i <= out.stars { "eq-pop text-amber-400" } else { "text-slate-200" },
                                                style: "animation-delay: {(i - 1) * 120}ms",
                                                if i <= out.stars { "★" } else { "☆" }
                                            }
                                        }
                                    }
                                    div { class: "text-sm font-extrabold text-amber-500", "{out.stars} 星评价 · 答对 {out.correct}/{out.total} 题 · 正确率 {out.accuracy}%" }
                                    div { class: "eq-pop rounded-2xl bg-orange-50 border-2 border-orange-200 px-4 py-3 text-xs font-extrabold text-orange-600",
                                        "🔥 连续挑战 {out.streak} 天 · 最长连续 {out.longest_streak} 天"
                                    }
                                    div { class: "grid grid-cols-2 gap-2.5",
                                        div {
                                            class: "p-3 rounded-2xl bg-amber-50 flex flex-col items-center gap-0.5",
                                            span { class: "text-[11px] font-bold text-amber-500", "本场获得" }
                                            span { class: "text-lg font-extrabold text-amber-600", "+{earned_xp} XP" }
                                        }
                                        div {
                                            class: "p-3 rounded-2xl bg-emerald-50 flex flex-col items-center gap-0.5",
                                            span { class: "text-[11px] font-bold text-[#58cc02]", "正确率" }
                                            span { class: "text-lg font-extrabold text-[#46a302]", "{out.accuracy}%" }
                                        }
                                        div {
                                            class: "p-3 rounded-2xl bg-sky-50 flex flex-col items-center gap-0.5",
                                            span { class: "text-[11px] font-bold text-[#1cb0f6]", "用时" }
                                            span { class: "text-lg font-extrabold text-[#0284c7]", "{elapsed}" }
                                        }
                                        div {
                                            class: "p-3 rounded-2xl bg-rose-50 flex flex-col items-center gap-0.5",
                                            span { class: "text-[11px] font-bold text-rose-400", "错题数" }
                                            span { class: "text-lg font-extrabold text-rose-500", "{wrong_count}" }
                                        }
                                    }
                                    div { class: "text-xs font-bold text-slate-400", "挑战的答题已计入 XP、错题本和掌握度；不占用世界地图的解锁进度。" }
                                    div { class: "flex flex-col gap-3",
                                        if !wrong_ids.is_empty() {
                                            {
                                                let ids = wrong_ids.clone();
                                                let tag = retry_tag.clone();
                                                rsx! {
                                                    button {
                                                        class: "w-full py-3.5 rounded-2xl bg-[#1cb0f6] text-white font-extrabold border-b-4 border-sky-600",
                                                        onclick: move |_| {
                                                            start_review_lesson(
                                                                ids.clone(),
                                                                tag.clone(),
                                                                "挑战错题再练".to_string(),
                                                                "把挑战里答错的题再练一遍，答对后会按遗忘曲线安排下次复习".to_string(),
                                                            );
                                                        },
                                                        "复习挑战错题（{wrong_count}）"
                                                    }
                                                }
                                            }
                                        }
                                        button {
                                            class: "w-full py-3.5 rounded-2xl bg-[#58cc02] text-white font-extrabold border-b-4 border-[#46a302]",
                                            onclick: move |_| {
                                                audio::stop();
                                                challenge_run.set(None);
                                                challenge_result.set(None);
                                                view.set(View::Map);
                                            },
                                            "返回首页"
                                        }
                                    }
                                }
                                }
                            }
                            None => rsx! {
                                div { class: "max-w-md mx-auto text-center bg-white rounded-3xl border-2 border-slate-200 p-7 space-y-4",
                                    div { class: "text-5xl", "⚡" }
                                    h2 { class: "text-2xl font-extrabold text-slate-800", "挑战成绩还没记录上" }
                                    button {
                                        class: "w-full py-3 rounded-2xl bg-slate-100 text-slate-700 font-extrabold",
                                        onclick: move |_| {
                                            audio::stop();
                                            challenge_run.set(None);
                                            view.set(View::Map);
                                        },
                                        "返回首页"
                                    }
                                }
                            },
                        }
                    }

                    View::Summary => {
                        let summary = session.read().as_ref().map(|s| s.summary());
                        let next_lesson = cur_progress.next_incomplete(&all_lessons).cloned();
                        let earned_xp = *run_xp.read();
                        let accuracy = summary.as_ref().map(|s| s.first_try_accuracy).unwrap_or(0);
                        let stars_now = (*last_stars.read())
                            .unwrap_or_else(|| game::stars_for_accuracy(accuracy));
                        let wrong_ids = run_wrong_ids.read().clone();
                        let wrong_count = wrong_ids.len();
                        let elapsed = game::format_duration(*run_finished_at.read() - *run_started_at.read());
                        let is_review = session
                            .read()
                            .as_ref()
                            .is_some_and(|s| mistakes::is_review_lesson(&s.lesson));
                        let finished_lesson_id = session
                            .read()
                            .as_ref()
                            .map(|s| s.lesson.id.clone())
                            .unwrap_or_default();
                        let quest_now = *quest_run.read();
                        let quest_passed = accuracy >= quest::PASS_ACCURACY;
                        let quest_total = quest_now
                            .map(|qr| {
                                {
                                    let hanzi = hanzi_lessons.read();
                                    quest::world_lessons_with(&all_courses, qr.subject, &hanzi[..]).len()
                                }
                            })
                            .unwrap_or(0);
                        let next_quest_node = quest_now.and_then(|qr| {
                            let next = qr.node_index + 1;
                            (next < quest_total).then_some(next)
                        });
                        let heading: &str = if let Some(qr) = quest_now {
                            if qr.is_boss {
                                if quest_passed {
                                    if qr.node_index + 1 >= quest_total {
                                        "全地图通关！所有 Boss 都被你击败啦！"
                                    } else {
                                        "👑 击败 Boss！"
                                    }
                                } else {
                                    "Boss 有点强，再来一次！"
                                }
                            } else if quest_passed {
                                "闯关成功！"
                            } else {
                                "差一点点，再来一次！"
                            }
                        } else if is_review {
                            "复习完成！"
                        } else if next_lesson.is_none() {
                            "大满贯！全部关卡已通关！"
                        } else {
                            "太棒啦！闯关成功"
                        };
                        let hero: &str = if let Some(qr) = quest_now {
                            if qr.is_boss && quest_passed {
                                "👑"
                            } else if quest_passed {
                                "🏆"
                            } else {
                                "💪"
                            }
                        } else if is_review {
                            "💪"
                        } else if next_lesson.is_none() {
                            "👑"
                        } else {
                            "🏆"
                        };
                        let quest_note = quest_now.map(|qr| {
                            if qr.is_boss {
                                if quest_passed {
                                    if qr.node_index + 1 >= quest_total {
                                        "太厉害了！最后的 Boss 也被你击败，这张世界地图全部通关！".to_string()
                                    } else {
                                        format!(
                                            "Boss 综合挑战正确率 {accuracy}% ≥{}%，第 {} 段通关，下一段已解锁！",
                                            quest::PASS_ACCURACY,
                                            quest::segment_of(qr.node_index) + 1
                                        )
                                    }
                                } else {
                                    format!(
                                        "Boss 挑战需要正确率 ≥{}% 才算击败，本次 {accuracy}%。调整状态再挑战一次吧！",
                                        quest::PASS_ACCURACY
                                    )
                                }
                            } else if quest_passed {
                                format!(
                                    "正确率 {accuracy}% ≥{}%，闯关成功，下一关已解锁！",
                                    quest::PASS_ACCURACY
                                )
                            } else {
                                format!(
                                    "正确率 {accuracy}% 未达 {}%，差一点点，再挑战一次就能过关！",
                                    quest::PASS_ACCURACY
                                )
                            }
                        });

                        rsx! {
                            div { class: "max-w-md mx-auto text-center bg-white rounded-3xl border-2 border-slate-200 p-7 space-y-5",
                                div { class: "text-5xl", "{hero}" }
                                h2 { class: "text-2xl font-extrabold text-slate-800", "{heading}" }
                                if let Some(notice) = quest_notice.read().clone() {
                                    div { class: "rounded-2xl bg-amber-50 border-2 border-amber-200 px-4 py-3 text-xs font-extrabold text-amber-800", "{notice}" }
                                }
                                if let Some(note) = quest_note {
                                    div {
                                        class: if quest_passed { "eq-pop rounded-2xl bg-amber-50 border-2 border-amber-300 px-4 py-3 text-xs font-extrabold text-amber-800" } else { "rounded-2xl bg-rose-50 border-2 border-rose-200 px-4 py-3 text-xs font-extrabold text-rose-600" },
                                        "{note}"
                                    }
                                }
                                if quest_now.is_none() || quest_passed {
                                    div { class: "flex items-center justify-center gap-2 text-5xl leading-none",
                                        for i in 1..=3u8 {
                                            span {
                                                key: "result-star-{i}",
                                                class: if i <= stars_now { "eq-pop text-amber-400" } else { "text-slate-200" },
                                                style: "animation-delay: {(i - 1) * 120}ms",
                                                if i <= stars_now { "★" } else { "☆" }
                                            }
                                        }
                                    }
                                    div { class: "text-sm font-extrabold text-amber-500", "{stars_now} 星评价 · 正确率 {accuracy}%" }
                                }
                                div { class: "grid grid-cols-2 gap-2.5",
                                    div {
                                        class: "p-3 rounded-2xl bg-amber-50 flex flex-col items-center gap-0.5",
                                        span { class: "text-[11px] font-bold text-amber-500", "本关获得" }
                                        span { class: "text-lg font-extrabold text-amber-600", "+{earned_xp} XP" }
                                    }
                                    div {
                                        class: "p-3 rounded-2xl bg-emerald-50 flex flex-col items-center gap-0.5",
                                        span { class: "text-[11px] font-bold text-[#58cc02]", "正确率" }
                                        span { class: "text-lg font-extrabold text-[#46a302]", "{accuracy}%" }
                                    }
                                    div {
                                        class: "p-3 rounded-2xl bg-sky-50 flex flex-col items-center gap-0.5",
                                        span { class: "text-[11px] font-bold text-[#1cb0f6]", "用时" }
                                        span { class: "text-lg font-extrabold text-[#0284c7]", "{elapsed}" }
                                    }
                                    div {
                                        class: "p-3 rounded-2xl bg-rose-50 flex flex-col items-center gap-0.5",
                                        span { class: "text-[11px] font-bold text-rose-400", "错题数" }
                                        span { class: "text-lg font-extrabold text-rose-500", "{wrong_count}" }
                                    }
                                }
                                div { class: "flex flex-col gap-3",
                                    if !wrong_ids.is_empty() {
                                        {
                                            let ids = wrong_ids.clone();
                                            let tag = format!("fix_{finished_lesson_id}");
                                            rsx! {
                                                button {
                                                    class: "w-full py-3.5 rounded-2xl bg-[#1cb0f6] text-white font-extrabold border-b-4 border-sky-600",
                                                    onclick: move |_| {
                                                        let day = today.read().clone();
                                                        start_review_lesson(
                                                            ids.clone(),
                                                            format!("{tag}_{day}"),
                                                            "错题再练".to_string(),
                                                            "把刚才答错的题再练一遍，答对后会按遗忘曲线安排下次复习".to_string(),
                                                        );
                                                    },
                                                    "复习错题（{wrong_count}）"
                                                }
                                            }
                                        }
                                    }
                                    if let Some(qr) = quest_now {
                                        if quest_passed {
                                            if let Some(next_index) = next_quest_node {
                                                button {
                                                    class: "w-full py-3.5 rounded-2xl bg-[#58cc02] text-white font-extrabold border-b-4 border-[#46a302]",
                                                    onclick: move |_| {
                                                        if !start_quest_node(qr.subject, next_index) {
                                                            quest_notice.set(Some("下一关的题目还没准备好，请稍候再试；如果一直进不去，请刷新页面重试。".to_string()));
                                                        }
                                                    },
                                                    if quest::is_boss(next_index, quest_total) {
                                                        "下一关：👑 Boss 综合挑战 →"
                                                    } else {
                                                        "下一关 →"
                                                    }
                                                }
                                            }
                                        } else {
                                            button {
                                                class: "w-full py-3.5 rounded-2xl bg-[#ff9600] text-white font-extrabold border-b-4 border-[#d67c00]",
                                                onclick: move |_| {
                                                    if !start_quest_node(qr.subject, qr.node_index) {
                                                        quest_notice.set(Some("这一关的题目还没准备好，请稍候再试；如果一直进不去，请刷新页面重试。".to_string()));
                                                    }
                                                },
                                                if qr.is_boss { "再挑战一次 Boss" } else { "再挑战一次" }
                                            }
                                        }
                                        button {
                                            class: "w-full py-3 rounded-2xl bg-slate-100 text-slate-700 font-extrabold",
                                            onclick: move |_| {
                                                audio::stop();
                                                quest_segment.set(Some(quest::segment_of(qr.node_index)));
                                                quest_world.set(Some(qr.subject));
                                                view.set(View::Quest);
                                            },
                                            "返回世界地图"
                                        }
                                    } else {
                                        if let Some(next) = next_lesson {
                                            button {
                                                class: "w-full py-3.5 rounded-2xl bg-[#58cc02] text-white font-extrabold border-b-4 border-[#46a302]",
                                                onclick: move |_| start_lesson(next.clone()),
                                                "下一关：{next.subject.display_name()} · {next.title}"
                                            }
                                        } else if !is_review {
                                            button {
                                                class: "w-full py-3.5 rounded-2xl bg-[#ff9600] text-white font-extrabold border-b-4 border-[#d67c00]",
                                                onclick: move |_| {
                                                    let mut p = progress.write();
                                                    p.reset();
                                                    save_progress(current_bank.id, &p);
                                                    view.set(View::Map);
                                                },
                                                "重置进度，从头再挑战"
                                            }
                                        }
                                        button {
                                            class: "w-full py-3 rounded-2xl bg-slate-100 text-slate-700 font-extrabold",
                                            onclick: move |_| {
                                                audio::stop();
                                                view.set(View::Map);
                                            },
                                            "返回地图"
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

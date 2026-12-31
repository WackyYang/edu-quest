mod audio;

use dioxus::prelude::*;
use edu_quest_core::{
    compose_pinyin, load_lessons_from_json, speech_score, Answer, Lesson, LessonSession,
    MathVisual, Question, QuestionPayload, Subject, UserProgress,
};
use gloo_storage::{LocalStorage, Storage};

mod game;
mod hanzi;
mod mastery;
mod mistakes;
mod motivation;
mod quest;
mod reading;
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

fn load_all_lessons() -> Vec<Lesson> {
    let mut lessons: Vec<Lesson> = BANKS
        .iter()
        .flat_map(|b| load_lessons_from_json(b.json).expect("内置题库 JSON 必须合法"))
        .collect();
    lessons.extend(
        load_lessons_from_json(ENGLISH_PATH_JSON).expect("英语学习路径题库 JSON 必须合法"),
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
    Book,
    Quest,
}

/// 当前正在进行的「世界地图闯关」上下文：结算时据此判定是否通关并解锁下一关。
#[derive(Clone, Copy, PartialEq, Eq)]
struct QuestRun {
    subject: Subject,
    node_index: usize,
    is_boss: bool,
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
    let mut quest_store = use_signal(quest::QuestStore::load);
    let mut quest_run = use_signal(|| Option::<QuestRun>::None);
    let mut quest_world = use_signal(|| Option::<Subject>::None);
    let mut hanzi_store = use_signal(hanzi::HanziStore::load);
    let mut hanzi_stage1 = use_signal(Vec::<hanzi::HanziEntry>::new);
    let mut hanzi_error = use_signal(|| Option::<String>::None);

    use_future(move || async move {
        match hanzi::load_stage(1).await {
            Ok(entries) => hanzi_stage1.set(entries),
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
    let mut pinyin_final = use_signal(|| Option::<String>::None);
    let mut pinyin_tone = use_signal(|| Option::<u8>::None);
    let mut word_order = use_signal(Vec::<usize>::new);
    let mut word_build = use_signal(Vec::<usize>::new);
    let mut math_choice = use_signal(|| Option::<i32>::None);

    let mut reset_inputs = move || {
        selected_choice.set(None);
        pinyin_init.set(None);
        pinyin_final.set(None);
        pinyin_tone.set(None);
        word_order.set(Vec::new());
        word_build.set(Vec::new());
        math_choice.set(None);
        feedback.set(None);
        speech_listening.set(false);
        speech_transcript.set(None);
        speech_error.set(None);
    };

    let mut start_lesson = move |lesson: Lesson| {
        quest_run.set(None);
        let lesson = if mistakes::is_review_lesson(&lesson) {
            lesson
        } else {
            game::shuffle_lesson(&lesson)
        };
        let next_session = LessonSession::new(lesson);
        if let Some(cur) = next_session.current() {
            play_question_audio(&cur.question);
        }
        if let Some(next) = next_session.upcoming() {
            prefetch_question_audio(&next.question);
        }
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

    // 世界地图闯关：普通关直接用对应课本关卡，Boss 关现抽 10 题混合考。
    let mut start_quest_node = move |subject: Subject, node_index: usize| {
        let courses = all_courses_signal.read().clone();
        let is_boss = quest::is_boss(node_index);
        let lesson = if is_boss {
            let segment = quest::segment_of(node_index);
            match quest::build_boss_lesson(subject, segment, &courses, quest::rand_below) {
                Some(lesson) => lesson,
                None => return,
            }
        } else {
            match quest::world_lessons(&courses, subject)
                .get(node_index)
                .cloned()
            {
                Some(lesson) => lesson,
                None => return,
            }
        };
        let mut start = start_lesson;
        start(lesson);
        quest_run.set(Some(QuestRun {
            subject,
            node_index,
            is_boss,
        }));
        view.set(View::Lesson);
    };

    // 汉字森林动态关卡：直接复用现有答题界面，答对/描红会写入 HanziStore。
    let mut start_hanzi_lesson = move |lesson: Lesson| {
        let mut start = start_lesson;
        start(lesson);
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
    let header_streak = stats_snapshot.current_streak(&day_key);
    let header_xp = stats_snapshot.total_xp();
    let hanzi_unit_lessons = {
        let entries = hanzi_stage1.read();
        hanzi::build_unit1_lessons(&entries)
    };

    rsx! {
        style { dangerous_inner_html: CUSTOM_CSS }
        div {
            class: "min-h-screen bg-[#f7f9fc] text-[#3c3c3c] font-sans flex flex-col",
            onpointerdown: move |_| audio::retry_pending(),
            // 顶部状态栏
            header { class: "sticky top-0 z-20 bg-white border-b-2 border-slate-200 px-4 h-16 flex items-center justify-between",
                button {
                    class: "flex items-center gap-2 font-extrabold text-lg text-slate-800 cursor-pointer",
                    onclick: move |_| {
                        audio::stop();
                        view.set(View::Map)
                    },
                    span { class: "w-9 h-9 rounded-xl bg-[#58cc02] text-white flex items-center justify-center border-b-4 border-[#46a302]", "蓁" }
                    span { "蓁宝学堂" }
                }
                div { class: "flex items-center gap-3 text-sm font-extrabold",
                    button {
                        class: "px-2.5 py-1 rounded-xl bg-rose-50 text-rose-500 cursor-pointer",
                        onclick: move |_| view.set(View::Book),
                        "📕 错题本 {mistake_count}"
                    }
                    span { class: "px-2.5 py-1 rounded-xl bg-orange-50 text-[#ff9600]", "🔥 {header_streak}" }
                    span { class: "px-2.5 py-1 rounded-xl bg-amber-50 text-amber-500", "⚡ {header_xp}" }
                    span { class: "px-2.5 py-1 rounded-xl bg-sky-50 text-[#1cb0f6]", "🛡️ {cur_progress.shields}" }
                }
            }

            if let Some(badge) = new_badge.read().clone() {
                div { class: "fixed top-20 left-1/2 -translate-x-1/2 z-30 eq-pop bg-amber-100 border-2 border-amber-300 text-amber-800 rounded-2xl px-5 py-3 shadow-md flex items-center gap-3 font-extrabold",
                    span { "🏅 解锁新成就：{badge}" }
                    button { class: "text-amber-500 font-bold", onclick: move |_| new_badge.set(None), "✕" }
                }
            }

            main { class: "flex-1 w-full max-w-3xl lg:max-w-6xl mx-auto px-4 py-6",
                match *view.read() {
                    View::Map => {
                        let visible: Vec<Lesson> = all_lessons
                            .iter()
                            .filter(|l| filter.read().map_or(true, |f| l.subject == f))
                            .cloned()
                            .collect();
                        let done_count = cur_progress.completed_ids.len();

                        rsx! {
                            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-5 items-start",
                                // 左栏：选择课本 / 学科筛选 / 闯关路线与关卡卡
                                div { class: "space-y-5",
                                // 闯关游戏独立入口：4 张学科世界地图
                                button {
                                    class: "w-full text-left rounded-3xl border-2 border-amber-300 bg-gradient-to-r from-amber-50 via-white to-sky-50 hover:border-amber-400 p-5 flex items-center justify-between gap-4 shadow-sm cursor-pointer",
                                    onclick: move |_| {
                                        quest_world.set(None);
                                        view.set(View::Quest);
                                    },
                                    div { class: "min-w-0 space-y-1.5",
                                        div { class: "flex items-center gap-2 flex-wrap",
                                            span { class: "text-base font-extrabold text-slate-800", "🗺️ 闯关游戏" }
                                            span { class: "px-2 py-0.5 rounded-lg bg-amber-100 text-amber-700 text-[11px] font-extrabold", "4 张世界地图" }
                                        }
                                        div { class: "text-xs font-bold text-slate-500", "拼音岛 · 汉字森林 · 英语城堡 · 数学王国：正确率 ≥80% 通关解锁，每 8 关挑战一位 👑 Boss" }
                                        div { class: "flex flex-wrap gap-1.5 pt-0.5",
                                            for world in quest::WORLDS.iter() {
                                                {
                                                    let prog = quest_store.read().world(world.subject);
                                                    rsx! {
                                                        span {
                                                            key: "{world.name}",
                                                            class: "px-2 py-0.5 rounded-lg bg-white border border-slate-200 text-[11px] font-extrabold text-slate-600",
                                                            "{world.emoji} {world.name} {prog.passed_count()}/24"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    span { class: "w-12 h-12 rounded-2xl bg-amber-400 text-white flex items-center justify-center text-2xl shrink-0 border-b-4 border-amber-500", "👑" }
                                }
                                // 年级 / 学期选择
                                div { class: "bg-white rounded-3xl border-2 border-slate-200 p-4 space-y-3",
                                    div { class: "flex items-center justify-between gap-2",
                                        div { class: "text-sm font-extrabold text-slate-700", "🎒 选择课本" }
                                        span { class: "text-xs font-bold text-slate-400", "每册进度分别保存" }
                                    }
                                    div { class: "space-y-2",
                                        for (gi, pair) in BANKS.chunks(2).enumerate() {
                                            div { key: "grade-{gi}", class: "flex items-center gap-2",
                                                span { class: "w-14 shrink-0 text-center text-xs font-extrabold text-slate-400", "{gi + 1}年级" }
                                                div { class: "grid grid-cols-2 gap-2 flex-1",
                                                    for (offset, b) in pair.iter().enumerate() {
                                                        {
                                                            let idx = gi * 2 + offset;
                                                            let selected = *bank_index.read() == idx;
                                                            let cls = if selected {
                                                                "py-2.5 px-3 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-[#0284c7] font-extrabold flex items-center justify-center gap-1.5 shadow-sm cursor-pointer"
                                                            } else {
                                                                "py-2.5 px-3 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-slate-600 font-extrabold flex items-center justify-center gap-1.5 cursor-pointer"
                                                            };
                                                            let sem = if offset == 0 { "上册" } else { "下册" };
                                                            rsx! {
                                                                button {
                                                                    key: "{b.id}",
                                                                    class: "{cls}",
                                                                    title: "{b.label}",
                                                                    onclick: move |_| switch_bank(idx),
                                                                    span { class: "text-xl", "{b.emoji}" }
                                                                    span { class: "text-sm", "{sem}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // 学科筛选
                                div { class: "flex flex-wrap gap-2",
                                    button {
                                        class: if filter.read().is_none() { "px-4 py-2 rounded-2xl bg-[#1cb0f6] text-white font-bold text-sm" } else { "px-4 py-2 rounded-2xl bg-white border border-slate-200 text-slate-600 font-bold text-sm" },
                                        onclick: move |_| filter.set(None),
                                        "全部学科 ({all_lessons.len()}关)"
                                    }
                                    for subj in [Subject::Pinyin, Subject::Chinese, Subject::English, Subject::Math] {
                                        button {
                                            class: if *filter.read() == Some(subj) { "px-4 py-2 rounded-2xl bg-[#1cb0f6] text-white font-bold text-sm" } else { "px-4 py-2 rounded-2xl bg-white border border-slate-200 text-slate-600 font-bold text-sm" },
                                            onclick: move |_| filter.set(Some(subj)),
                                            "{subj.icon()} {subj.display_name()}"
                                        }
                                    }
                                }

                                // 进度卡片
                                div { class: "bg-white rounded-3xl border-2 border-slate-200 p-5 flex flex-wrap items-center justify-between gap-4",
                                    div {
                                        div { class: "text-xs font-bold text-slate-400", "{current_bank.label} · 闯关路线" }
                                        div { class: "text-xl font-extrabold text-slate-800 mt-1", "已完成 {done_count} / {all_lessons.len()} 个微关卡" }
                                    }
                                    div { class: "flex items-center gap-2",
                                        if done_count > 0 {
                                            button {
                                                class: "px-4 py-2.5 rounded-2xl bg-slate-100 hover:bg-slate-200 text-slate-600 font-bold text-sm",
                                                onclick: move |_| {
                                                    let mut p = progress.write();
                                                    p.reset();
                                                    save_progress(current_bank.id, &p);
                                                },
                                                "重置进度"
                                            }
                                        }
                                        if all_done {
                                            span { class: "px-4 py-2.5 rounded-2xl bg-amber-100 text-amber-800 font-extrabold text-sm", "👑 已全部通关" }
                                        } else if let Some(next) = cur_progress.next_incomplete(&all_lessons).cloned() {
                                            button {
                                                class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold text-sm border-b-4 border-[#46a302]",
                                                onclick: move |_| start_lesson(next.clone()),
                                                "开始：{next.subject.display_name()} →"
                                            }
                                        }
                                    }
                                }

                                // 关卡卡片网格
                                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-4",
                                    for lesson in visible {
                                        {
                                            let is_done = cur_progress.is_completed(&lesson.id);
                                            let best_stars = star_store.read().best(&lesson.id);
                                            let (mastered, total_q) = mastery::lesson_progress(&mastery_snapshot, &lesson);
                                            let mastery_pct = mastery::lesson_percent(&mastery_snapshot, &lesson);
                                            let l_clone = lesson.clone();
                                            rsx! {
                                                button {
                                                    key: "{lesson.id}",
                                                    class: "text-left bg-white rounded-3xl border-2 border-slate-200 hover:border-[#1cb0f6] p-5 transition cursor-pointer flex items-center justify-between gap-3",
                                                    onclick: move |_| start_lesson(l_clone.clone()),
                                                    div {
                                                        div { class: "text-xs font-extrabold text-slate-400", "{lesson.subject.display_name()} · {lesson.questions.len()} 题 · +{lesson.xp} XP" }
                                                        div { class: "text-base font-extrabold text-slate-800 mt-1", "{lesson.title}" }
                                                        div { class: "text-xs text-slate-500 mt-0.5", "{lesson.subtitle}" }
                                                        div { class: "mt-2 space-y-1",
                                                            div { class: "flex items-center justify-between text-[11px] font-extrabold text-emerald-600",
                                                                span { "已掌握 {mastered}/{total_q}" }
                                                                span { "{mastery_pct}%" }
                                                            }
                                                            div { class: "h-1.5 rounded-full bg-slate-100 overflow-hidden",
                                                                div { class: "h-full bg-[#58cc02] rounded-full", style: "width: {mastery_pct}%" }
                                                            }
                                                        }
                                                        if let Some(stars) = best_stars {
                                                            div { class: "flex items-center gap-0.5 mt-1.5 text-base leading-none",
                                                                for i in 1..=3u8 {
                                                                    span { key: "star-{i}", class: if i <= stars { "text-amber-400" } else { "text-slate-300" }, if i <= stars { "★" } else { "☆" } }
                                                                }
                                                                span { class: "ml-1 text-[11px] font-extrabold text-amber-500", "{stars}/3 星" }
                                                            }
                                                        }
                                                    }
                                                    span {
                                                        class: if is_done { "w-12 h-12 rounded-2xl bg-[#ffc800] text-white flex items-center justify-center text-xl font-extrabold shrink-0" } else { "w-12 h-12 rounded-2xl bg-[#58cc02] text-white flex items-center justify-center text-xl font-extrabold shrink-0" },
                                                        if is_done { "⭐" } else { "{lesson.subject.icon()}" }
                                                    }
                                                }
                                            }
                                        }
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
                        if let Some(subject) = *quest_world.read() {
                            if subject == Subject::Chinese {
                                let meta = quest::world_meta(subject);
                                let (recognized, written) = hanzi_store.read().counts(1);
                                let r_pct = ((recognized as u32 * 100) / 1600).min(100);
                                let w_pct = ((written as u32 * 100) / 800).min(100);
                                let header_class = format!(
                                    "rounded-3xl bg-gradient-to-r {} p-6 text-white shadow-sm",
                                    meta.card_class
                                );
                                rsx! {
                                    div { class: "space-y-5",
                                        div { class: "flex items-center justify-between gap-2 flex-wrap",
                                            button {
                                                class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm",
                                                onclick: move |_| quest_world.set(None),
                                                "← 选择世界"
                                            }
                                            button {
                                                class: "px-4 py-2 rounded-2xl bg-slate-100 text-slate-600 font-extrabold text-sm",
                                                onclick: move |_| {
                                                    audio::stop();
                                                    view.set(View::Map);
                                                },
                                                "🏠 返回首页"
                                            }
                                        }
                                        div { class: "{header_class}",
                                            div { class: "flex items-center justify-between gap-3 flex-wrap",
                                                div {
                                                    div { class: "text-xs font-extrabold text-white/85", "🗺️ 世界地图 · 语文 · 义务教育语文课程标准 2022" }
                                                    div { class: "text-3xl font-extrabold", "{meta.emoji} {meta.name}" }
                                                    div { class: "text-sm font-bold text-white/90 mt-1", "第一学段（1–2 年级）：认识 1600 字 · 会写 800 字" }
                                                }
                                                div { class: "text-4xl", "{meta.emoji}" }
                                            }
                                            div { class: "mt-4 space-y-2",
                                                div {
                                                    div { class: "flex items-center justify-between text-xs font-extrabold",
                                                        span { "🌱 已认识 {recognized} / 1600（第一学段）" }
                                                        span { "{r_pct}%" }
                                                    }
                                                    div { class: "mt-1 h-2.5 rounded-full bg-white/30 overflow-hidden",
                                                        div { class: "h-full rounded-full bg-lime-200", style: "width: {r_pct}%" }
                                                    }
                                                }
                                                div {
                                                    div { class: "flex items-center justify-between text-xs font-extrabold",
                                                        span { "✏️ 会写 {written} / 800（第一学段）" }
                                                        span { "{w_pct}%" }
                                                    }
                                                    div { class: "mt-1 h-2.5 rounded-full bg-white/30 overflow-hidden",
                                                        div { class: "h-full rounded-full bg-amber-200", style: "width: {w_pct}%" }
                                                    }
                                                }
                                            }
                                        }
                                        if let Some(err) = hanzi_error.read().clone() {
                                            div { class: "rounded-2xl bg-rose-50 border-2 border-rose-200 p-4 text-sm font-extrabold text-rose-600", "字表加载失败：{err}（请刷新页面重试）" }
                                        } else if hanzi_unit_lessons.is_empty() {
                                            div { class: "rounded-2xl bg-white border-2 border-slate-200 p-6 text-center text-sm font-extrabold text-slate-500", "正在加载 100 字字表…" }
                                        } else {
                                            div { class: "rounded-3xl border-2 border-emerald-200 bg-white p-5 space-y-3",
                                                div { class: "flex items-center justify-between gap-2 flex-wrap",
                                                    div {
                                                        div { class: "text-xs font-extrabold text-emerald-600", "第一学段 · 第 1 单元" }
                                                        div { class: "text-lg font-extrabold text-slate-800", "数字与一画 · 100 字 · 10 关" }
                                                    }
                                                    span { class: "px-3 py-1 rounded-xl bg-emerald-50 text-emerald-700 text-xs font-extrabold", "每关 10 字 · 20 题" }
                                                }
                                                div { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3",
                                                    for (idx, lesson) in hanzi_unit_lessons.iter().enumerate() {
                                                        {
                                                            let chars = hanzi::level_chars(lesson);
                                                            let (rec, wri) = hanzi_store.read().progress_of(&chars);
                                                            let total = chars.len();
                                                            let prev_done = idx == 0 || {
                                                                let prev_chars = hanzi::level_chars(&hanzi_unit_lessons[idx - 1]);
                                                                let (prev_rec, _) = hanzi_store.read().progress_of(&prev_chars);
                                                                prev_rec >= prev_chars.len()
                                                            };
                                                            let passed = total > 0 && rec >= total;
                                                            let card_cls = if passed {
                                                                "text-left rounded-2xl border-2 border-emerald-300 bg-emerald-50 p-4 cursor-pointer"
                                                            } else if prev_done {
                                                                "text-left rounded-2xl border-2 border-slate-200 bg-white hover:border-[#1cb0f6] hover:bg-sky-50 p-4 cursor-pointer"
                                                            } else {
                                                                "text-left rounded-2xl border-2 border-slate-200 bg-slate-50 p-4 opacity-60"
                                                            };
                                                            let lesson_click = lesson.clone();
                                                            let chars_text = chars.join(" ");
                                                            rsx! {
                                                                button {
                                                                    key: "{lesson.id}",
                                                                    class: "{card_cls}",
                                                                    disabled: !prev_done,
                                                                    onclick: move |_| {
                                                                        if prev_done {
                                                                            start_hanzi_lesson(lesson_click.clone());
                                                                        }
                                                                    },
                                                                    div { class: "flex items-start justify-between gap-2",
                                                                        span { class: "w-9 h-9 rounded-xl bg-emerald-100 text-emerald-700 flex items-center justify-center text-sm font-extrabold shrink-0", "{idx + 1}" }
                                                                        span { class: "text-[11px] font-extrabold text-emerald-600", if passed { "⭐ 已完成" } else if prev_done { "▶ 可挑战" } else { "🔒 未解锁" } }
                                                                    }
                                                                    div { class: "text-base font-extrabold text-slate-800 mt-2", "{lesson.title}" }
                                                                    div { class: "text-[11px] font-semibold text-slate-500 mt-0.5 line-clamp-2", "{lesson.subtitle}" }
                                                                    div { class: "mt-2 text-[11px] font-extrabold text-slate-500", "本关 {total} 字 · 认 {rec} · 写 {wri}" }
                                                                    div { class: "mt-2 text-xs font-extrabold text-slate-700", "{chars_text}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            div { class: "rounded-3xl border-2 border-dashed border-slate-200 bg-slate-50 p-5 text-center space-y-1",
                                                div { class: "text-sm font-extrabold text-slate-500", "第一学段第 2–16 单元 · 第二学段 · 第三学段 即将开放" }
                                                div { class: "text-xs font-bold text-slate-400", "目标：第一学段 认识 1600 / 会写 800 · 第二学段 2500 / 1600 · 第三学段 3000 / 2500" }
                                            }
                                        }
                                    }
                                }
                            } else {
                            let meta = quest::world_meta(subject);
                            let prog = quest_store.read().world(subject);
                            let lessons = quest::world_lessons(&all_courses, subject);
                            let passed_count = prog.passed_count();
                            let bosses = prog.defeated_bosses();
                            let all_clear = passed_count >= quest::TOTAL_NODES;
                            let header_class = format!(
                                "rounded-3xl bg-gradient-to-r {} p-6 text-white shadow-sm",
                                meta.card_class
                            );
                            rsx! {
                                div { class: "space-y-5",
                                    div { class: "flex items-center justify-between gap-2 flex-wrap",
                                        button {
                                            class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm",
                                            onclick: move |_| quest_world.set(None),
                                            "← 选择世界"
                                        }
                                        button {
                                            class: "px-4 py-2 rounded-2xl bg-slate-100 text-slate-600 font-extrabold text-sm",
                                            onclick: move |_| {
                                                audio::stop();
                                                view.set(View::Map);
                                            },
                                            "🏠 返回首页"
                                        }
                                    }
                                    div { class: "{header_class}",
                                        div { class: "flex items-center justify-between gap-3 flex-wrap",
                                            div {
                                                div { class: "text-xs font-extrabold text-white/85", "🗺️ 世界地图 · {meta.subject.display_name()}" }
                                                div { class: "text-3xl font-extrabold", "{meta.emoji} {meta.name}" }
                                                div { class: "text-sm font-bold text-white/90 mt-1", "{meta.tagline}" }
                                            }
                                            div { class: "text-right text-xs font-extrabold text-white/95 space-y-1",
                                                div { "⭐ 已通过 {passed_count}/24 关" }
                                                div { "👑 击败 Boss {bosses}/3" }
                                            }
                                        }
                                    }
                                    if all_clear {
                                        div { class: "eq-pop rounded-2xl bg-amber-100 border-2 border-amber-300 text-amber-800 text-sm font-extrabold px-4 py-3 text-center", "🎉 这张世界地图已全部通关，所有 Boss 都被你击败啦！" }
                                    }
                                    for segment in 0..quest::SEGMENTS {
                                        {
                                            let (start, end) = quest::segment_range(segment);
                                            let defeated = prog.boss_defeated(segment);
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
                                                                let boss = quest::is_boss(node_index);
                                                                let passed = prog.is_passed(node_index);
                                                                let unlocked = prog.is_unlocked(node_index);
                                                                let best = prog.best_accuracy(node_index);
                                                                let lesson = lessons.get(node_index).cloned();
                                                                let title = if boss {
                                                                    "Boss 综合挑战".to_string()
                                                                } else {
                                                                    lesson
                                                                        .as_ref()
                                                                        .map(|l| l.title.clone())
                                                                        .unwrap_or_else(|| format!("第 {} 关", node_index + 1))
                                                                };
                                                                let subtitle = if boss {
                                                                    "本段 8 关混合 · 10 题".to_string()
                                                                } else {
                                                                    lesson
                                                                        .as_ref()
                                                                        .map(|l| format!("{} · 10 题", l.subtitle))
                                                                        .unwrap_or_default()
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
                                                                rsx! {
                                                                    button {
                                                                        key: "node-{node_index}",
                                                                        class: "{card_cls}",
                                                                        disabled: !unlocked,
                                                                        onclick: move |_| {
                                                                            if unlocked {
                                                                                start_quest_node(subject, node_index);
                                                                            }
                                                                        },
                                                                        div { class: "flex items-start justify-between gap-2",
                                                                            span { class: "{badge_cls}", if boss { "👑" } else { "{node_index + 1}" } }
                                                                            span {
                                                                                class: "{status_cls}",
                                                                                if passed { "⭐ 已通过" } else if unlocked { "▶ 可挑战" } else { "🔒 未解锁" }
                                                                            }
                                                                        }
                                                                        div { class: if boss { "text-base font-extrabold text-amber-800 mt-2" } else { "text-base font-extrabold text-slate-800 mt-2" }, "{title}" }
                                                                        div { class: "text-[11px] font-semibold text-slate-500 mt-0.5 line-clamp-2", "{subtitle}" }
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
                                                                                span { class: "text-slate-400", if boss { "完成前 7 关解锁" } else { "完成上一关解锁" } }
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
                                }
                            }
                            }
                        } else {
                            rsx! {
                                div { class: "space-y-5",
                                    div { class: "flex items-center justify-between gap-2",
                                        button {
                                            class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm",
                                            onclick: move |_| {
                                                audio::stop();
                                                view.set(View::Map);
                                            },
                                            "← 返回首页"
                                        }
                                        span { class: "text-xs font-bold text-slate-400", "闯关进度与课本模式分开保存" }
                                    }
                                    div { class: "rounded-3xl border-2 border-amber-200 bg-gradient-to-r from-amber-50 via-white to-sky-50 p-6 space-y-2",
                                        h1 { class: "text-2xl font-extrabold text-slate-800", "🗺️ 闯关游戏 · 世界地图" }
                                        p { class: "text-sm font-bold text-slate-500 leading-relaxed", "4 张地图各 24 关：正确率 ≥80% 才能通关并解锁下一关；每 8 关的最后一位是 👑 Boss 综合挑战（从本段 8 关各抽 1–2 题共 10 题），正确率 ≥80% 击败 Boss 才能进入下一段。" }
                                    }
                                    div { class: "grid grid-cols-1 sm:grid-cols-2 gap-4",
                                        for world in quest::WORLDS.iter() {
                                            {
                                                let world_subject = world.subject;
                                                let prog = quest_store.read().world(world_subject);
                                                let passed = prog.passed_count();
                                                let bosses = prog.defeated_bosses();
                                                let next = prog.next_node();
                                                let complete = passed >= quest::TOTAL_NODES;
                                                let header_cls = format!(
                                                    "bg-gradient-to-r {} p-5 text-white relative overflow-hidden",
                                                    world.card_class
                                                );
                                                let pct = passed * 100 / quest::TOTAL_NODES;
                                                let next_label = match next {
                                                    Some(n) if quest::is_boss(n) => format!("下一关：第 {} 关 · 👑 Boss 综合挑战", n + 1),
                                                    Some(n) => format!("下一关：第 {} 关", n + 1),
                                                    None => String::new(),
                                                };
                                                let next_hint = match next {
                                                    Some(n) if quest::is_boss(n) => format!("挑战第 {} 关 · 👑 Boss →", n + 1),
                                                    Some(n) => format!("挑战第 {} 关 →", n + 1),
                                                    None => "重新挑战 →".to_string(),
                                                };
                                                rsx! {
                                                    div { key: "{world.name}", class: "rounded-3xl border-2 border-slate-200 bg-white overflow-hidden shadow-sm flex flex-col",
                                                        div { class: "{header_cls}",
                                                            div { class: "flex items-center justify-between gap-3",
                                                                div {
                                                                    div { class: "text-2xl font-extrabold drop-shadow-sm", "{world.name}" }
                                                                    div { class: "text-xs font-bold text-white/90 mt-0.5", "{world.subject.display_name()} · {world.tagline}" }
                                                                }
                                                                div { class: "text-4xl", "{world.emoji}" }
                                                            }
                                                        }
                                                        div { class: "p-5 space-y-3 flex-1 flex flex-col",
                                                            div { class: "flex items-center justify-between text-xs font-extrabold",
                                                                span { class: "text-slate-500", "⭐ 已通过 {passed}/24 关" }
                                                                span { class: "text-amber-500", "👑 击败 Boss {bosses}/3" }
                                                            }
                                                            div { class: "h-2.5 rounded-full bg-slate-100 overflow-hidden",
                                                                div { class: "h-full rounded-full bg-gradient-to-r from-amber-400 to-[#58cc02]", style: "width: {pct}%" }
                                                            }
                                                            div { class: "text-xs font-bold text-slate-500 min-h-[1rem]",
                                                                if complete { "🎉 这张地图已全部通关！" } else { "{next_label}" }
                                                            }
                                                            button {
                                                                class: "mt-auto w-full py-3 rounded-2xl bg-[#58cc02] text-white font-extrabold border-b-4 border-[#46a302]",
                                                                onclick: move |_| quest_world.set(Some(world_subject)),
                                                                "{next_hint}"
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
                            QuestionPayload::PinyinBuild { .. } => {
                                pinyin_init.read().is_some()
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
                            QuestionPayload::ReadAloud { .. } => speech_transcript.read().is_some(),
                            QuestionPayload::PinyinReading { .. } => selected_choice.read().is_some(),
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
                                                quest_world.set(Some(qr.subject));
                                                view.set(View::Quest);
                                            } else {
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
                                div { class: "bg-white rounded-3xl border-2 border-slate-200 p-6 space-y-4",
                                    div { class: "flex items-center justify-between gap-2",
                                        span { class: "text-xs font-extrabold px-3 py-1 rounded-xl bg-sky-50 text-[#0284c7]",
                                            "{sess.lesson.subject.icon()} {sess.lesson.subject.display_name()} · {sess.lesson.title}"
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
                                        QuestionPayload::MultipleChoice { options, correct_index, hint_visual, option_icons, sight_word, flash_ms, .. } => rsx! {
                                            div { class: "space-y-4",
                                                if let Some(visual) = hint_visual.as_ref() {
                                                    {render_math_visual(visual)}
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
                                        QuestionPayload::PinyinBuild { initials, finals, tones, .. } => {
                                            let preview = compose_pinyin(
                                                pinyin_init.read().as_deref(),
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
                                    }
                                }

                                // 语文/拼音题目：汉字描红与笔顺练习
                                if let Some(ch) = trace_target.clone() {
                                    tracing::TracingPanel {
                                        key: "{q.id}",
                                        character: ch,
                                        dom_key: format!("q_{}", q.id),
                                        on_score: move |score: u32| {
                                            if trace_enabled && score >= hanzi::TRACE_PASS_SCORE {
                                                let day = current_day(&today);
                                                let entries = hanzi_stage1.read().clone();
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
                                                    if let Some(sum) = summary_opt {
                                                        let st = game::stars_for_accuracy(sum.first_try_accuracy);
                                                        stars_now = Some(st);
                                                        if let Some(qr) = quest_now {
                                                            quest_store.write().record_result(
                                                                qr.subject,
                                                                qr.node_index,
                                                                sum.first_try_accuracy,
                                                            );
                                                            quest_store.read().save();
                                                            let day = current_day(&today);
                                                            let newly = stats.write().record_lesson_complete(&day);
                                                            if let Some(a) = newly.last() {
                                                                new_badge.set(Some(a.title().to_string()));
                                                            }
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
                                                    view.set(View::Summary);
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
                                                    | QuestionPayload::PinyinReading { .. } => {
                                                        Answer::Choice(selected_choice.read().unwrap_or(0))
                                                    }
                                                    QuestionPayload::ReadAloud { .. } => Answer::ReadAloud {
                                                        transcript: speech_transcript.read().clone().unwrap_or_default(),
                                                    },
                                                    QuestionPayload::PinyinBuild { .. } => Answer::Pinyin {
                                                        initial: pinyin_init.read().clone().unwrap_or_default(),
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
                                                    QuestionPayload::MathInput { .. } => {
                                                        Answer::Math(math_choice.read().unwrap_or(0))
                                                    }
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
                                                        let entries = hanzi_stage1.read().clone();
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
                                                    let mut newly = stats.write().record_answer(&day, ok);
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
                                                    let practice = if ok {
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
                        let next_quest_node = quest_now.and_then(|qr| {
                            let next = qr.node_index + 1;
                            (next < quest::TOTAL_NODES).then_some(next)
                        });
                        let heading: &str = if let Some(qr) = quest_now {
                            if qr.is_boss {
                                if quest_passed {
                                    if qr.node_index + 1 >= quest::TOTAL_NODES {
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
                                    if qr.node_index + 1 >= quest::TOTAL_NODES {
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
                                                    onclick: move |_| start_quest_node(qr.subject, next_index),
                                                    if quest::is_boss(next_index) {
                                                        "下一关：👑 Boss 综合挑战 →"
                                                    } else {
                                                        "下一关 →"
                                                    }
                                                }
                                            }
                                        } else {
                                            button {
                                                class: "w-full py-3.5 rounded-2xl bg-[#ff9600] text-white font-extrabold border-b-4 border-[#d67c00]",
                                                onclick: move |_| start_quest_node(qr.subject, qr.node_index),
                                                if qr.is_boss { "再挑战一次 Boss" } else { "再挑战一次" }
                                            }
                                        }
                                        button {
                                            class: "w-full py-3 rounded-2xl bg-slate-100 text-slate-700 font-extrabold",
                                            onclick: move |_| {
                                                audio::stop();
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

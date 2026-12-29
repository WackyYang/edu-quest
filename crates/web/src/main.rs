use dioxus::prelude::*;
use edu_quest_core::{
    compose_pinyin, load_lessons_from_json, Answer, Lesson, LessonSession, QuestionPayload,
    Subject, UserProgress,
};
use gloo_storage::{LocalStorage, Storage};

mod mistakes;
mod tracing;

const PROGRESS_KEY: &str = "starsprout_rust_progress_v1";
const CURRICULUM_JSON: &str = include_str!("../../../assets/curriculum/g1_s1.json");

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Map,
    Lesson,
    Summary,
    Book,
}

#[derive(Clone)]
struct FeedbackState {
    is_correct: bool,
    explanation: String,
    is_retry: bool,
}

fn load_progress() -> UserProgress {
    LocalStorage::get(PROGRESS_KEY).unwrap_or_default()
}

fn save_progress(progress: &UserProgress) {
    let _ = LocalStorage::set(PROGRESS_KEY, progress);
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let lessons = use_signal(|| {
        load_lessons_from_json(CURRICULUM_JSON).expect("内置 g1_s1.json 必须合法")
    });
    let mut progress = use_signal(load_progress);
    let mut filter = use_signal(|| Option::<Subject>::None);
    let mut view = use_signal(|| View::Map);
    let mut session = use_signal(|| Option::<LessonSession>::None);
    let mut feedback = use_signal(|| Option::<FeedbackState>::None);
    let mut show_phonetic = use_signal(|| false);
    let mut mistake_book = use_signal(mistakes::MistakeBook::load);
    let mut today = use_signal(String::new);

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
    let mut math_choice = use_signal(|| Option::<i32>::None);

    let mut reset_inputs = move || {
        selected_choice.set(None);
        pinyin_init.set(None);
        pinyin_final.set(None);
        pinyin_tone.set(None);
        word_order.set(Vec::new());
        math_choice.set(None);
        feedback.set(None);
        show_phonetic.set(false);
    };

    let mut start_lesson = move |lesson: Lesson| {
        session.set(Some(LessonSession::new(lesson)));
        reset_inputs();
        view.set(View::Lesson);
    };

    // 用错题拼一条复习关，复用 LessonSession 的答题流程
    let start_review_lesson = move |ids: Vec<String>, tag: String, title: String, subtitle: String| {
        let entries: Vec<mistakes::MistakeEntry> = {
            let book = mistake_book.read();
            ids.iter()
                .filter_map(|id| book.entries.iter().find(|e| &e.question_id == id).cloned())
                .collect()
        };
        let current_lessons = lessons.read().clone();
        let mut start = start_lesson;
        if let Some(lesson) =
            mistakes::build_review_lesson(&current_lessons, &entries, &tag, &title, &subtitle, 10)
        {
            start(lesson);
        }
    };
    let start_due_review = move |ids: Vec<String>| {
        let day = today.read().clone();
        start_review_lesson(
            ids,
            format!("daily_{day}"),
            "每日复习关".to_string(),
            "把今天到期的错题再练一遍，连续答对 2 次就掌握啦".to_string(),
        );
    };

    let cur_progress = progress.read().clone();
    let all_lessons = lessons.read().clone();
    let all_done = cur_progress.all_completed(&all_lessons);
    let book_rows = mistakes::book_rows(
        &all_lessons,
        &mistake_book.read().entries,
        today.read().as_str(),
    );
    let mistake_count = mistake_book.read().entries.len();

    rsx! {
        div { class: "min-h-screen bg-[#f7f9fc] text-[#3c3c3c] font-sans flex flex-col",
            // 顶部状态栏
            header { class: "sticky top-0 z-20 bg-white border-b-2 border-slate-200 px-4 h-16 flex items-center justify-between",
                button {
                    class: "flex items-center gap-2 font-extrabold text-lg text-slate-800 cursor-pointer",
                    onclick: move |_| view.set(View::Map),
                    span { class: "w-9 h-9 rounded-xl bg-[#58cc02] text-white flex items-center justify-center border-b-4 border-[#46a302]", "芽" }
                    span { "星芽学堂 · Rust/Wasm" }
                }
                div { class: "flex items-center gap-3 text-sm font-extrabold",
                    button {
                        class: "px-2.5 py-1 rounded-xl bg-rose-50 text-rose-500 cursor-pointer",
                        onclick: move |_| view.set(View::Book),
                        "📕 错题本 {mistake_count}"
                    }
                    span { class: "px-2.5 py-1 rounded-xl bg-orange-50 text-[#ff9600]", "🔥 {cur_progress.streak}" }
                    span { class: "px-2.5 py-1 rounded-xl bg-amber-50 text-amber-500", "⚡ {cur_progress.xp}" }
                    span { class: "px-2.5 py-1 rounded-xl bg-sky-50 text-[#1cb0f6]", "🛡️ {cur_progress.shields}" }
                }
            }

            main { class: "flex-1 w-full max-w-3xl mx-auto px-4 py-6",
                match *view.read() {
                    View::Map => {
                        let visible: Vec<Lesson> = all_lessons
                            .iter()
                            .filter(|l| filter.read().map_or(true, |f| l.subject == f))
                            .cloned()
                            .collect();
                        let done_count = cur_progress.completed_ids.len();

                        rsx! {
                            div { class: "space-y-5",
                                // 每日复习关入口（有待复习错题时优先展示）
                                mistakes::ReviewHomeCard {
                                    rows: book_rows.clone(),
                                    today_ready: !today.read().is_empty(),
                                    on_start: move |ids: Vec<String>| start_due_review(ids),
                                    on_open_book: move |_| view.set(View::Book),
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
                                        div { class: "text-xs font-bold text-slate-400", "一年级上册 · 闯关路线" }
                                        div { class: "text-xl font-extrabold text-slate-800 mt-1", "已完成 {done_count} / {all_lessons.len()} 个微关卡" }
                                    }
                                    div { class: "flex items-center gap-2",
                                        if done_count > 0 {
                                            button {
                                                class: "px-4 py-2.5 rounded-2xl bg-slate-100 hover:bg-slate-200 text-slate-600 font-bold text-sm",
                                                onclick: move |_| {
                                                    let mut p = progress.write();
                                                    p.reset();
                                                    save_progress(&p);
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
                        let q_subject = all_lessons
                            .iter()
                            .find_map(|l| {
                                l.questions
                                    .iter()
                                    .any(|qq| qq.id == q.id)
                                    .then_some(l.subject)
                            })
                            .unwrap_or(sess.lesson.subject);
                        let pct = sess.progress_percent().max(8);
                        let fb = feedback.read().clone();

                        // 判断是否可以提交
                        let can_check = match &q.payload {
                            QuestionPayload::MultipleChoice { .. } => selected_choice.read().is_some(),
                            QuestionPayload::PinyinBuild { .. } => {
                                pinyin_init.read().is_some()
                                    && pinyin_final.read().is_some()
                                    && pinyin_tone.read().is_some()
                            }
                            QuestionPayload::WordOrder { tokens, .. } => {
                                word_order.read().len() == tokens.len()
                            }
                            QuestionPayload::MathInput { .. } => math_choice.read().is_some(),
                        };

                        rsx! {
                            div { class: "max-w-2xl mx-auto space-y-5",
                                // 进度条
                                div { class: "flex items-center gap-3",
                                    button {
                                        class: "w-10 h-10 rounded-full hover:bg-slate-200 font-bold text-slate-500",
                                        onclick: move |_| view.set(View::Map),
                                        "✕"
                                    }
                                    div { class: "flex-1 h-4 bg-slate-200 rounded-full overflow-hidden",
                                        div {
                                            class: "h-full bg-[#58cc02] transition-all",
                                            style: "width: {pct}%",
                                        }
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

                                    // 发音提示条（可接入预生成 audio_key 文件）
                                    if let Some(phonetic) = q.phonetic.clone() {
                                        div { class: "flex flex-wrap items-center gap-2",
                                            button {
                                                class: "px-3 py-1.5 rounded-xl bg-sky-50 hover:bg-sky-100 border border-sky-200 text-[#0284c7] text-xs font-extrabold",
                                                onclick: move |_| show_phonetic.toggle(),
                                                if *show_phonetic.read() { "🔊 隐藏发音提示" } else { "🔊 显示发音提示" }
                                            }
                                            if *show_phonetic.read() {
                                                span { class: "px-3 py-1.5 rounded-xl bg-amber-50 border border-amber-200 text-amber-800 text-xs font-extrabold", "{phonetic}" }
                                            }
                                        }
                                    }

                                    // 动态题型渲染
                                    match q.payload.clone() {
                                        QuestionPayload::MultipleChoice { options, .. } => rsx! {
                                            div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                                                for (idx, opt) in options.into_iter().enumerate() {
                                                    button {
                                                        key: "{idx}",
                                                        class: if *selected_choice.read() == Some(idx) {
                                                            "p-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold text-lg"
                                                        } else {
                                                            "p-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold text-lg"
                                                        },
                                                        onclick: move |_| {
                                                            if feedback.read().is_none() {
                                                                selected_choice.set(Some(idx));
                                                            }
                                                        },
                                                        "{idx + 1}. {opt}"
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
                                        QuestionPayload::MathInput { choices, .. } => rsx! {
                                            div { class: "grid grid-cols-2 sm:grid-cols-4 gap-3",
                                                for num in choices {
                                                    button {
                                                        key: "num-{num}",
                                                        class: if *math_choice.read() == Some(num) {
                                                            "py-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold text-2xl"
                                                        } else {
                                                            "py-4 rounded-2xl border-2 border-slate-200 bg-white font-extrabold text-2xl"
                                                        },
                                                        onclick: move |_| {
                                                            if feedback.read().is_none() {
                                                                math_choice.set(Some(num));
                                                            }
                                                        },
                                                        "{num}"
                                                    }
                                                }
                                            }
                                        },
                                    }
                                }

                                // 语文/拼音题目：汉字描红与笔顺练习
                                if let Some(ch) = tracing::target_char(q_subject, &q) {
                                    tracing::TracingPanel { key: "{q.id}", character: ch, dom_key: format!("q_{}", q.id) }
                                }

                                // 反馈与主按钮
                                if let Some(f) = fb {
                                    div {
                                        class: if f.is_correct { "p-4 rounded-2xl bg-[#d7ffb8] border-2 border-[#58cc02] flex items-center justify-between gap-3" } else { "p-4 rounded-2xl bg-[#ffdfe0] border-2 border-[#ff4b4b] flex items-center justify-between gap-3" },
                                        div {
                                            div { class: "font-extrabold",
                                                if f.is_correct { "答对啦！真聪明！" } else { "差一点点，已加入本关末尾再练一次！" }
                                            }
                                            div { class: "text-xs mt-1", "{f.explanation}" }
                                        }
                                        button {
                                            class: "px-5 py-3 rounded-2xl bg-[#58cc02] text-white font-extrabold shrink-0",
                                            onclick: move |_| {
                                                let was_ok = f.is_correct;
                                                let mut finished = false;
                                                if let Some(s) = session.write().as_mut() {
                                                    s.advance(was_ok);
                                                    finished = s.is_finished();
                                                }
                                                reset_inputs();
                                                if finished {
                                                    if let Some(s) = session.read().as_ref() {
                                                        if !mistakes::is_review_lesson(&s.lesson) {
                                                            let mut p = progress.write();
                                                            p.record_lesson_complete(&s.lesson);
                                                            save_progress(&p);
                                                        }
                                                    }
                                                    view.set(View::Summary);
                                                }
                                            },
                                            if f.is_correct { "下一题" } else { "继续" }
                                        }
                                    }
                                } else {
                                    div { class: "flex justify-end",
                                        button {
                                            disabled: !can_check,
                                            class: "px-6 py-3 rounded-2xl bg-[#58cc02] disabled:opacity-50 text-white font-extrabold border-b-4 border-[#46a302]",
                                            onclick: move |_| {
                                                let answer = match &q.payload {
                                                    QuestionPayload::MultipleChoice { .. } => {
                                                        Answer::Choice(selected_choice.read().unwrap_or(0))
                                                    }
                                                    QuestionPayload::PinyinBuild { .. } => Answer::Pinyin {
                                                        initial: pinyin_init.read().clone().unwrap_or_default(),
                                                        final_vowel: pinyin_final.read().clone().unwrap_or_default(),
                                                        tone: pinyin_tone.read().unwrap_or(1),
                                                    },
                                                    QuestionPayload::WordOrder { .. } => {
                                                        Answer::WordOrder(word_order.read().clone())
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
                                                    let day = today.read().clone();
                                                    let mut mastered = false;
                                                    {
                                                        let mut book = mistake_book.write();
                                                        if ok {
                                                            if reviewing {
                                                                mastered = book.record_correct(&q.id, &day);
                                                            }
                                                        } else {
                                                            book.record_wrong(&q.id, q_subject, &day);
                                                        }
                                                        book.save();
                                                    }
                                                    let explanation = if mastered {
                                                        format!("{} 🎉 已连续答对 2 次，移出错题本！", q.explanation)
                                                    } else {
                                                        q.explanation.clone()
                                                    };
                                                    feedback.set(Some(FeedbackState {
                                                        is_correct: ok,
                                                        explanation,
                                                        is_retry: queued.is_retry,
                                                    }));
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
                                        "把错题再做一遍，连续答对 2 次就掌握啦".to_string(),
                                    );
                                },
                                on_redo_due: move |ids: Vec<String>| start_due_review(ids),
                                on_remove: move |id: String| {
                                    mistake_book.write().remove(&id);
                                    mistake_book.read().save();
                                },
                                on_clear: move |_| {
                                    mistake_book.write().clear();
                                    mistake_book.read().save();
                                },
                                on_back: move |_| view.set(View::Map),
                            }
                        }
                    }

                    View::Summary => {
                        let summary = session.read().as_ref().map(|s| s.summary());
                        let next_lesson = cur_progress.next_incomplete(&all_lessons).cloned();

                        rsx! {
                            div { class: "max-w-md mx-auto text-center bg-white rounded-3xl border-2 border-slate-200 p-7 space-y-5",
                                div { class: "text-5xl", if next_lesson.is_none() { "👑" } else { "🏆" } }
                                h2 { class: "text-2xl font-extrabold text-slate-800",
                                    if next_lesson.is_none() { "大满贯！全部关卡已通关！" } else { "太棒啦！闯关成功" }
                                }
                                if let Some(sum) = summary {
                                    div { class: "grid grid-cols-3 gap-2",
                                        div { class: "p-3 rounded-2xl bg-amber-50 font-extrabold text-amber-600", "+{sum.xp_earned} XP" }
                                        div { class: "p-3 rounded-2xl bg-emerald-50 font-extrabold text-[#58cc02]", "{sum.first_try_accuracy}%" }
                                        div { class: "p-3 rounded-2xl bg-orange-50 font-extrabold text-[#ff9600]", "攻克 {sum.mistakes_conquered}" }
                                    }
                                }
                                div { class: "flex flex-col gap-3",
                                    if let Some(next) = next_lesson {
                                        button {
                                            class: "w-full py-3.5 rounded-2xl bg-[#58cc02] text-white font-extrabold border-b-4 border-[#46a302]",
                                            onclick: move |_| start_lesson(next.clone()),
                                            "继续下一关：{next.subject.display_name()} · {next.title}"
                                        }
                                    } else {
                                        button {
                                            class: "w-full py-3.5 rounded-2xl bg-[#ff9600] text-white font-extrabold border-b-4 border-[#d67c00]",
                                            onclick: move |_| {
                                                let mut p = progress.write();
                                                p.reset();
                                                save_progress(&p);
                                                view.set(View::Map);
                                            },
                                            "重置进度，从头再挑战"
                                        }
                                    }
                                    button {
                                        class: "w-full py-3 rounded-2xl bg-slate-100 text-slate-700 font-extrabold",
                                        onclick: move |_| view.set(View::Map),
                                        "返回学习地图"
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

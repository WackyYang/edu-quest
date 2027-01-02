use dioxus::prelude::*;
use edu_quest_core::{PassageLine, ReadingPassage, ReadingQuestion};

use crate::audio;

/// 把一句话的汉字和拼音拆成逐字对齐的 (汉字, 拼音) 小组。
/// 标点附着在它前一个汉字上，不单独占拼音音节。
/// 部分注音短文里用 `-` 表示这个字不显示拼音（留下空位，自己读）。
fn line_pairs(line: &PassageLine) -> Vec<(String, String)> {
    let tokens: Vec<&str> = line.pinyin.split_whitespace().collect();
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut token_idx = 0usize;
    for ch in line.hanzi.chars() {
        let is_punct = matches!(
            ch,
            '，' | '。' | '！' | '？' | '、' | '；' | '：' | '“' | '”' | '‘' | '’' | '（' | '）'
                | ',' | '.' | '!' | '?' | ' ' | '…'
        );
        if is_punct {
            if let Some(last) = pairs.last_mut() {
                last.0.push(ch);
            } else {
                pairs.push((ch.to_string(), String::new()));
            }
        } else if let Some(token) = tokens.get(token_idx) {
            let pinyin = if *token == "-" { String::new() } else { (*token).to_string() };
            pairs.push((ch.to_string(), pinyin));
            token_idx += 1;
        } else {
            pairs.push((ch.to_string(), String::new()));
        }
    }
    pairs
}

/// 注音短文阅读：汉字在上、拼音在下的逐句短文（点句听读），读完后作答读后问题。
#[component]
pub fn PinyinReadingView(
    passages: Vec<ReadingPassage>,
    question: ReadingQuestion,
    selected: Option<usize>,
    answered: bool,
    on_select: EventHandler<usize>,
) -> Element {
    let correct_index = question.correct_index;
    rsx! {
        div { class: "space-y-5",
            for (pi, passage) in passages.iter().enumerate() {
                {
                    let title = passage.title.clone();
                    let passage_audio = passage.audio_key.clone();
                    let passage_text = passage
                        .lines
                        .iter()
                        .map(|line| line.hanzi.as_str())
                        .collect::<Vec<_>>()
                        .join("");
                    let has_hidden = passage
                        .lines
                        .iter()
                        .any(|line| line.pinyin.split_whitespace().any(|t| t == "-"));
                    rsx! {
                        div { key: "passage-{pi}", class: "rounded-3xl border-2 border-sky-200 bg-gradient-to-b from-sky-50/70 to-white p-4 space-y-3",
                            div { class: "flex items-center justify-between gap-2",
                                div { class: "text-sm font-extrabold text-[#0284c7]",
                                    if title.trim().is_empty() {
                                        "📖 第 {pi + 1} 篇"
                                    } else {
                                        "📖 {title}"
                                    }
                                }
                                button {
                                    class: "px-3 py-1.5 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 active:translate-y-0.5 text-white text-xs font-extrabold shadow-sm",
                                    onclick: move |_| {
                                        audio::play(passage_audio.as_deref(), Some(passage_text.as_str()), "zh-CN");
                                    },
                                    "🔊 听整篇"
                                }
                            }
                            div { class: "space-y-2",
                                for (li, line) in passage.lines.iter().enumerate() {
                                    {
                                        let pairs = line_pairs(line);
                                        let line_audio = line.audio_key.clone();
                                        let line_text = line.hanzi.clone();
                                        rsx! {
                                            button {
                                                key: "line-{pi}-{li}",
                                                class: "w-full text-left px-3 py-2.5 rounded-2xl border-2 border-slate-200 bg-white hover:border-[#1cb0f6] hover:bg-sky-50 transition",
                                                title: "点一下听这一句",
                                                onclick: move |_| {
                                                    audio::play(line_audio.as_deref(), Some(line_text.as_str()), "zh-CN");
                                                },
                                                div { class: "flex flex-wrap items-end gap-x-1.5 gap-y-1",
                                                    for (ci, (hanzi, pinyin)) in pairs.into_iter().enumerate() {
                                                        {
                                                            let shown_pinyin = if pinyin.is_empty() { "\u{00a0}".to_string() } else { pinyin };
                                                            rsx! {
                                                                div { key: "pair-{ci}", class: "flex flex-col items-center",
                                                                    span { class: "text-[11px] sm:text-xs font-bold text-[#0284c7] leading-none", "{shown_pinyin}" }
                                                                    span { class: "text-xl sm:text-2xl font-extrabold text-slate-800 leading-tight", "{hanzi}" }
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
                            if has_hidden {
                                div { class: "text-[11px] font-bold text-amber-500", "✨ 有的字没有拼音，先自己读一读，再点句子听一听" }
                            } else {
                                div { class: "text-[11px] font-bold text-slate-400", "👆 点句子可以听老师读一遍" }
                            }
                        }
                    }
                }
            }

            div { class: "rounded-2xl bg-amber-50 border-2 border-amber-200 p-4 space-y-3",
                div { class: "flex items-center gap-2 text-xs font-extrabold text-amber-700",
                    span { class: "px-2.5 py-1 rounded-xl bg-white border border-amber-200", "📝 读一读，想一想" }
                }
                div { class: "text-sm sm:text-base font-extrabold text-slate-800", "{question.prompt}" }
                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                    for (idx, opt) in question.options.clone().into_iter().enumerate() {
                        {
                            let is_selected = selected == Some(idx);
                            let cls = if answered {
                                if idx == correct_index {
                                    "p-4 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-left font-extrabold text-lg eq-pop"
                                } else if is_selected {
                                    "p-4 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-left font-extrabold text-lg eq-shake"
                                } else {
                                    "p-4 rounded-2xl border-2 border-slate-200 bg-white text-left font-extrabold text-lg opacity-50"
                                }
                            } else if is_selected {
                                "p-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold text-lg"
                            } else {
                                "p-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold text-lg"
                            };
                            rsx! {
                                button {
                                    key: "rq-{idx}",
                                    class: "{cls}",
                                    onclick: move |_| on_select.call(idx),
                                    "{idx + 1}. {opt}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn is_cjk_char(ch: char) -> bool {
    matches!(ch, '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}')
}

/// 把短文的一句话拆成逐字对齐的 (汉字, 拼音)：只有汉字消耗拼音音节，
/// 标点、数字等非汉字附着在前一个汉字上；`-` 表示这个字不注音。
fn passage_line_pairs(hanzi: &str, pinyin: &str) -> Vec<(String, String)> {
    let tokens: Vec<&str> = pinyin.split_whitespace().collect();
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut token_idx = 0usize;
    for ch in hanzi.chars() {
        if is_cjk_char(ch) {
            let py = match tokens.get(token_idx) {
                Some(token) if *token != "-" => (*token).to_string(),
                _ => String::new(),
            };
            if tokens.get(token_idx).is_some() {
                token_idx += 1;
            }
            pairs.push((ch.to_string(), py));
        } else if let Some(last) = pairs.last_mut() {
            last.0.push(ch);
        } else {
            pairs.push((ch.to_string(), String::new()));
        }
    }
    pairs
}

/// 短文阅读理解：中文短文逐句显示，可带全文拼音或生字注音（可切换显示/隐藏），
/// 点句子听这一句，也可以听整篇；读完后作答读后问题。
#[component]
pub fn PassageReadingView(
    title: String,
    reading_audio_key: Option<String>,
    reading_text: String,
    lines: Vec<edu_quest_core::ReadingLine>,
    question: ReadingQuestion,
    selected: Option<usize>,
    answered: bool,
    on_select: EventHandler<usize>,
) -> Element {
    let mut show_pinyin = use_signal(|| true);
    let has_pinyin = lines.iter().any(|line| !line.pinyin.trim().is_empty());
    let pinyin_on = *show_pinyin.read();
    let correct_index = question.correct_index;
    rsx! {
        div { class: "space-y-5",
            div { class: "rounded-3xl border-2 border-emerald-200 bg-gradient-to-b from-emerald-50/70 to-white p-4 space-y-3",
                div { class: "flex flex-wrap items-center justify-between gap-2",
                    div { class: "text-sm font-extrabold text-emerald-700", "📖 {title}" }
                    div { class: "flex items-center gap-2",
                        if has_pinyin {
                            button {
                                class: "px-3 py-1.5 rounded-xl bg-white border-2 border-emerald-200 hover:bg-emerald-50 active:translate-y-0.5 text-emerald-700 text-xs font-extrabold",
                                onclick: move |_| {
                                    let next = !*show_pinyin.read();
                                    show_pinyin.set(next);
                                },
                                if pinyin_on { "隐藏拼音" } else { "显示拼音" }
                            }
                        }
                        button {
                            class: "px-3 py-1.5 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 active:translate-y-0.5 text-white text-xs font-extrabold shadow-sm",
                            onclick: move |_| {
                                audio::play(reading_audio_key.as_deref(), Some(reading_text.as_str()), "zh-CN");
                            },
                            "🔊 听整篇"
                        }
                    }
                }
                div { class: "space-y-2",
                    for (li, line) in lines.iter().enumerate() {
                        {
                            let line_audio = line.audio_key.clone();
                            let line_text = line.hanzi.clone();
                            let line_display = line.hanzi.clone();
                            let pairs = passage_line_pairs(&line.hanzi, &line.pinyin);
                            let line_show_pinyin = pinyin_on && !line.pinyin.trim().is_empty();
                            let btn_cls = if line.paragraph_break {
                                "w-full text-left px-3 py-2.5 mt-4 rounded-2xl border-2 border-slate-200 bg-white hover:border-[#1cb0f6] hover:bg-sky-50 transition"
                            } else {
                                "w-full text-left px-3 py-2.5 rounded-2xl border-2 border-slate-200 bg-white hover:border-[#1cb0f6] hover:bg-sky-50 transition"
                            };
                            rsx! {
                                button {
                                    key: "passage-line-{li}",
                                    class: "{btn_cls}",
                                    title: "点一下听这一句",
                                    onclick: move |_| {
                                        audio::play(line_audio.as_deref(), Some(line_text.as_str()), "zh-CN");
                                    },
                                    if line_show_pinyin {
                                        div { class: "flex flex-wrap items-end gap-x-1.5 gap-y-1",
                                            for (ci, (hanzi, pinyin)) in pairs.into_iter().enumerate() {
                                                {
                                                    let shown_pinyin = if pinyin.is_empty() { "\u{00a0}".to_string() } else { pinyin };
                                                    rsx! {
                                                        div { key: "pl-{ci}", class: "flex flex-col items-center",
                                                            span { class: "text-[11px] sm:text-xs font-bold text-emerald-600 leading-none", "{shown_pinyin}" }
                                                            span { class: "text-xl sm:text-2xl font-extrabold text-slate-800 leading-tight", "{hanzi}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        div { class: "text-xl sm:text-2xl font-extrabold text-slate-800 leading-relaxed", "{line_display}" }
                                    }
                                }
                            }
                        }
                    }
                }
                if has_pinyin {
                    div { class: "text-[11px] font-bold text-slate-400", "👆 点句子可以听老师读一遍，也可以点“隐藏拼音”自己挑战读一读" }
                } else {
                    div { class: "text-[11px] font-bold text-slate-400", "👆 点句子可以听老师读一遍，读完再回答下面的问题" }
                }
            }

            div { class: "rounded-2xl bg-amber-50 border-2 border-amber-200 p-4 space-y-3",
                div { class: "flex items-center gap-2 text-xs font-extrabold text-amber-700",
                    span { class: "px-2.5 py-1 rounded-xl bg-white border border-amber-200", "📝 读一读，想一想" }
                }
                div { class: "text-sm sm:text-base font-extrabold text-slate-800", "{question.prompt}" }
                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                    for (idx, opt) in question.options.clone().into_iter().enumerate() {
                        {
                            let is_selected = selected == Some(idx);
                            let cls = if answered {
                                if idx == correct_index {
                                    "p-4 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-left font-extrabold text-lg eq-pop"
                                } else if is_selected {
                                    "p-4 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-left font-extrabold text-lg eq-shake"
                                } else {
                                    "p-4 rounded-2xl border-2 border-slate-200 bg-white text-left font-extrabold text-lg opacity-50"
                                }
                            } else if is_selected {
                                "p-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold text-lg"
                            } else {
                                "p-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold text-lg"
                            };
                            rsx! {
                                button {
                                    key: "prq-{idx}",
                                    class: "{cls}",
                                    onclick: move |_| on_select.call(idx),
                                    "{idx + 1}. {opt}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// 分级绘本阅读：逐句图文，点句子听这一句，也可以整篇播放；读完后作答读后问题。
#[component]
pub fn StoryReadView(
    title: String,
    story_audio_key: Option<String>,
    story_text: String,
    pages: Vec<edu_quest_core::StoryPage>,
    question: ReadingQuestion,
    selected: Option<usize>,
    answered: bool,
    on_select: EventHandler<usize>,
) -> Element {
    let correct_index = question.correct_index;
    rsx! {
        div { class: "space-y-5",
            div { class: "rounded-3xl border-2 border-violet-200 bg-gradient-to-b from-violet-50/70 to-white p-4 space-y-3",
                div { class: "flex items-center justify-between gap-2",
                    div { class: "text-sm font-extrabold text-violet-700", "📖 {title}" }
                    button {
                        class: "px-3 py-1.5 rounded-xl bg-[#1cb0f6] hover:bg-sky-500 active:translate-y-0.5 text-white text-xs font-extrabold shadow-sm",
                        onclick: move |_| {
                            audio::play(story_audio_key.as_deref(), Some(story_text.as_str()), "en-US");
                        },
                        "🔊 听整篇"
                    }
                }
                div { class: "space-y-2",
                    for (pi, page) in pages.iter().enumerate() {
                        {
                            let page_audio = page.audio_key.clone();
                            let page_text = page.text.clone();
                            let page_emoji = page.emoji.clone().unwrap_or_default();
                            let btn_cls = if page.paragraph_break {
                                "w-full text-left px-3 py-3 mt-4 rounded-2xl border-2 border-slate-200 bg-white hover:border-[#1cb0f6] hover:bg-sky-50 transition flex items-center gap-3"
                            } else {
                                "w-full text-left px-3 py-3 rounded-2xl border-2 border-slate-200 bg-white hover:border-[#1cb0f6] hover:bg-sky-50 transition flex items-center gap-3"
                            };
                            rsx! {
                                button {
                                    key: "story-page-{pi}",
                                    class: "{btn_cls}",
                                    title: "点一下听这一句",
                                    onclick: move |_| {
                                        audio::play(page_audio.as_deref(), Some(page_text.as_str()), "en-US");
                                    },
                                    if !page_emoji.is_empty() {
                                        span { class: "text-3xl sm:text-4xl leading-none shrink-0", "{page_emoji}" }
                                    }
                                    span { class: "text-lg sm:text-xl font-extrabold text-slate-800 leading-snug", "{page.text}" }
                                    span { class: "ml-auto text-lg shrink-0", "🔈" }
                                }
                            }
                        }
                    }
                }
                div { class: "text-[11px] font-bold text-slate-400", "👆 点句子听老师读这一句，读完再回答下面的问题" }
            }

            div { class: "rounded-2xl bg-amber-50 border-2 border-amber-200 p-4 space-y-3",
                div { class: "flex items-center gap-2 text-xs font-extrabold text-amber-700",
                    span { class: "px-2.5 py-1 rounded-xl bg-white border border-amber-200", "📝 读一读，想一想" }
                }
                div { class: "text-sm sm:text-base font-extrabold text-slate-800", "{question.prompt}" }
                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                    for (idx, opt) in question.options.clone().into_iter().enumerate() {
                        {
                            let is_selected = selected == Some(idx);
                            let cls = if answered {
                                if idx == correct_index {
                                    "p-4 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-left font-extrabold text-lg eq-pop"
                                } else if is_selected {
                                    "p-4 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-left font-extrabold text-lg eq-shake"
                                } else {
                                    "p-4 rounded-2xl border-2 border-slate-200 bg-white text-left font-extrabold text-lg opacity-50"
                                }
                            } else if is_selected {
                                "p-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold text-lg"
                            } else {
                                "p-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold text-lg"
                            };
                            rsx! {
                                button {
                                    key: "sq-{idx}",
                                    class: "{cls}",
                                    onclick: move |_| on_select.call(idx),
                                    "{idx + 1}. {opt}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

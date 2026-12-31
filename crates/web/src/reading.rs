use dioxus::prelude::*;
use edu_quest_core::{PassageLine, ReadingPassage, ReadingQuestion};

use crate::audio;

/// 把一句话的汉字和拼音拆成逐字对齐的 (汉字, 拼音) 小组。
/// 标点附着在它前一个汉字上，不单独占拼音音节。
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
            pairs.push((ch.to_string(), (*token).to_string()));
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
                                                        div { key: "pair-{ci}", class: "flex flex-col items-center",
                                                            span { class: "text-[11px] sm:text-xs font-bold text-[#0284c7] leading-none", "{pinyin}" }
                                                            span { class: "text-xl sm:text-2xl font-extrabold text-slate-800 leading-tight", "{hanzi}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "text-[11px] font-bold text-slate-400", "👆 点句子可以听老师读一遍" }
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

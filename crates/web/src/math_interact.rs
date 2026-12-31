use dioxus::prelude::*;

/// 数轴题：在数轴上点出正确答案；start 给定时提示从起点跳到落点。
#[component]
pub fn NumberLineQuestion(
    min: i32,
    max: i32,
    step: i32,
    answer: i32,
    start: Option<i32>,
    selected: Option<i32>,
    feedback_correct: Option<bool>,
    on_select: EventHandler<i32>,
) -> Element {
    let safe_step = step.max(1);
    let mut ticks: Vec<i32> = Vec::new();
    let mut value = min;
    while value <= max && ticks.len() < 30 {
        ticks.push(value);
        value += safe_step;
    }
    rsx! {
        div { class: "rounded-2xl bg-amber-50 border-2 border-amber-200 p-4 space-y-3 overflow-x-auto",
            div { class: "flex items-stretch justify-center min-w-max border-b-2 border-amber-300",
                for value in ticks.iter().copied() {
                    {
                        let is_answer = value == answer;
                        let is_selected = selected == Some(value);
                        let is_start = start == Some(value);
                        let cls = match feedback_correct {
                            Some(_) if is_answer => "relative flex flex-col items-center px-2 pt-1 pb-1 rounded-xl border-2 border-[#58cc02] bg-[#d7ffb8] eq-pop",
                            Some(_) if is_selected => "relative flex flex-col items-center px-2 pt-1 pb-1 rounded-xl border-2 border-[#ff4b4b] bg-[#ffdfe0] eq-shake",
                            Some(_) => "relative flex flex-col items-center px-2 pt-1 pb-1 rounded-xl border-2 border-transparent opacity-50",
                            None if is_selected => "relative flex flex-col items-center px-2 pt-1 pb-1 rounded-xl border-2 border-[#1cb0f6] bg-sky-50",
                            None => "relative flex flex-col items-center px-2 pt-1 pb-1 rounded-xl border-2 border-transparent hover:bg-white",
                        };
                        rsx! {
                            button {
                                key: "nl-{value}",
                                class: "{cls}",
                                disabled: feedback_correct.is_some(),
                                onclick: move |_| on_select.call(value),
                                span {
                                    class: if is_start { "text-[10px] font-extrabold text-amber-600" } else { "text-[10px] font-extrabold text-transparent" },
                                    if is_start { "起点" } else { "·" }
                                }
                                span { class: "text-base sm:text-lg font-extrabold text-slate-800", "{value}" }
                                span {
                                    class: if is_selected || (feedback_correct.is_some() && is_answer) {
                                        "w-3 h-3 rounded-full bg-amber-500 mt-1"
                                    } else {
                                        "w-2.5 h-2.5 rounded-full bg-amber-300 mt-1"
                                    },
                                }
                            }
                        }
                    }
                }
            }
            div { class: "flex items-center justify-between gap-2 flex-wrap text-xs font-extrabold text-amber-700",
                span {
                    if let Some(s) = start {
                        "从 {s} 出发跳一跳，点出它落到的刻度。"
                    } else {
                        "在数轴上点出正确的刻度。"
                    }
                }
                if let Some(sel) = selected {
                    span { class: "px-2.5 py-1 rounded-lg bg-white border border-amber-300", "已选：{sel}" }
                }
            }
        }
    }
}

/// 凑十法：点右边的圆点把它们移到左边，使左边凑成 10 个。
#[component]
pub fn MakeTenQuestion(
    left: i32,
    right: i32,
    emoji: String,
    selected: Option<i32>,
    feedback_correct: Option<bool>,
    on_select: EventHandler<i32>,
) -> Element {
    let moved = selected.unwrap_or(0).clamp(0, right.max(0));
    let need = 10 - left;
    rsx! {
        div { class: "rounded-2xl bg-gradient-to-r from-sky-50 via-white to-amber-50 border-2 border-sky-100 p-4 space-y-3",
            div { class: "flex items-center justify-center gap-3 sm:gap-5 flex-wrap",
                div { class: "flex flex-col items-center gap-1.5 p-3 rounded-2xl bg-white border-2 border-slate-200 min-w-24",
                    div { class: "flex flex-wrap justify-center gap-1 text-2xl leading-none max-w-[8.5rem]",
                        for i in 0..left {
                            {
                                let e = emoji.clone();
                                rsx! {
                                    span { key: "l-{i}", class: "eq-pop", "{e}" }
                                }
                            }
                        }
                    }
                    span { class: "text-[11px] font-extrabold text-slate-500", "左边 {left} 个" }
                }
                span { class: "w-9 h-9 rounded-full bg-[#58cc02] text-white flex items-center justify-center text-2xl font-extrabold shrink-0 shadow-sm", "+" }
                div { class: "flex flex-col items-center gap-1.5 p-3 rounded-2xl bg-white border-2 border-dashed border-sky-300 min-w-24",
                    div { class: "flex flex-wrap justify-center gap-1 text-2xl leading-none max-w-[8.5rem]",
                        for i in 0..right {
                            {
                                let e = emoji.clone();
                                let is_moved = i < moved;
                                let cls = if is_moved { "leading-none opacity-40 -translate-y-1 transition" } else { "leading-none transition" };
                                rsx! {
                                    button {
                                        key: "r-{i}",
                                        class: "{cls}",
                                        disabled: feedback_correct.is_some(),
                                        onclick: move |_| {
                                            let next = if moved == i + 1 { i } else { i + 1 };
                                            on_select.call(next);
                                        },
                                        "{e}"
                                    }
                                }
                            }
                        }
                    }
                    span { class: "text-[11px] font-extrabold text-sky-600", "右边 {right} 个 · 点一点移走" }
                }
            }
            div { class: "flex items-center justify-between gap-2 flex-wrap text-xs font-extrabold text-amber-700",
                span { "移几个到左边，能让左边正好凑成 10 个？" }
                span { class: "px-2.5 py-1 rounded-lg bg-white border border-amber-300", "已移走 {moved} 个（还差 {need} 个）" }
            }
        }
    }
}

/// 图形题：展示内联 SVG，再从选项里选数量或名称。
#[component]
pub fn ShapeChoiceQuestion(
    svg: String,
    options: Vec<String>,
    correct_index: usize,
    option_icons: Option<Vec<String>>,
    selected: Option<usize>,
    feedback_open: bool,
    on_select: EventHandler<usize>,
) -> Element {
    rsx! {
        div { class: "space-y-4",
            div { class: "rounded-2xl bg-white border-2 border-amber-200 p-3 flex justify-center overflow-x-auto",
                div { class: "min-w-[260px] max-w-full", dangerous_inner_html: "{svg}" }
            }
            div { class: "grid grid-cols-2 gap-3",
                for (idx, opt) in options.into_iter().enumerate() {
                    {
                        let is_selected = selected == Some(idx);
                        let icon = option_icons.as_ref().and_then(|v| v.get(idx)).cloned();
                        let cls = match feedback_open {
                            true if idx == correct_index => "p-4 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-left font-extrabold text-lg eq-pop",
                            true if is_selected => "p-4 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-left font-extrabold text-lg eq-shake",
                            true => "p-4 rounded-2xl border-2 border-slate-200 bg-white text-left font-extrabold text-lg opacity-50",
                            false if is_selected => "p-4 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold text-lg",
                            false => "p-4 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold text-lg",
                        };
                        rsx! {
                            button {
                                key: "shape-opt-{idx}",
                                class: "{cls}",
                                onclick: move |_| on_select.call(idx),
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
}

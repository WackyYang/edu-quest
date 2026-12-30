use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use edu_quest_core::{compose_pinyin, Answer, Lesson, LessonSession, Question, QuestionPayload};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

use crate::audio;

const VIEW_W: f64 = 960.0;
const VIEW_H: f64 = 420.0;
const WORLD_W: f64 = 2100.0;
const GROUND_Y: f64 = 330.0;
const GOAL_X: f64 = 1990.0;
const WALK_SPEED: f64 = 270.0;
const TRIGGER_RANGE: f64 = 85.0;
const START_HEARTS: u8 = 3;
const TOTAL_MONSTERS: u8 = 2;
const CANVAS_ID: &str = "adv-canvas";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Exploring,
    Fighting,
    Victory,
    Defeat,
}

struct Monster {
    x: f64,
    emoji: &'static str,
    name: &'static str,
    alive: bool,
    dying: f64,
}

struct World {
    phase: Phase,
    px: f64,
    facing: f64,
    left: bool,
    right: bool,
    cam: f64,
    walk: f64,
    t: f64,
    attack_t: f64,
    hurt_t: f64,
    monsters: Vec<Monster>,
}

impl World {
    fn new() -> Self {
        Self {
            phase: Phase::Exploring,
            px: 110.0,
            facing: 1.0,
            left: false,
            right: false,
            cam: 0.0,
            walk: 0.0,
            t: 0.0,
            attack_t: 0.0,
            hurt_t: 0.0,
            monsters: vec![
                Monster {
                    x: 780.0,
                    emoji: "👾",
                    name: "拼读小怪",
                    alive: true,
                    dying: 0.0,
                },
                Monster {
                    x: 1460.0,
                    emoji: "🐲",
                    name: "声调龙王",
                    alive: true,
                    dying: 0.0,
                },
            ],
        }
    }

    fn alive_monsters(&self) -> usize {
        self.monsters.iter().filter(|m| m.alive).count()
    }
}

#[derive(Clone)]
struct Advice {
    ok: bool,
    explanation: String,
    hint: Option<String>,
}

#[derive(Clone)]
struct Ctx {
    session: Rc<RefCell<LessonSession>>,
    world: Rc<RefCell<World>>,
    on_record: EventHandler<(Question, bool)>,
    phase: Signal<Phase>,
    battle: Signal<Option<usize>>,
    hearts: Signal<u8>,
    xp: Signal<u32>,
    combo: Signal<u32>,
    kills: Signal<u8>,
    feedback: Signal<Option<Advice>>,
    selected: Signal<Option<usize>>,
    pin_init: Signal<Option<String>>,
    pin_final: Signal<Option<String>>,
    pin_tone: Signal<Option<u8>>,
    word_order: Signal<Vec<usize>>,
    math_choice: Signal<Option<i32>>,
}

impl Ctx {
    fn clear_inputs(&mut self) {
        self.selected.set(None);
        self.pin_init.set(None);
        self.pin_final.set(None);
        self.pin_tone.set(None);
        self.word_order.set(Vec::new());
        self.math_choice.set(None);
        self.feedback.set(None);
    }

    fn current_question(&self) -> Option<Question> {
        self.session.borrow().current().map(|c| c.question.clone())
    }

    fn submit(&mut self, answer: Answer) {
        audio::stop();
        let checked = self.session.borrow_mut().check_answer(&answer);
        let Some(ok) = checked else { return; };
        let Some(q) = self.current_question() else { return; };
        self.on_record.call((q.clone(), ok));
        if ok {
            let c = *self.combo.read() + 1;
            self.combo.set(c);
            let bonus = if c >= 2 { (c - 1).min(5) * 2 } else { 0 };
            let mut xp_now = *self.xp.read();
            xp_now += 10 + bonus;
            self.xp.set(xp_now);
            self.session.borrow_mut().advance(true);
            self.clear_inputs();
            self.feedback.set(Some(Advice {
                ok: true,
                explanation: q.explanation.clone(),
                hint: None,
            }));
            if q.play_after_answer {
                audio::play(q.audio_key.as_deref(), q.speak_text.as_deref(), &q.speak_lang);
            }
        } else {
            self.combo.set(0);
            let h = self.hearts.read().saturating_sub(1);
            self.hearts.set(h);
            self.world.borrow_mut().hurt_t = 0.5;
            self.feedback.set(Some(Advice {
                ok: false,
                explanation: q.explanation.clone(),
                hint: q.mistake_hint.clone(),
            }));
            if h == 0 {
                self.world.borrow_mut().phase = Phase::Defeat;
                self.phase.set(Phase::Defeat);
            }
        }
    }

    fn confirm(&mut self) {
        let Some(fb) = self.feedback.read().clone() else { return; };
        if fb.ok {
            let mut killed_monster = false;
            if let Some(i) = *self.battle.read() {
                let mut w = self.world.borrow_mut();
                if let Some(m) = w.monsters.get_mut(i) {
                    if m.alive {
                        m.alive = false;
                        m.dying = 0.6;
                        killed_monster = true;
                    }
                }
                w.attack_t = 0.55;
                w.phase = Phase::Exploring;
            }
            if killed_monster {
                let k = *self.kills.read() + 1;
                self.kills.set(k);
            }
            self.clear_inputs();
            self.battle.set(None);
            self.phase.set(Phase::Exploring);
        } else {
            self.clear_inputs();
        }
    }

    fn restart(&mut self) {
        *self.world.borrow_mut() = World::new();
        self.phase.set(Phase::Exploring);
        self.battle.set(None);
        self.hearts.set(START_HEARTS);
        self.xp.set(0);
        self.combo.set(0);
        self.kills.set(0);
        self.clear_inputs();
        let lesson = self.session.borrow().lesson.clone();
        *self.session.borrow_mut() = LessonSession::new(lesson);
    }
}

fn preview_audio(q: &Question) {
    if q.audio_only {
        audio::play(q.audio_key.as_deref(), q.speak_text.as_deref(), &q.speak_lang);
    } else {
        audio::play_prompt(q.prompt_audio_key.as_deref(), q.payload.prompt());
    }
}

#[component]
pub fn AdventureView(
    lesson: Lesson,
    on_record: EventHandler<(Question, bool)>,
    on_exit: EventHandler<()>,
) -> Element {
    let session = use_hook(|| Rc::new(RefCell::new(LessonSession::new(lesson.clone()))));
    let world = use_hook(|| Rc::new(RefCell::new(World::new())));
    let mut phase = use_signal(|| Phase::Exploring);
    let mut battle = use_signal(|| Option::<usize>::None);
    let mut hearts = use_signal(|| START_HEARTS);
    let mut xp = use_signal(|| 0u32);
    let mut combo = use_signal(|| 0u32);
    let mut kills = use_signal(|| 0u8);
    let mut feedback = use_signal(|| Option::<Advice>::None);
    let mut selected = use_signal(|| Option::<usize>::None);
    let mut pin_init = use_signal(|| Option::<String>::None);
    let mut pin_final = use_signal(|| Option::<String>::None);
    let mut pin_tone = use_signal(|| Option::<u8>::None);
    let mut word_order = use_signal(Vec::<usize>::new);
    let mut math_choice = use_signal(|| Option::<i32>::None);

    let ctx = Ctx {
        session: session.clone(),
        world: world.clone(),
        on_record,
        phase,
        battle,
        hearts,
        xp,
        combo,
        kills,
        feedback,
        selected,
        pin_init,
        pin_final,
        pin_tone,
        word_order,
        math_choice,
    };

    let started = use_hook(|| Rc::new(Cell::new(false)));
    let alive = use_hook(|| Rc::new(Cell::new(true)));
    let frame_holder = use_hook(|| Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>)));

    {
        let world = world.clone();
        let started = started.clone();
        let alive = alive.clone();
        let frame_holder = frame_holder.clone();
        use_effect(move || {
            if started.get() {
                return;
            }
            started.set(true);
            let Some(document) = web_sys::window().and_then(|w| w.document()) else { return; };
            let Some(canvas) = document
                .get_element_by_id(CANVAS_ID)
                .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
            else {
                return;
            };
            let Ok(Some(ctx_obj)) = canvas.get_context("2d") else { return; };
            let Ok(painter) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else { return; };
            let Some(window) = web_sys::window() else { return; };

            let world_kd = world.clone();
            let kd = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
                let key = e.key();
                let mut w = world_kd.borrow_mut();
                match key.as_str() {
                    "ArrowLeft" | "a" | "A" => {
                        w.left = true;
                        let _ = e.prevent_default();
                    }
                    "ArrowRight" | "d" | "D" => {
                        w.right = true;
                        let _ = e.prevent_default();
                    }
                    _ => {}
                }
            });
            let _ = window.add_event_listener_with_callback("keydown", kd.as_ref().unchecked_ref());
            kd.forget();

            let world_ku = world.clone();
            let ku = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
                let key = e.key();
                let mut w = world_ku.borrow_mut();
                match key.as_str() {
                    "ArrowLeft" | "a" | "A" => w.left = false,
                    "ArrowRight" | "d" | "D" => w.right = false,
                    _ => {}
                }
            });
            let _ = window.add_event_listener_with_callback("keyup", ku.as_ref().unchecked_ref());
            ku.forget();

            let world_frame = world.clone();
            let alive_frame = alive.clone();
            let last = Rc::new(Cell::new(js_sys::Date::now()));
            let holder = frame_holder.clone();
            let holder_next = frame_holder.clone();
            *holder.borrow_mut() = Some(Closure::wrap(Box::new(move || {
                if !alive_frame.get() {
                    return;
                }
                let now = js_sys::Date::now();
                let dt = ((now - last.get()) / 1000.0).clamp(0.001, 0.05);
                last.set(now);
                {
                    let mut w = world_frame.borrow_mut();
                    w.t += dt;
                    w.attack_t = (w.attack_t - dt).max(0.0);
                    w.hurt_t = (w.hurt_t - dt).max(0.0);
                    for m in w.monsters.iter_mut() {
                        if m.dying > 0.0 {
                            m.dying = (m.dying - dt).max(0.0);
                        }
                    }
                    if w.phase == Phase::Exploring {
                        let dir = (w.right as i32 - w.left as i32) as f64;
                        if dir != 0.0 {
                            w.facing = dir;
                            w.px = (w.px + dir * WALK_SPEED * dt).clamp(20.0, WORLD_W - 30.0);
                            w.walk += dt * 11.0;
                        }
                        let hit = w.monsters.iter().position(|m| {
                            m.alive && (m.x - w.px).abs() <= TRIGGER_RANGE
                        });
                        if let Some(i) = hit {
                            w.phase = Phase::Fighting;
                            battle.set(Some(i));
                        } else if w.alive_monsters() == 0 && w.px >= GOAL_X - 55.0 {
                            w.phase = Phase::Victory;
                            phase.set(Phase::Victory);
                        }
                    }
                    let target = (w.px - VIEW_W * 0.36).clamp(0.0, WORLD_W - VIEW_W);
                    w.cam += (target - w.cam) * (dt * 6.0).min(1.0);
                }
                draw(&painter, &world_frame.borrow());
                if let Some(win) = web_sys::window() {
                    if let Some(cb) = holder_next.borrow().as_ref() {
                        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                    }
                }
            }) as Box<dyn FnMut()>));
            {
                let h = holder.borrow();
                if let Some(cb) = h.as_ref() {
                    let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
                }
            }
        });
    }

    {
        let alive_drop = alive.clone();
        use_drop(move || {
            alive_drop.set(false);
            audio::stop();
        });
    }

    {
        let session_audio = session.clone();
        use_effect(move || {
            if battle.read().is_some() {
                if let Some(q) = session_audio.borrow().current().map(|c| c.question.clone()) {
                    preview_audio(&q);
                }
            }
        });
    }

    let phase_now = *phase.read();
    let battle_now = *battle.read();
    let hearts_now = *hearts.read();
    let xp_now = *xp.read();
    let kills_now = *kills.read();
    let combo_now = *combo.read();
    let monster_name = battle_now
        .and_then(|i| world.borrow().monsters.get(i).map(|m| (m.emoji, m.name)))
        .map(|(e, n)| format!("{e} {n}"))
        .unwrap_or_default();
    let current = session.borrow().current().cloned();
    let (q_num, q_total) = {
        let s = session.borrow();
        (
            s.initial_total().saturating_sub(s.remaining()) + 1,
            s.initial_total(),
        )
    };

    let ctx_confirm_attack = ctx.clone();
    let ctx_confirm_retry = ctx.clone();
    let ctx_restart_fail = ctx.clone();
    let ctx_restart_again = ctx.clone();
    let ctx_submit_choice = ctx.clone();
    let ctx_submit_read = ctx.clone();
    let world_ld = world.clone();
    let world_lu = world.clone();
    let world_ll = world.clone();
    let world_lc = world.clone();
    let world_rd = world.clone();
    let world_ru = world.clone();
    let world_rl = world.clone();
    let world_rc = world.clone();

    rsx! {
        div { class: "max-w-5xl mx-auto space-y-4",
            div { class: "flex flex-wrap items-center justify-between gap-2",
                button {
                    class: "px-4 py-2 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold text-sm",
                    onclick: move |_| {
                        audio::stop();
                        on_exit.call(());
                    },
                    "← 返回地图"
                }
                div { class: "flex items-center gap-2 text-sm font-extrabold flex-wrap",
                    span { class: "px-3 py-1.5 rounded-xl bg-rose-50 text-rose-500",
                        for i in 1..=START_HEARTS {
                            if i <= hearts_now { "❤️" } else { "🤍" }
                        }
                    }
                    span { class: "px-3 py-1.5 rounded-xl bg-emerald-50 text-emerald-600", "👾 击败 {kills_now}/{TOTAL_MONSTERS}" }
                    span { class: "px-3 py-1.5 rounded-xl bg-amber-50 text-amber-600", "⚡ {xp_now} XP" }
                    if combo_now >= 2 {
                        span { class: "px-3 py-1.5 rounded-xl bg-orange-100 text-orange-600", "🔥 连击 ×{combo_now}" }
                    }
                }
            }

            div { class: "rounded-3xl border-2 border-emerald-200 bg-gradient-to-r from-emerald-50 via-white to-sky-50 p-4 flex flex-wrap items-center justify-between gap-2",
                div {
                    div { class: "text-base font-extrabold text-slate-800", "🏝️ 拼音岛 · 横版冒险（试玩）" }
                    div { class: "text-xs font-bold text-slate-500", "用 ←/→ 或 A/D（手机点左下角 ◀ ▶）左右走，靠近怪物自动弹出题目；答对攻击、答错掉一颗心，打败两只怪再走到终点旗子即可通关。" }
                }
            }

            div { class: "relative rounded-3xl overflow-hidden border-2 border-emerald-200 shadow-sm bg-sky-100",
                canvas {
                    id: CANVAS_ID,
                    width: "960",
                    height: "420",
                    class: "block w-full h-auto",
                    style: "aspect-ratio: 960 / 420;",
                }

                if battle_now.is_none() && phase_now == Phase::Exploring {
                    div { class: "absolute bottom-3 left-3 flex gap-2 select-none",
                        button {
                            class: "w-14 h-14 rounded-2xl bg-white/85 border-2 border-slate-200 text-2xl font-extrabold text-slate-700 shadow active:bg-emerald-100 touch-none",
                            onpointerdown: move |_| world_ld.borrow_mut().left = true,
                            onpointerup: move |_| world_lu.borrow_mut().left = false,
                            onpointerleave: move |_| world_ll.borrow_mut().left = false,
                            onpointercancel: move |_| world_lc.borrow_mut().left = false,
                            "◀"
                        }
                        button {
                            class: "w-14 h-14 rounded-2xl bg-white/85 border-2 border-slate-200 text-2xl font-extrabold text-slate-700 shadow active:bg-emerald-100 touch-none",
                            onpointerdown: move |_| world_rd.borrow_mut().right = true,
                            onpointerup: move |_| world_ru.borrow_mut().right = false,
                            onpointerleave: move |_| world_rl.borrow_mut().right = false,
                            onpointercancel: move |_| world_rc.borrow_mut().right = false,
                            "▶"
                        }
                    }
                }

                if let Some(queued) = current.clone() {
                    if battle_now.is_some() {
                        {
                            let q = queued.question.clone();
                            let fb_card = feedback.read().clone();
                            let is_defeat = phase_now == Phase::Defeat;
                            let fb_disabled = fb_card.is_some();
                            let fb_is_ok = fb_card.as_ref().is_some_and(|f| f.ok);
                            let option_feedback = fb_card.clone();
                            let selected_now = *selected.read();
                            let can_check = match &q.payload {
                                QuestionPayload::MultipleChoice { .. }
                                | QuestionPayload::ListeningChoice { .. } => selected_now.is_some(),
                                QuestionPayload::PinyinBuild { .. } => {
                                    pin_init.read().is_some()
                                        && pin_final.read().is_some()
                                        && pin_tone.read().is_some()
                                }
                                QuestionPayload::WordOrder { tokens, .. } => {
                                    word_order.read().len() == tokens.len()
                                }
                                QuestionPayload::MathInput { .. } => math_choice.read().is_some(),
                                QuestionPayload::ReadAloud { .. } => false,
                            };
                            let q_audio_key = q.audio_key.clone();
                            let q_speak_text = q.speak_text.clone();
                            let q_speak_lang = q.speak_lang.clone();
                            let q_prompt_key = q.prompt_audio_key.clone();
                            let q_prompt_text = q.payload.prompt().to_string();
                            let q_audio_only = q.audio_only;
                            let q_read_aloud = matches!(&q.payload, QuestionPayload::ReadAloud { .. });
                            let q_check_key = q.audio_key.clone();
                            let q_check_text = q.speak_text.clone();
                            let q_check_lang = q.speak_lang.clone();
                            rsx! {
                                div { class: "absolute inset-0 bg-slate-900/45 flex items-start sm:items-center justify-center p-2 sm:p-4 overflow-y-auto",
                                    div { class: "w-full max-w-xl bg-white rounded-3xl border-2 border-slate-200 p-4 sm:p-5 space-y-3 shadow-xl my-auto",
                                        div { class: "flex items-center justify-between gap-2 flex-wrap",
                                            span { class: "text-xs font-extrabold px-3 py-1 rounded-xl bg-sky-50 text-[#0284c7]", "⚔️ {monster_name}" }
                                            span { class: "text-xs font-extrabold px-2.5 py-1 rounded-xl bg-emerald-50 text-emerald-600", "第 {q_num}/{q_total} 题" }
                                        }

                                        h2 { class: "text-lg sm:text-xl font-extrabold text-slate-800", "{q.payload.prompt()}" }

                                        div { class: "flex flex-wrap items-center gap-2",
                                            if fb_card.is_some() {
                                                if q_audio_key.is_some() || q_speak_text.is_some() {
                                                    button {
                                                        class: "px-3 py-1.5 rounded-xl bg-[#1cb0f6] text-white text-xs font-extrabold shadow-sm",
                                                        onclick: move |_| {
                                                            audio::play(q_check_key.as_deref(), q_check_text.as_deref(), &q_check_lang);
                                                        },
                                                        "🔊 听发音"
                                                    }
                                                }
                                                if let Some(phonetic) = q.phonetic.clone() {
                                                    span { class: "px-2.5 py-1 rounded-xl bg-amber-50 border border-amber-200 text-amber-800 text-xs font-extrabold", "{phonetic}" }
                                                }
                                            } else {
                                                if q_read_aloud || q_audio_only {
                                                    button {
                                                        class: "px-3 py-1.5 rounded-xl bg-[#1cb0f6] text-white text-xs font-extrabold shadow-sm",
                                                        onclick: move |_| {
                                                            audio::play(q_audio_key.as_deref(), q_speak_text.as_deref(), &q_speak_lang);
                                                        },
                                                        "🔊 听题目"
                                                    }
                                                } else {
                                                    button {
                                                        class: "px-3 py-1.5 rounded-xl bg-[#1cb0f6] text-white text-xs font-extrabold shadow-sm",
                                                        onclick: move |_| {
                                                            audio::play_prompt(q_prompt_key.as_deref(), &q_prompt_text);
                                                        },
                                                        "🔊 听题目"
                                                    }
                                                }
                                                if !q.hint_after_answer {
                                                    if let Some(phonetic) = q.phonetic.clone() {
                                                        span { class: "px-2.5 py-1 rounded-xl bg-amber-50 border border-amber-200 text-amber-800 text-xs font-extrabold", "{phonetic}" }
                                                    }
                                                }
                                            }
                                        }

                                        match q.payload.clone() {
                                            QuestionPayload::MultipleChoice { options, correct_index, .. }
                                            | QuestionPayload::ListeningChoice { options, correct_index, .. } => rsx! {
                                                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-2.5",
                                                    for (idx, opt) in options.into_iter().enumerate() {
                                                        {
                                                            let cls = match &option_feedback {
                                                                Some(f) if idx == correct_index => "p-3 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] text-left font-extrabold eq-pop",
                                                                Some(f) if !f.ok && selected_now == Some(idx) => "p-3 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] text-left font-extrabold eq-shake",
                                                                Some(_) => "p-3 rounded-2xl border-2 border-slate-200 bg-white text-left font-extrabold opacity-50",
                                                                None if selected_now == Some(idx) => "p-3 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 text-left font-extrabold",
                                                                None => "p-3 rounded-2xl border-2 border-slate-200 bg-white hover:bg-slate-50 text-left font-extrabold",
                                                            };
                                                            rsx! {
                                                                button {
                                                                    key: "{idx}",
                                                                    class: "{cls}",
                                                                    onclick: move |_| {
                                                                        if !fb_disabled {
                                                                            selected.set(Some(idx));
                                                                        }
                                                                    },
                                                                    "{idx + 1}. {opt}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            },
                                            QuestionPayload::PinyinBuild { initials, finals, tones, .. } => {
                                                let preview = compose_pinyin(
                                                    pin_init.read().as_deref(),
                                                    pin_final.read().as_deref(),
                                                    *pin_tone.read(),
                                                );
                                                rsx! {
                                                    div { class: "space-y-2.5",
                                                        div { class: "py-2.5 rounded-2xl bg-amber-50 border-2 border-dashed border-amber-300 text-center text-3xl font-extrabold text-slate-800", "{preview}" }
                                                        div { class: "grid grid-cols-4 gap-2",
                                                            for init in initials {
                                                                {
                                                                    let v = init.clone();
                                                                    let selected = pin_init.read().as_deref() == Some(v.as_str());
                                                                    rsx! {
                                                                        button {
                                                                            key: "init-{init}",
                                                                            class: if selected { "py-2 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold" } else { "py-2 rounded-xl border-2 border-slate-200 bg-white font-extrabold" },
                                                                            onclick: move |_| pin_init.set(Some(v.clone())),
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
                                                                    let selected = pin_final.read().as_deref() == Some(v.as_str());
                                                                    rsx! {
                                                                        button {
                                                                            key: "fin-{fin}",
                                                                            class: if selected { "py-2 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold" } else { "py-2 rounded-xl border-2 border-slate-200 bg-white font-extrabold" },
                                                                            onclick: move |_| pin_final.set(Some(v.clone())),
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
                                                                    class: if *pin_tone.read() == Some(tone) { "py-2 rounded-xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold text-xs" } else { "py-2 rounded-xl border-2 border-slate-200 bg-white font-extrabold text-xs" },
                                                                    onclick: move |_| pin_tone.set(Some(tone)),
                                                                    "第 {tone} 声"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            },
                                            QuestionPayload::WordOrder { tokens, .. } => rsx! {
                                                div { class: "space-y-2.5",
                                                    div { class: "min-h-12 p-2 rounded-2xl border-2 border-dashed border-sky-300 bg-sky-50 flex flex-wrap gap-1.5",
                                                        for idx in word_order.read().iter().copied() {
                                                            button {
                                                                key: "ans-{idx}",
                                                                class: "px-3 py-1.5 rounded-xl bg-white border-2 border-[#1cb0f6] font-extrabold",
                                                                onclick: move |_| {
                                                                    word_order.write().retain(|&i| i != idx);
                                                                },
                                                                "{tokens[idx]}"
                                                            }
                                                        }
                                                    }
                                                    div { class: "flex flex-wrap gap-1.5",
                                                        for (idx, tok) in tokens.iter().enumerate() {
                                                            {
                                                                let used = word_order.read().contains(&idx);
                                                                rsx! {
                                                                    button {
                                                                        key: "pool-{idx}",
                                                                        disabled: used || fb_disabled,
                                                                        class: if used { "px-3 py-1.5 rounded-xl bg-slate-100 text-slate-300 font-extrabold" } else { "px-3 py-1.5 rounded-xl bg-white border-2 border-slate-200 font-extrabold" },
                                                                        onclick: move |_| word_order.write().push(idx),
                                                                        "{tok}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            },
                                            QuestionPayload::MathInput { choices, answer, .. } => rsx! {
                                                div { class: "grid grid-cols-4 gap-2.5",
                                                    for num in choices {
                                                        {
                                                            let selected = *math_choice.read() == Some(num);
                                                            let cls = match &option_feedback {
                                                                Some(f) if num == answer => "py-3 rounded-2xl border-2 border-[#58cc02] bg-[#d7ffb8] font-extrabold text-xl eq-pop",
                                                                Some(f) if !f.ok && selected => "py-3 rounded-2xl border-2 border-[#ff4b4b] bg-[#ffdfe0] font-extrabold text-xl eq-shake",
                                                                Some(_) => "py-3 rounded-2xl border-2 border-slate-200 bg-white font-extrabold text-xl opacity-50",
                                                                None if selected => "py-3 rounded-2xl border-2 border-[#1cb0f6] bg-sky-50 font-extrabold text-xl",
                                                                None => "py-3 rounded-2xl border-2 border-slate-200 bg-white font-extrabold text-xl",
                                                            };
                                                            rsx! {
                                                                button {
                                                                    key: "num-{num}",
                                                                    class: "{cls}",
                                                                    onclick: move |_| {
                                                                        if !fb_disabled {
                                                                            math_choice.set(Some(num));
                                                                        }
                                                                    },
                                                                    "{num}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            },
                                            QuestionPayload::ReadAloud { target_text, .. } => {
                                                let read_text = target_text.clone();
                                                rsx! {
                                                    div { class: "space-y-3",
                                                        div { class: "py-4 px-3 rounded-2xl bg-amber-50 border-2 border-dashed border-amber-300 text-center text-2xl font-extrabold text-slate-800", "{target_text}" }
                                                        div { class: "text-center text-xs font-bold text-slate-500", "大声读一遍，读完后点“我读完了”" }
                                                        div { class: "flex justify-center",
                                                            button {
                                                                class: "px-4 py-2.5 rounded-2xl bg-[#1cb0f6] text-white font-extrabold text-sm border-b-4 border-sky-600 disabled:opacity-50",
                                                                disabled: fb_disabled,
                                                                onclick: move |_| {
                                                                    let mut c = ctx_submit_read.clone();
                                                                    c.submit(Answer::ReadAloud { transcript: read_text.clone() });
                                                                },
                                                                "🎤 我读完了（自评）"
                                                            }
                                                        }
                                                    }
                                                }
                                            },
                                        }

                                        if let Some(f) = fb_card.clone() {
                                            div {
                                                class: if f.ok { "eq-pop p-3 rounded-2xl bg-[#d7ffb8] border-2 border-[#58cc02] space-y-1.5" } else { "eq-shake p-3 rounded-2xl bg-[#ffdfe0] border-2 border-[#ff4b4b] space-y-1.5" },
                                                div { class: "flex items-start gap-2.5",
                                                    div {
                                                        class: if f.ok { "w-11 h-11 rounded-full bg-[#58cc02] text-white flex items-center justify-center text-2xl shrink-0" } else { "w-11 h-11 rounded-full bg-[#ff4b4b] text-white flex items-center justify-center text-2xl shrink-0" },
                                                        if f.ok { "🎉" } else { "💔" }
                                                    }
                                                    div { class: "flex-1 min-w-0",
                                                        div { class: "font-extrabold text-sm",
                                                            if f.ok {
                                                                "答对啦！趁现在攻击怪物！"
                                                                if combo_now >= 2 {
                                                                    span { class: "ml-1 px-2 py-0.5 rounded-lg bg-orange-500/90 text-white text-[11px] font-extrabold", "🔥 连击 ×{combo_now}" }
                                                                }
                                                            } else if is_defeat {
                                                                "哎呀，心都掉光了，看看讲解再来一次！"
                                                            } else {
                                                                "差一点点，看看讲解后继续加油！"
                                                            }
                                                        }
                                                        div { class: "mt-1 p-2.5 rounded-xl bg-white/80 border border-slate-200 space-y-1",
                                                            div { class: "text-xs font-extrabold text-rose-500", "📖 题目讲解" }
                                                            div { class: "text-sm font-bold text-slate-800 leading-relaxed", "{f.explanation}" }
                                                            if let Some(hint) = f.hint.clone() {
                                                                div { class: "text-xs font-semibold text-amber-700", "💡 {hint}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        if !fb_disabled {
                                            div { class: "flex justify-end",
                                                button {
                                                    disabled: !can_check,
                                                    class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] disabled:opacity-50 text-white font-extrabold border-b-4 border-[#46a302]",
                                                    onclick: move |_| {
                                                        audio::stop();
                                                        let answer = match &q.payload {
                                                            QuestionPayload::MultipleChoice { .. }
                                                            | QuestionPayload::ListeningChoice { .. } => {
                                                                Answer::Choice(selected.read().unwrap_or(0))
                                                            }
                                                            QuestionPayload::ReadAloud { .. } => Answer::ReadAloud { transcript: String::new() },
                                                            QuestionPayload::PinyinBuild { .. } => Answer::Pinyin {
                                                                initial: pin_init.read().clone().unwrap_or_default(),
                                                                final_vowel: pin_final.read().clone().unwrap_or_default(),
                                                                tone: pin_tone.read().unwrap_or(1),
                                                            },
                                                            QuestionPayload::WordOrder { .. } => Answer::WordOrder(word_order.read().clone()),
                                                            QuestionPayload::MathInput { .. } => Answer::Math(math_choice.read().unwrap_or(0)),
                                                        };
                                                        let mut c = ctx_submit_choice.clone();
                                                        c.submit(answer);
                                                    },
                                                    "检查答案"
                                                }
                                            }
                                        } else {
                                            div { class: "flex justify-end gap-2",
                                                if is_defeat {
                                                    button {
                                                        class: "px-5 py-2.5 rounded-2xl bg-[#ff9600] text-white font-extrabold border-b-4 border-[#d67c00]",
                                                        onclick: move |_| {
                                                            let mut c = ctx_restart_fail.clone();
                                                            c.restart();
                                                        },
                                                        "失败，重新挑战"
                                                    }
                                                } else if fb_is_ok {
                                                    button {
                                                        class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold border-b-4 border-[#46a302]",
                                                        onclick: move |_| {
                                                            let mut c = ctx_confirm_attack.clone();
                                                            c.confirm();
                                                        },
                                                        "⚔️ 攻击！"
                                                    }
                                                } else {
                                                    button {
                                                        class: "px-5 py-2.5 rounded-2xl bg-[#ff9600] text-white font-extrabold border-b-4 border-[#d67c00]",
                                                        onclick: move |_| {
                                                            let mut c = ctx_confirm_retry.clone();
                                                            c.confirm();
                                                        },
                                                        "再试一次"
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

                if phase_now == Phase::Victory {
                    div { class: "absolute inset-0 bg-slate-900/45 flex items-center justify-center p-4",
                        div { class: "w-full max-w-md bg-white rounded-3xl border-2 border-emerald-200 p-6 text-center space-y-4 shadow-xl eq-pop",
                            div { class: "text-5xl", "🏆" }
                            h2 { class: "text-2xl font-extrabold text-slate-800", "通关！" }
                            p { class: "text-sm font-bold text-slate-500", "你打败了 👾 和 🐲，顺利走到了拼音岛终点！" }
                            div { class: "flex flex-wrap justify-center gap-2 text-xs font-extrabold",
                                span { class: "px-3 py-1.5 rounded-xl bg-rose-50 text-rose-500", "剩余爱心 {hearts_now}/{START_HEARTS}" }
                                span { class: "px-3 py-1.5 rounded-xl bg-amber-50 text-amber-600", "⚡ {xp_now} XP" }
                            }
                            div { class: "flex flex-wrap justify-center gap-2",
                                button {
                                    class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold border-b-4 border-[#46a302]",
                                    onclick: move |_| {
                                        audio::stop();
                                        on_exit.call(());
                                    },
                                    "返回地图"
                                }
                                button {
                                    class: "px-5 py-2.5 rounded-2xl bg-white border-2 border-slate-200 text-slate-600 font-extrabold",
                                    onclick: move |_| {
                                        let mut c = ctx_restart_again.clone();
                                        c.restart();
                                    },
                                    "再玩一次"
                                }
                            }
                        }
                    }
                }
            }

            div { class: "text-xs font-bold text-slate-400 text-center",
                "试玩版：只做了拼音岛 1 张地图、2 只怪和 1 个终点，暂时没有跳跃物理。"
            }
        }
    }
}

fn set_fill(ctx: &CanvasRenderingContext2d, color: &str) {
    ctx.set_fill_style(&JsValue::from_str(color));
}

fn set_stroke(ctx: &CanvasRenderingContext2d, color: &str) {
    ctx.set_stroke_style(&JsValue::from_str(color));
}

fn rrect(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    let half_pi = std::f64::consts::FRAC_PI_2;
    let pi = std::f64::consts::PI;
    ctx.begin_path();
    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    let _ = ctx.arc(x + w - r, y + r, r, -half_pi, 0.0);
    ctx.line_to(x + w, y + h - r);
    let _ = ctx.arc(x + w - r, y + h - r, r, 0.0, half_pi);
    ctx.line_to(x + r, y + h);
    let _ = ctx.arc(x + r, y + h - r, r, half_pi, pi);
    ctx.line_to(x, y + r);
    let _ = ctx.arc(x + r, y + r, r, pi, pi * 1.5);
    ctx.close_path();
    ctx.fill();
}

fn circle(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64) {
    ctx.begin_path();
    let _ = ctx.arc(x, y, r, 0.0, std::f64::consts::TAU);
    ctx.fill();
}

fn ellipse(ctx: &CanvasRenderingContext2d, x: f64, y: f64, rx: f64, ry: f64) {
    ctx.save();
    let _ = ctx.translate(x, y);
    let _ = ctx.scale(1.0, ry / rx.max(0.001));
    ctx.begin_path();
    let _ = ctx.arc(0.0, 0.0, rx, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.restore();
}

fn emoji(ctx: &CanvasRenderingContext2d, glyph: &str, x: f64, y: f64, size: f64) {
    ctx.set_font(&format!("{size}px serif"));
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    let _ = ctx.fill_text(glyph, x, y);
}

fn label(ctx: &CanvasRenderingContext2d, text: &str, x: f64, y: f64) {
    ctx.set_font("bold 12px sans-serif");
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    set_fill(ctx, "#1e293b");
    let _ = ctx.fill_text(text, x, y);
}

fn wrap_x(x: f64, span: f64) -> f64 {
    ((x % span) + span) % span
}

fn draw(ctx: &CanvasRenderingContext2d, w: &World) {
    let _ = ctx.clear_rect(0.0, 0.0, VIEW_W, VIEW_H);

    let sky = ctx.create_linear_gradient(0.0, 0.0, 0.0, GROUND_Y);
    let _ = sky.add_color_stop(0.0, "#7cc8ff");
    let _ = sky.add_color_stop(0.55, "#c3ecff");
    let _ = sky.add_color_stop(1.0, "#eaffd8");
    ctx.set_fill_style(&sky.into());
    let _ = ctx.fill_rect(0.0, 0.0, VIEW_W, VIEW_H);

    ctx.set_global_alpha(0.35);
    set_fill(ctx, "#fff7c2");
    circle(ctx, 820.0, 78.0, 62.0);
    ctx.set_global_alpha(1.0);
    set_fill(ctx, "#ffe066");
    circle(ctx, 820.0, 78.0, 40.0);

    let clouds = [
        (120.0, 70.0, 1.0),
        (430.0, 118.0, 0.78),
        (760.0, 58.0, 1.12),
        (1060.0, 132.0, 0.9),
        (1420.0, 82.0, 1.02),
    ];
    ctx.set_global_alpha(0.92);
    set_fill(ctx, "#ffffff");
    for (cx, cy, s) in clouds {
        let x = wrap_x(cx - w.cam * 0.22, VIEW_W + 260.0) - 130.0;
        circle(ctx, x, cy, 26.0 * s);
        circle(ctx, x + 30.0 * s, cy - 12.0 * s, 33.0 * s);
        circle(ctx, x + 64.0 * s, cy, 25.0 * s);
        rrect(ctx, x - 8.0 * s, cy, 86.0 * s, 26.0 * s, 13.0 * s);
    }
    ctx.set_global_alpha(1.0);

    let hill_shift = wrap_x(w.cam * 0.45, 520.0);
    let mut hx = -hill_shift - 160.0;
    while hx < VIEW_W + 360.0 {
        set_fill(ctx, "#b6e8b0");
        ctx.begin_path();
        let _ = ctx.arc(hx, GROUND_Y + 40.0, 190.0, std::f64::consts::PI, std::f64::consts::TAU);
        ctx.close_path();
        ctx.fill();
        hx += 520.0;
    }
    let mut hx2 = -wrap_x(w.cam * 0.7 + 180.0, 420.0) - 120.0;
    while hx2 < VIEW_W + 300.0 {
        set_fill(ctx, "#96d992");
        ctx.begin_path();
        let _ = ctx.arc(hx2, GROUND_Y + 46.0, 150.0, std::f64::consts::PI, std::f64::consts::TAU);
        ctx.close_path();
        ctx.fill();
        hx2 += 420.0;
    }

    ctx.save();
    let _ = ctx.translate(-w.cam, 0.0);

    for tx in [250.0, 1010.0, 1740.0] {
        set_fill(ctx, "#8b5e3c");
        rrect(ctx, tx - 9.0, GROUND_Y - 76.0, 18.0, 78.0, 6.0);
        set_fill(ctx, "#4fb84f");
        circle(ctx, tx, GROUND_Y - 118.0, 44.0);
        set_fill(ctx, "#63cc5e");
        circle(ctx, tx - 26.0, GROUND_Y - 92.0, 32.0);
        circle(ctx, tx + 28.0, GROUND_Y - 94.0, 30.0);
        set_fill(ctx, "#7ed957");
        circle(ctx, tx + 6.0, GROUND_Y - 132.0, 22.0);
    }

    for bx in [420.0, 1240.0, 1900.0] {
        set_fill(ctx, "#63cc5e");
        ellipse(ctx, bx, GROUND_Y - 4.0, 46.0, 22.0);
        circle(ctx, bx - 26.0, GROUND_Y - 8.0, 16.0);
        circle(ctx, bx + 24.0, GROUND_Y - 10.0, 18.0);
    }

    let flowers = [
        (150.0, "#ff8fa3"),
        (330.0, "#ffd166"),
        (610.0, "#c084fc"),
        (900.0, "#ff8fa3"),
        (1160.0, "#ffd166"),
        (1600.0, "#c084fc"),
        (1860.0, "#ff8fa3"),
    ];
    for (fx, color) in flowers {
        set_stroke(ctx, "#3f9e46");
        ctx.set_line_width(2.0);
        ctx.begin_path();
        ctx.move_to(fx, GROUND_Y - 2.0);
        ctx.line_to(fx, GROUND_Y - 18.0);
        ctx.stroke();
        set_fill(ctx, color);
        circle(ctx, fx, GROUND_Y - 22.0, 6.0);
        set_fill(ctx, "#fff3b0");
        circle(ctx, fx, GROUND_Y - 22.0, 2.5);
    }

    set_fill(ctx, "#8b5e3c");
    let _ = ctx.fill_rect(0.0, GROUND_Y + 14.0, WORLD_W, VIEW_H);
    set_fill(ctx, "#a9744a");
    let _ = ctx.fill_rect(0.0, GROUND_Y + 34.0, WORLD_W, VIEW_H);
    set_fill(ctx, "#58cc02");
    let _ = ctx.fill_rect(0.0, GROUND_Y, WORLD_W, 16.0);
    set_fill(ctx, "#7ee05a");
    let _ = ctx.fill_rect(0.0, GROUND_Y, WORLD_W, 6.0);

    let goal_open = w.alive_monsters() == 0;
    ctx.set_global_alpha(if goal_open { 1.0 } else { 0.45 });
    set_fill(ctx, "#8b5e3c");
    rrect(ctx, GOAL_X - 4.0, GROUND_Y - 150.0, 8.0, 152.0, 4.0);
    set_fill(ctx, if goal_open { "#ffd166" } else { "#cbd5e1" });
    ctx.begin_path();
    ctx.move_to(GOAL_X + 4.0, GROUND_Y - 148.0);
    ctx.line_to(GOAL_X + 78.0, GROUND_Y - 124.0);
    ctx.line_to(GOAL_X + 4.0, GROUND_Y - 100.0);
    ctx.close_path();
    ctx.fill();
    emoji(ctx, "🏁", GOAL_X + 30.0, GROUND_Y - 96.0, 34.0);
    set_fill(ctx, "#ffffff");
    rrect(ctx, GOAL_X - 44.0, GROUND_Y - 184.0, 96.0, 26.0, 12.0);
    label(ctx, if goal_open { "🏁 终点" } else { "🔒 先打败小怪" }, GOAL_X + 4.0, GROUND_Y - 171.0);
    ctx.set_global_alpha(1.0);

    for (i, m) in w.monsters.iter().enumerate() {
        if m.alive || m.dying > 0.0 {
            let bob = (w.t * 3.0 + i as f64 * 1.7).sin() * 5.0;
            let mut my = GROUND_Y - 38.0 + bob;
            ctx.set_global_alpha(if m.dying > 0.0 { m.dying / 0.6 } else { 1.0 });
            if m.dying > 0.0 {
                my -= (0.6 - m.dying) * 70.0;
            }
            set_fill(ctx, "#1e293b");
            ctx.set_global_alpha(0.16 * if m.dying > 0.0 { m.dying / 0.6 } else { 1.0 });
            ellipse(ctx, m.x, GROUND_Y + 2.0, 30.0, 8.0);
            ctx.set_global_alpha(if m.dying > 0.0 { m.dying / 0.6 } else { 1.0 });
            emoji(ctx, m.emoji, m.x, my, 58.0);
            if m.alive {
                let tag = format!("{} {}", m.emoji, m.name);
                let w_tag = 28.0 + m.name.chars().count() as f64 * 12.0;
                ctx.set_global_alpha(0.9);
                set_fill(ctx, "#ffffff");
                rrect(ctx, m.x - w_tag / 2.0, my - 66.0, w_tag, 24.0, 12.0);
                ctx.set_global_alpha(1.0);
                label(ctx, &tag, m.x, my - 54.0);
            }
            ctx.set_global_alpha(1.0);
        }
    }

    draw_player(ctx, w);
    ctx.restore();
}

fn draw_player(ctx: &CanvasRenderingContext2d, w: &World) {
    let moving = w.left || w.right;
    let bob = if moving { w.walk.sin() * 2.0 } else { (w.t * 2.0).sin() * 1.2 };
    let lunge = if w.attack_t > 0.0 { w.facing * 16.0 } else { 0.0 };
    let shake = if w.hurt_t > 0.0 { (w.hurt_t * 40.0).sin() * 3.0 } else { 0.0 };
    let x = w.px + lunge + shake;
    let feet = GROUND_Y - 1.0;
    let f = w.facing;

    set_fill(ctx, "#1e293b");
    ctx.set_global_alpha(0.18);
    ellipse(ctx, w.px, feet + 2.0, 24.0, 7.0);
    ctx.set_global_alpha(1.0);

    let step = if moving { (w.walk).sin() * 7.0 } else { 0.0 };
    set_fill(ctx, "#2f5d9e");
    rrect(ctx, x - 11.0, feet - 20.0 + step.abs() * 0.2, 9.0, 20.0, 4.0);
    rrect(ctx, x + 2.0 - step * 0.3, feet - 20.0, 9.0, 20.0, 4.0);
    set_fill(ctx, "#1e293b");
    rrect(ctx, x - 13.0, feet - 4.0, 12.0, 5.0, 2.0);
    rrect(ctx, x + 1.0 - step * 0.3, feet - 4.0, 12.0, 5.0, 2.0);

    let body_y = feet - 60.0 + bob;
    set_fill(ctx, "#58cc02");
    rrect(ctx, x - 17.0, body_y, 34.0, 42.0, 13.0);
    set_fill(ctx, "#46a302");
    rrect(ctx, x - 17.0, body_y + 34.0, 34.0, 8.0, 4.0);
    set_fill(ctx, "#ffffff");
    rrect(ctx, x - 4.0, body_y + 8.0, 8.0, 18.0, 4.0);

    set_fill(ctx, "#ffe0bd");
    circle(ctx, x + f * 22.0, body_y + 20.0, 7.0);
    circle(ctx, x - f * 22.0, body_y + 20.0, 7.0);

    let head_y = body_y - 18.0;
    set_fill(ctx, "#ffe0bd");
    circle(ctx, x, head_y, 18.0);
    set_fill(ctx, "#4a3728");
    ctx.begin_path();
    let _ = ctx.arc(x, head_y - 2.0, 18.5, std::f64::consts::PI, std::f64::consts::TAU);
    ctx.close_path();
    ctx.fill();
    set_fill(ctx, "#1e293b");
    circle(ctx, x - 6.0 + f * 2.0, head_y + 1.0, 2.4);
    circle(ctx, x + 6.0 + f * 2.0, head_y + 1.0, 2.4);
    set_stroke(ctx, "#b45309");
    ctx.set_line_width(2.0);
    ctx.begin_path();
    let _ = ctx.arc(x + f * 2.0, head_y + 6.0, 5.0, 0.15, std::f64::consts::PI - 0.15);
    ctx.stroke();

    set_fill(ctx, "#1cb0f6");
    rrect(ctx, x - 19.0, head_y - 24.0, 38.0, 12.0, 6.0);
    rrect(ctx, x + if f > 0.0 { 12.0 } else { -30.0 }, head_y - 21.0, 18.0, 6.0, 3.0);

    if w.attack_t > 0.0 {
        let prog = 1.0 - w.attack_t / 0.55;
        set_stroke(ctx, "#ffffff");
        ctx.set_line_width(5.0);
        ctx.begin_path();
        let _ = ctx.arc(x, body_y + 16.0, 34.0 + prog * 22.0, -0.9, 0.9);
        ctx.stroke();
        emoji(ctx, "⚔️", x + f * 48.0, body_y + 8.0 - prog * 6.0, 40.0);
    }

    if w.hurt_t > 0.0 {
        emoji(ctx, "💥", x, body_y - 34.0, 26.0);
    }
}

use std::collections::{BTreeMap, BTreeSet};

use edu_quest_core::{Lesson, Question, Subject};
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

pub const QUEST_KEY: &str = "starsprout_quest_v2";
/// 旧版按学科节点下标存的进度；首次加载时迁移为关卡 id 进度。
pub const LEGACY_QUEST_KEY: &str = "starsprout_quest_v1";
/// 通关正确率线：普通关卡与 Boss 关都要达到 80%。
pub const PASS_ACCURACY: u8 = 80;
/// 每段 8 关，段末为 Boss 综合挑战。
pub const NODES_PER_SEGMENT: usize = 8;
/// Boss 关题目数量。
pub const BOSS_QUESTIONS: usize = 10;

#[derive(Debug, Clone, Copy)]
pub struct WorldMeta {
    pub subject: Subject,
    pub name: &'static str,
    pub emoji: &'static str,
    pub tagline: &'static str,
    /// 世界地图头图的渐变底色（Tailwind gradient-from 片段）。
    pub card_class: &'static str,
}

pub const WORLDS: [WorldMeta; 4] = [
    WorldMeta {
        subject: Subject::Pinyin,
        name: "拼音岛",
        emoji: "🏝️",
        tagline: "拼读音节，闯过声调海岸",
        card_class: "from-sky-400 via-cyan-400 to-teal-300",
    },
    WorldMeta {
        subject: Subject::Chinese,
        name: "汉字森林",
        emoji: "🌳",
        tagline: "识字读诗，穿过古诗密林",
        card_class: "from-emerald-400 via-lime-400 to-green-300",
    },
    WorldMeta {
        subject: Subject::English,
        name: "英语城堡",
        emoji: "🏰",
        tagline: "听读单词，登上单词塔楼",
        card_class: "from-violet-400 via-purple-400 to-fuchsia-300",
    },
    WorldMeta {
        subject: Subject::Math,
        name: "数学王国",
        emoji: "🔢",
        tagline: "推理计算，攻克数字迷宫",
        card_class: "from-amber-400 via-orange-400 to-yellow-300",
    },
];

pub fn world_meta(subject: Subject) -> &'static WorldMeta {
    WORLDS
        .iter()
        .find(|world| world.subject == subject)
        .unwrap_or(&WORLDS[0])
}

pub fn subject_key(subject: Subject) -> &'static str {
    match subject {
        Subject::Pinyin => "pinyin",
        Subject::Chinese => "chinese",
        Subject::English => "english",
        Subject::Math => "math",
    }
}

/// 英语新学习路径（P1 字母启蒙 + P2 CVC 拼读 + P4 高频词）的关卡 ID 前缀，源文件 english_path.json。
pub const ENGLISH_PATH_PREFIX: &str = "english_path_";

/// 数学王国新课标学习路径新增关卡的 ID 前缀，源文件 math_path.json。
pub const MATH_PATH_PREFIX: &str = "math_path_";

/// 语文现代文短文阅读理解新增关卡的 ID 前缀，源文件 chinese_reading.json。
pub const CHINESE_READING_PREFIX: &str = "chinese_reading_";

/// 英语学习路径的关卡顺序：P1 字母启蒙 → P2 CVC → P3 拼读进阶 → P4 高频词
/// → Level A 绘本（story 01–04）→ Level B（story 05–08）→ Level C（story 09–12）
/// → 对话补全（talk）→ 读短文回答问题（read）。同阶段按关卡编号排序。
fn english_path_rank(id: &str) -> (u8, u32) {
    let number = id
        .rsplit('_')
        .next()
        .and_then(|n| n.parse::<u32>().ok())
        .unwrap_or(0);
    let stage = if id.starts_with("english_path_p1_") {
        0
    } else if id.starts_with("english_path_p2_") {
        1
    } else if id.starts_with("english_path_p3_") {
        2
    } else if id.starts_with("english_path_p4_") {
        3
    } else if id.starts_with("english_path_story_") {
        if number <= 4 {
            4
        } else if number <= 8 {
            5
        } else {
            6
        }
    } else if id.starts_with("english_path_talk_") {
        7
    } else if id.starts_with("english_path_read_") {
        8
    } else {
        9
    };
    (stage, number)
}

/// 按 g1_s1 → g6_s2 的顺序取出某学科 12 册题库里的全部旧关卡。
fn base_lessons(all: &[Lesson], subject: Subject) -> Vec<Lesson> {
    let mut out: Vec<Lesson> = all
        .iter()
        .filter(|lesson| {
            let is_aux = (subject == Subject::English
                && lesson.id.starts_with(ENGLISH_PATH_PREFIX))
                || (subject == Subject::Chinese
                    && lesson.id.starts_with(CHINESE_READING_PREFIX));
            lesson.subject == subject && !is_aux
        })
        .cloned()
        .collect();
    // 数学王国按新课标路径的 path_order 排序（缺省时退回年级/学期）；其他学科按年级/学期稳定排序。
    if subject == Subject::Math {
        out.sort_by_key(|lesson| {
            (
                lesson.path_order.unwrap_or(u32::MAX),
                lesson.grade,
                lesson.semester,
            )
        });
    } else {
        out.sort_by_key(|lesson| (lesson.grade, lesson.semester));
    }
    out
}

/// 动态生成一张世界地图的全部关卡：
/// - 英语城堡：新学习路径（P1 字母启蒙 → P2 → P3 → P4 → 绘本 Level A/B/C → 对话补全 → 读短文）在前，12 册英语关 24 关在后；
/// - 汉字森林：学段一 240 关（16 个认字单元 + 8 个写字单元）在前，12 册语文关 24 关居中，
///   现代文短文阅读 8 关排在语文 24 关之后，
///   学段二 170 关（9 个认字单元 + 8 个写字单元）、学段三 140 关（5 个认字单元 + 9 个写字单元）依次接在后面；
/// - 数学王国：12 册数学关 24 关（重写为课标内容）与 math_path.json 新增 16 关按 path_order 组成 40 关新路径；
/// - 拼音岛：12 册拼音关卡全部列入。
pub fn world_lessons_with(
    all: &[Lesson],
    subject: Subject,
    hanzi_lessons: &[Lesson],
) -> Vec<Lesson> {
    let old = base_lessons(all, subject);
    match subject {
        Subject::English => {
            let mut path: Vec<Lesson> = all
                .iter()
                .filter(|lesson| lesson.id.starts_with(ENGLISH_PATH_PREFIX))
                .cloned()
                .collect();
            path.sort_by_key(|lesson| english_path_rank(&lesson.id));
            path.extend(old);
            path
        }
        Subject::Chinese => {
            // 学段一在前；12 册语文关居中；现代文短文阅读接在语文 24 关之后；
            // 学段二、学段三依次接在后面，已有学段关与语文关的关卡 id 不变。
            let mut reading: Vec<Lesson> = all
                .iter()
                .filter(|lesson| {
                    lesson.subject == Subject::Chinese
                        && lesson.id.starts_with(CHINESE_READING_PREFIX)
                })
                .cloned()
                .collect();
            reading.sort_by(|a, b| a.id.cmp(&b.id));
            let mut out: Vec<Lesson> = hanzi_lessons
                .iter()
                .filter(|lesson| {
                    !lesson.id.starts_with("hanzi_s2_") && !lesson.id.starts_with("hanzi_s3_")
                })
                .cloned()
                .collect();
            out.extend(old);
            out.extend(reading);
            out.extend(
                hanzi_lessons
                    .iter()
                    .filter(|lesson| lesson.id.starts_with("hanzi_s2_"))
                    .cloned(),
            );
            out.extend(
                hanzi_lessons
                    .iter()
                    .filter(|lesson| lesson.id.starts_with("hanzi_s3_"))
                    .cloned(),
            );
            out
        }
        _ => old,
    }
}

pub fn world_lessons(all: &[Lesson], subject: Subject) -> Vec<Lesson> {
    world_lessons_with(all, subject, &[])
}

pub fn segment_count(total_nodes: usize) -> usize {
    if total_nodes == 0 {
        0
    } else {
        (total_nodes + NODES_PER_SEGMENT - 1) / NODES_PER_SEGMENT
    }
}

pub fn segment_of(node_index: usize) -> usize {
    node_index / NODES_PER_SEGMENT
}

/// 某段在总关卡数范围内的 [start, end)。最后一段不满 8 关时按实际长度截断。
pub fn segment_range_total(segment: usize, total_nodes: usize) -> (usize, usize) {
    let start = segment * NODES_PER_SEGMENT;
    let end = ((segment + 1) * NODES_PER_SEGMENT).min(total_nodes);
    (start.min(total_nodes), end)
}

pub fn segment_range(segment: usize) -> (usize, usize) {
    segment_range_total(segment, (segment + 1) * NODES_PER_SEGMENT)
}

/// 每段最后一关（第 8/16/24… 关；末段不足 8 关时取该段最后一关）是 Boss 关。
pub fn is_boss(node_index: usize, total_nodes: usize) -> bool {
    if total_nodes == 0 || node_index >= total_nodes {
        return false;
    }
    let (_, end) = segment_range_total(segment_of(node_index), total_nodes);
    node_index + 1 == end
}

pub fn boss_id(subject: Subject, segment: usize) -> String {
    format!("quest_boss_{}_seg{}", subject_key(subject), segment + 1)
}

/// 关卡的稳定进度 key：普通关直接用题库关卡 id，Boss 关用段号生成稳定 id。
pub fn world_node_id(subject: Subject, lessons: &[Lesson], node_index: usize) -> Option<String> {
    if node_index >= lessons.len() {
        return None;
    }
    if is_boss(node_index, lessons.len()) {
        Some(boss_id(subject, segment_of(node_index)))
    } else {
        lessons.get(node_index).map(|lesson| lesson.id.clone())
    }
}

/// 随机整数 [0, n)。
pub fn rand_below(n: usize) -> usize {
    if n == 0 {
        0
    } else {
        ((js_sys::Math::random() * n as f64).floor() as usize).min(n - 1)
    }
}

/// 生成某段（最多 8 关）的 Boss 综合挑战：本段每关先各抽 1 题，再随机补满 10 题并乱序。
/// `lessons` 是整张世界地图的关卡列表（含新路径/汉字森林动态关）。
pub fn build_boss_lesson(
    subject: Subject,
    segment: usize,
    lessons: &[Lesson],
    rng: impl FnMut(usize) -> usize,
) -> Option<Lesson> {
    let (start, end) = segment_range_total(segment, lessons.len());
    let seg = lessons.get(start..end)?;
    build_boss_lesson_from_segment(subject, segment, seg, rng)
}

/// 由本段关卡切片生成 Boss 综合挑战（地图节点用渲染时的快照抽题，避免异步字表导致列表变化）。
pub fn build_boss_lesson_from_segment(
    subject: Subject,
    segment: usize,
    seg: &[Lesson],
    mut rng: impl FnMut(usize) -> usize,
) -> Option<Lesson> {
    if seg.is_empty() {
        return None;
    }

    let mut pools: Vec<Vec<Question>> = seg
        .iter()
        .map(|lesson| lesson.questions.clone())
        .collect();
    let mut questions: Vec<Question> = Vec::new();

    // 每关先各抽 1 题。
    for pool in pools.iter_mut() {
        if !pool.is_empty() {
            let pick = rng(pool.len()) % pool.len();
            questions.push(pool.remove(pick));
        }
    }

    // 补到 10 题：优先给还没多抽过的关卡，避免题目过度集中。
    let mut extra_used = vec![false; seg.len()];
    while questions.len() < BOSS_QUESTIONS {
        let candidates: Vec<usize> = pools
            .iter()
            .enumerate()
            .filter(|(_, pool)| !pool.is_empty())
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            break;
        }
        let fresh: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|&i| !extra_used[i])
            .collect();
        let pool_choices = if fresh.is_empty() { candidates } else { fresh };
        let idx = pool_choices[rng(pool_choices.len()) % pool_choices.len()];
        extra_used[idx] = true;
        let pool = &mut pools[idx];
        let pick = rng(pool.len()) % pool.len();
        questions.push(pool.remove(pick));
    }

    let count = questions.len();
    for i in (1..count).rev() {
        let j = rng(i + 1) % (i + 1);
        questions.swap(i, j);
    }

    let first = &seg[0];
    let segment_len = seg.len();
    let subtitle = if segment_len >= NODES_PER_SEGMENT {
        format!(
            "从本段 8 关各抽 1–2 题，共 {BOSS_QUESTIONS} 题，正确率 ≥{PASS_ACCURACY}% 击败 Boss"
        )
    } else {
        format!(
            "从本段 {} 关抽题，共 {BOSS_QUESTIONS} 题，正确率 ≥{PASS_ACCURACY}% 击败 Boss",
            segment_len
        )
    };
    Some(Lesson {
        id: format!("quest_boss_{}_{}", subject_key(subject), segment + 1),
        subject,
        grade: first.grade,
        semester: first.semester,
        title: format!("Boss 综合挑战 · 第 {} 段", segment + 1),
        subtitle,
        xp: 80,
        path_order: None,
        questions,
    })
}

/// 一张世界地图的闯关进度：按稳定关卡 id（题库关卡 id / Boss 段 id）记录。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorldProgress {
    /// 每关历史最佳首次作答正确率。
    #[serde(default)]
    pub best: BTreeMap<String, u8>,
    /// 已通过（正确率 ≥80%）的关卡 id。
    #[serde(default)]
    pub passed: Vec<String>,
}

impl WorldProgress {
    pub fn is_passed(&self, node_id: &str) -> bool {
        self.passed.iter().any(|id| id == node_id)
    }

    /// 第一关与已通过关卡可直接进入；其余关卡需前一关通过才解锁。
    pub fn is_unlocked(&self, subject: Subject, lessons: &[Lesson], node_index: usize) -> bool {
        if node_index >= lessons.len() {
            return false;
        }
        if node_index == 0 {
            return true;
        }
        if world_node_id(subject, lessons, node_index)
            .is_some_and(|id| self.is_passed(&id))
        {
            return true;
        }
        world_node_id(subject, lessons, node_index - 1).is_some_and(|id| self.is_passed(&id))
    }

    pub fn best_accuracy(&self, node_id: &str) -> Option<u8> {
        self.best.get(node_id).copied()
    }

    pub fn passed_count(&self) -> usize {
        self.passed.len()
    }

    pub fn boss_defeated(&self, subject: Subject, segment: usize) -> bool {
        self.is_passed(&boss_id(subject, segment))
    }

    pub fn defeated_bosses(&self, subject: Subject, total_nodes: usize) -> usize {
        (0..segment_count(total_nodes))
            .filter(|&segment| self.boss_defeated(subject, segment))
            .count()
    }

    /// 下一个可挑战的关卡下标；全部通过时返回 None。
    pub fn next_node(&self, subject: Subject, lessons: &[Lesson]) -> Option<usize> {
        (0..lessons.len()).find(|&i| {
            let passed = world_node_id(subject, lessons, i).is_some_and(|id| self.is_passed(&id));
            !passed && self.is_unlocked(subject, lessons, i)
        })
    }

    pub fn segment_has_passed(
        &self,
        subject: Subject,
        lessons: &[Lesson],
        segment: usize,
    ) -> bool {
        let (start, end) = segment_range_total(segment, lessons.len());
        (start..end).any(|i| {
            world_node_id(subject, lessons, i).is_some_and(|id| self.is_passed(&id))
        })
    }

    /// 可见段数：第 1 段始终可见；击败当前段 Boss 才让下一段出现；
    /// 若旧进度已落到后面的段，则把包含旧进度的段也保持可见。
    pub fn revealed_segments(&self, subject: Subject, lessons: &[Lesson]) -> usize {
        let total_segments = segment_count(lessons.len());
        if total_segments == 0 {
            return 0;
        }
        let mut revealed = 1usize;
        for segment in 0..total_segments {
            if self.segment_has_passed(subject, lessons, segment) {
                revealed = revealed.max(segment + 1);
            }
        }
        while revealed < total_segments && self.boss_defeated(subject, revealed - 1) {
            revealed += 1;
        }
        revealed.min(total_segments)
    }

    /// 记录一次闯关结果，返回本次是否首次通关。
    pub fn record_result(&mut self, node_id: &str, accuracy: u8) -> bool {
        let entry = self.best.entry(node_id.to_string()).or_insert(0);
        if accuracy > *entry {
            *entry = accuracy;
        }
        if accuracy >= PASS_ACCURACY && !self.is_passed(node_id) {
            self.passed.push(node_id.to_string());
            self.passed.sort();
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestStore {
    #[serde(default)]
    pub worlds: BTreeMap<String, WorldProgress>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct LegacyWorld {
    #[serde(default)]
    best: BTreeMap<String, u8>,
    #[serde(default)]
    passed: Vec<usize>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct LegacyStore {
    #[serde(default)]
    worlds: BTreeMap<String, LegacyWorld>,
}

impl QuestStore {
    pub fn load() -> Self {
        LocalStorage::get(QUEST_KEY).unwrap_or_default()
    }

    /// 读取新进度；新进度不存在时尝试把 v1 的下标进度迁移成关卡 id 进度。
    pub fn load_or_migrate(all: &[Lesson]) -> Self {
        if let Ok(store) = LocalStorage::get::<QuestStore>(QUEST_KEY) {
            return store;
        }
        if let Ok(legacy) = LocalStorage::get::<LegacyStore>(LEGACY_QUEST_KEY) {
            let store = Self::from_legacy(legacy, all);
            store.save();
            return store;
        }
        Self::default()
    }

    pub fn save(&self) {
        let _ = LocalStorage::set(QUEST_KEY, self);
    }

    /// 清掉某个关卡的已通过状态与最佳成绩（重置关卡用）。
    pub fn clear_node(&mut self, subject: Subject, node_id: &str) {
        if let Some(world) = self.worlds.get_mut(subject_key(subject)) {
            world.best.remove(node_id);
            world.passed.retain(|id| id != node_id);
        }
    }

    pub fn world(&self, subject: Subject) -> WorldProgress {
        self.worlds
            .get(subject_key(subject))
            .cloned()
            .unwrap_or_default()
    }

    /// 记录一次闯关结果并返回本次是否首次通关（调用方负责 save）。
    pub fn record_result(&mut self, subject: Subject, node_id: &str, accuracy: u8) -> bool {
        self.worlds
            .entry(subject_key(subject).to_string())
            .or_default()
            .record_result(node_id, accuracy)
    }

    /// 复刻旧版 world_lessons 在 v1 时的节点顺序，用于把旧下标映射回题库关卡 id。
    fn legacy_world_lessons(all: &[Lesson], subject: Subject) -> Vec<Lesson> {
        let mut out: Vec<Lesson> = all
            .iter()
            .filter(|lesson| {
                lesson.subject == subject
                    && !(subject == Subject::Math && lesson.id.starts_with(MATH_PATH_PREFIX))
            })
            .cloned()
            .collect();
        out.sort_by_key(|lesson| (lesson.grade, lesson.semester));
        if subject == Subject::English {
            let mut path: Vec<Lesson> = all
                .iter()
                .filter(|lesson| lesson.id.starts_with(ENGLISH_PATH_PREFIX))
                .cloned()
                .collect();
            if !path.is_empty() {
                path.truncate(24);
                let remaining = 24usize.saturating_sub(path.len());
                let skip = out.len().saturating_sub(remaining);
                path.extend(out.into_iter().skip(skip).take(remaining));
                return path;
            }
        }
        out
    }

    fn from_legacy(legacy: LegacyStore, all: &[Lesson]) -> Self {
        let mut store = Self::default();
        for subject in [
            Subject::Pinyin,
            Subject::Chinese,
            Subject::English,
            Subject::Math,
        ] {
            let Some(old) = legacy.worlds.get(subject_key(subject)) else {
                continue;
            };
            let legacy_lessons = Self::legacy_world_lessons(all, subject);
            let legacy_total = legacy_lessons.len();
            let mut progress = store
                .worlds
                .entry(subject_key(subject).to_string())
                .or_default();
            let mut indices: BTreeSet<usize> = old.passed.iter().copied().collect();
            for key in old.best.keys() {
                if let Ok(idx) = key.parse::<usize>() {
                    indices.insert(idx);
                }
            }
            for idx in indices {
                if idx >= legacy_total {
                    continue;
                }
                let node_id = if is_boss(idx, legacy_total) {
                    boss_id(subject, segment_of(idx))
                } else {
                    legacy_lessons[idx].id.clone()
                };
                let acc = old
                    .best
                    .get(&idx.to_string())
                    .copied()
                    .unwrap_or(PASS_ACCURACY);
                let entry = progress.best.entry(node_id.clone()).or_insert(0);
                if acc > *entry {
                    *entry = acc;
                }
                if old.passed.contains(&idx) || acc >= PASS_ACCURACY {
                    if !progress.is_passed(&node_id) {
                        progress.passed.push(node_id);
                    }
                }
            }
            progress.passed.sort();
        }
        store
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use edu_quest_core::load_lessons_from_json;

    const RAW: &str = include_str!("../../../assets/curriculum/g1_s1.json");

    fn sample_lessons() -> Vec<Lesson> {
        load_lessons_from_json(RAW).unwrap()
    }

    fn synthetic_world(subject: Subject, count: usize) -> Vec<Lesson> {
        let base = sample_lessons()
            .into_iter()
            .find(|lesson| lesson.subject == subject)
            .unwrap();
        (0..count)
            .map(|i| {
                let mut cloned = base.clone();
                cloned.id = format!("{}_{i}", subject_key(subject));
                cloned.grade = 1 + (i / 2) as u8;
                cloned.semester = 1 + (i % 2) as u8;
                for q in &mut cloned.questions {
                    q.node_id = cloned.id.clone();
                }
                cloned
            })
            .collect()
    }

    #[test]
    fn boss_draws_ten_questions_covering_eight_levels() {
        let all = synthetic_world(Subject::Pinyin, 8);
        let mut counter = 0usize;
        let lesson = build_boss_lesson(Subject::Pinyin, 0, &all, |n| {
            counter = (counter * 7 + 3 + n) % 97;
            counter % n.max(1)
        })
        .unwrap();
        assert_eq!(lesson.questions.len(), BOSS_QUESTIONS);
        let mut per_level: BTreeMap<&str, usize> = BTreeMap::new();
        for q in &lesson.questions {
            *per_level.entry(q.node_id.as_str()).or_insert(0) += 1;
        }
        assert_eq!(per_level.len(), NODES_PER_SEGMENT);
        assert!(per_level.values().all(|&c| (1..=2).contains(&c)));
    }

    #[test]
    fn english_path_orders_level_b_after_level_a() {
        assert!(
            english_path_rank("english_path_p4_12") < english_path_rank("english_path_story_01")
        );
        assert!(
            english_path_rank("english_path_story_04") < english_path_rank("english_path_story_05")
        );
        assert!(
            english_path_rank("english_path_story_08") < english_path_rank("english_path_story_09")
        );
        assert!(
            english_path_rank("english_path_story_12") < english_path_rank("english_path_talk_01")
        );
        assert!(
            english_path_rank("english_path_talk_04") < english_path_rank("english_path_read_01")
        );
        assert!(
            english_path_rank("english_path_read_04") < english_path_rank("english_path_p5_01")
        );
    }

    #[test]
    fn english_world_places_level_c_talk_and_reading_before_old_banks() {
        const BANKS: [&str; 5] = [
            include_str!("../../../assets/curriculum/english_path.json"),
            include_str!("../../../assets/curriculum/english_path_p3.json"),
            include_str!("../../../assets/curriculum/english_path_story.json"),
            include_str!("../../../assets/curriculum/english_path_talk.json"),
            include_str!("../../../assets/curriculum/english_path_read.json"),
        ];
        let mut all: Vec<Lesson> = BANKS
            .iter()
            .flat_map(|raw| load_lessons_from_json(raw).unwrap())
            .collect();
        assert_eq!(all.len(), 56);
        let old = sample_lessons();
        let english_old: Vec<Lesson> = old
            .iter()
            .filter(|lesson| lesson.subject == Subject::English)
            .cloned()
            .collect();
        while all
            .iter()
            .filter(|l| l.subject == Subject::English && !l.id.starts_with(ENGLISH_PATH_PREFIX))
            .count()
            < 24
        {
            for lesson in &english_old {
                let idx = all.len();
                let mut cloned = lesson.clone();
                cloned.id = format!("old_{idx}_{}", lesson.id);
                cloned.grade = 1 + (idx % 6) as u8;
                cloned.semester = 1 + (idx % 2) as u8;
                all.push(cloned);
            }
        }
        let world = world_lessons(&all, Subject::English);
        assert_eq!(world.len(), 80);
        assert_eq!(world[36].id, "english_path_story_01");
        assert_eq!(world[44].id, "english_path_story_09");
        assert_eq!(world[47].id, "english_path_story_12");
        assert_eq!(world[48].id, "english_path_talk_01");
        assert_eq!(world[51].id, "english_path_talk_04");
        assert_eq!(world[52].id, "english_path_read_01");
        assert_eq!(world[55].id, "english_path_read_04");
        assert!(!world[56].id.starts_with(ENGLISH_PATH_PREFIX));
        assert_eq!(segment_count(world.len()), 10);
    }

    #[test]
    fn english_world_starts_with_new_path_and_keeps_all_banks() {
        const ENGLISH_PATH: &str = include_str!("../../../assets/curriculum/english_path.json");
        let path = load_lessons_from_json(ENGLISH_PATH).unwrap();
        assert_eq!(path.len(), 26);
        let old = sample_lessons();
        let mut all = path.clone();
        let english_old: Vec<Lesson> = old
            .iter()
            .filter(|lesson| lesson.subject == Subject::English)
            .cloned()
            .collect();
        assert!(!english_old.is_empty());
        while all
            .iter()
            .filter(|l| l.subject == Subject::English && !l.id.starts_with(ENGLISH_PATH_PREFIX))
            .count()
            < 24
        {
            for lesson in &english_old {
                let idx = all.len();
                let mut cloned = lesson.clone();
                cloned.id = format!("old_{idx}_{}", lesson.id);
                cloned.grade = 1 + (idx % 6) as u8;
                cloned.semester = 1 + (idx % 2) as u8;
                all.push(cloned);
            }
        }
        let world = world_lessons(&all, Subject::English);
        let old_count = world.len() - 26;
        assert_eq!(old_count, 24);
        assert_eq!(world.len(), 50);
        assert_eq!(world[0].id, "english_path_p1_01");
        assert_eq!(world[5].id, "english_path_p1_06");
        assert_eq!(world[6].id, "english_path_p1_07");
        assert_eq!(world[7].id, "english_path_p1_08");
        assert_eq!(world[8].id, "english_path_p2_01");
        assert_eq!(world[14].id, "english_path_p4_01");
        assert_eq!(world[15].id, "english_path_p4_02");
        assert_eq!(world[25].id, "english_path_p4_12");
        assert!(!world[26].id.starts_with(ENGLISH_PATH_PREFIX));
        assert_eq!(segment_count(world.len()), 7);
        assert!(is_boss(7, 50) && is_boss(15, 50) && is_boss(23, 50));
        assert!(is_boss(31, 50) && is_boss(39, 50) && is_boss(47, 50));
        assert!(!is_boss(48, 50));
    }

    #[test]
    fn chinese_world_puts_hanzi_unit_before_banks() {
        let mut all = sample_lessons();
        let chinese_old: Vec<Lesson> = all
            .iter()
            .filter(|l| l.subject == Subject::Chinese)
            .cloned()
            .collect();
        while all
            .iter()
            .filter(|l| l.subject == Subject::Chinese)
            .count()
            < 24
        {
            for lesson in &chinese_old {
                let idx = all.len();
                let mut cloned = lesson.clone();
                cloned.id = format!("old_c_{idx}_{}", lesson.id);
                all.push(cloned);
            }
        }
        let hanzi: Vec<Lesson> = (0..10)
            .map(|i| Lesson {
                id: format!("hanzi_s1_u1_l{}", i + 1),
                subject: Subject::Chinese,
                grade: 1,
                semester: 1,
                title: format!("第 {} 关", i + 1),
                subtitle: String::new(),
                xp: 20,
                path_order: None,
                questions: Vec::new(),
            })
            .collect();
        let world = world_lessons_with(&all, Subject::Chinese, &hanzi);
        assert_eq!(world.len(), 34);
        assert!(world[0].id.starts_with("hanzi_s1_u1_"));
        assert!(world[9].id.starts_with("hanzi_s1_u1_"));
        assert!(!world[10].id.starts_with("hanzi_s1_u1_"));
    }

    #[test]
    fn chinese_world_puts_stage2_after_bank_lessons() {
        let all = synthetic_world(Subject::Chinese, 24);
        let base = all[0].clone();
        let mut hanzi: Vec<Lesson> = (0..12)
            .map(|i| {
                let mut lesson = base.clone();
                lesson.id = format!("hanzi_s1_u1_l{}", i + 1);
                lesson
            })
            .collect();
        hanzi.extend((0..10).map(|i| {
            let mut lesson = base.clone();
            lesson.id = format!("hanzi_s2_u1_l{}", i + 1);
            lesson
        }));
        let world = world_lessons_with(&all, Subject::Chinese, &hanzi);
        assert_eq!(world.len(), 46);
        assert!(world[..12].iter().all(|l| l.id.starts_with("hanzi_s1_")));
        assert!(world[12..36]
            .iter()
            .all(|l| !l.id.starts_with("hanzi_s2_") && !l.id.starts_with("hanzi_s1_")));
        assert_eq!(world[36].id, "hanzi_s2_u1_l1");
        assert_eq!(world[45].id, "hanzi_s2_u1_l10");
        // 12 册语文关仍在原来的段位置上（第 2-5 段），段号不漂移。
        assert_eq!(segment_of(12), 1);
        assert_eq!(segment_of(35), 4);
    }

    #[test]
    fn chinese_world_puts_reading_after_bank_lessons_and_before_stage2() {
        const READING: &str = include_str!("../../../assets/curriculum/chinese_reading.json");
        let reading = load_lessons_from_json(READING).unwrap();
        assert_eq!(reading.len(), 8);
        let mut all = synthetic_world(Subject::Chinese, 24);
        all.extend(reading);
        let base = all[0].clone();
        let hanzi: Vec<Lesson> = (0..12)
            .map(|i| {
                let mut lesson = base.clone();
                lesson.id = format!("hanzi_s2_u1_l{}", i + 1);
                lesson
            })
            .collect();
        let world = world_lessons_with(&all, Subject::Chinese, &hanzi);
        assert_eq!(world.len(), 24 + 8 + 12);
        assert!(!world[..24]
            .iter()
            .any(|l| l.id.starts_with(CHINESE_READING_PREFIX)));
        assert_eq!(world[24].id, "chinese_reading_01");
        assert_eq!(world[31].id, "chinese_reading_08");
        assert_eq!(world[32].id, "hanzi_s2_u1_l1");
        // 12 册语文关仍在原来的段位置上（第 1-3 段），段号不漂移。
        assert_eq!(segment_of(0), 0);
        assert_eq!(segment_of(23), 2);
    }

    #[test]
    fn chinese_world_puts_stage3_after_stage2() {
        let all = synthetic_world(Subject::Chinese, 24);
        let base = all[0].clone();
        let mut hanzi: Vec<Lesson> = (0..12)
            .map(|i| {
                let mut lesson = base.clone();
                lesson.id = format!("hanzi_s1_u1_l{}", i + 1);
                lesson
            })
            .collect();
        hanzi.extend((0..10).map(|i| {
            let mut lesson = base.clone();
            lesson.id = format!("hanzi_s2_u1_l{}", i + 1);
            lesson
        }));
        hanzi.extend((0..10).map(|i| {
            let mut lesson = base.clone();
            lesson.id = format!("hanzi_s3_u1_l{}", i + 1);
            lesson
        }));
        let world = world_lessons_with(&all, Subject::Chinese, &hanzi);
        assert_eq!(world.len(), 56);
        assert!(world[..12].iter().all(|l| l.id.starts_with("hanzi_s1_")));
        assert!(world[12..36]
            .iter()
            .all(|l| !l.id.starts_with("hanzi_s1_")
                && !l.id.starts_with("hanzi_s2_")
                && !l.id.starts_with("hanzi_s3_")));
        assert!(world[36..46].iter().all(|l| l.id.starts_with("hanzi_s2_")));
        assert_eq!(world[46].id, "hanzi_s3_u1_l1");
        assert_eq!(world[55].id, "hanzi_s3_u1_l10");
    }

    #[test]
    fn hanzi_unit_nodes_unlock_in_order_and_boss_covers_them() {
        let sample = sample_lessons();
        let base = sample
            .iter()
            .find(|lesson| lesson.subject == Subject::Chinese)
            .unwrap()
            .clone();
        let hanzi: Vec<Lesson> = (0..10)
            .map(|i| {
                let mut lesson = base.clone();
                lesson.id = format!("hanzi_s1_u1_l{}", i + 1);
                for (qi, q) in lesson.questions.iter_mut().enumerate() {
                    q.id = format!("{}_q{:02}", lesson.id, qi + 1);
                    q.node_id = lesson.id.clone();
                }
                lesson
            })
            .collect();
        let world = world_lessons_with(
            &synthetic_world(Subject::Chinese, 24),
            Subject::Chinese,
            &hanzi,
        );
        assert_eq!(world.len(), 34);
        assert_eq!(world[0].id, "hanzi_s1_u1_l1");
        assert_eq!(world[9].id, "hanzi_s1_u1_l10");

        let mut progress = WorldProgress::default();
        assert!(progress.is_unlocked(Subject::Chinese, &world, 0));
        assert!(!progress.is_unlocked(Subject::Chinese, &world, 1));
        for i in 0..7 {
            let node_id = world_node_id(Subject::Chinese, &world, i).unwrap();
            assert!(node_id.starts_with("hanzi_s1_u1_"));
            assert!(progress.record_result(&node_id, 85));
            assert!(progress.is_unlocked(Subject::Chinese, &world, i + 1));
        }
        let boss_node = world_node_id(Subject::Chinese, &world, 7).unwrap();
        assert_eq!(boss_node, boss_id(Subject::Chinese, 0));

        let (start, end) = segment_range_total(0, world.len());
        let seg = world[start..end].to_vec();
        let boss = build_boss_lesson_from_segment(Subject::Chinese, 0, &seg, |n| n % 7).unwrap();
        assert_eq!(boss.questions.len(), BOSS_QUESTIONS);

        assert!(progress.record_result(&boss_node, 80));
        assert!(progress.is_unlocked(Subject::Chinese, &world, 8));
        assert_eq!(progress.revealed_segments(Subject::Chinese, &world), 2);
    }

    #[test]
    fn math_world_orders_by_path_order_and_matches_new_path() {
        let sample = sample_lessons();
        let base = sample
            .iter()
            .find(|lesson| lesson.subject == Subject::Math)
            .unwrap()
            .clone();
        let mut all: Vec<Lesson> = Vec::new();
        // 24 个旧关卡 id 打乱插入，带 path_order。
        for i in 0..24u32 {
            let mut lesson = base.clone();
            lesson.id = format!("old_math_{i:02}");
            lesson.path_order = Some(i * 2 + 1);
            all.push(lesson);
        }
        let path: Vec<Lesson> =
            load_lessons_from_json(include_str!("../../../assets/curriculum/math_path.json")).unwrap();
        assert_eq!(path.len(), 16);
        assert!(path
            .iter()
            .all(|l| l.path_order.is_some() && l.subject == Subject::Math));
        let mut positioned: Vec<Lesson> = path.clone();
        for lesson in positioned.iter_mut() {
            lesson.path_order = Some(lesson.path_order.unwrap() * 2);
        }
        all.extend(positioned);
        let world = world_lessons(&all, Subject::Math);
        assert_eq!(world.len(), 40);
        let orders: Vec<u32> = world.iter().map(|l| l.path_order.unwrap()).collect();
        let mut sorted = orders.clone();
        sorted.sort_unstable();
        assert_eq!(orders, sorted);
        assert_eq!(segment_count(world.len()), 5);
        assert!(is_boss(7, 40) && is_boss(15, 40) && is_boss(39, 40));
        assert!(!is_boss(38, 40));

        let mut progress = WorldProgress::default();
        for i in 0..7 {
            let node_id = world_node_id(Subject::Math, &world, i).unwrap();
            assert!(progress.is_unlocked(Subject::Math, &world, i));
            assert!(progress.record_result(&node_id, 90));
            assert!(progress.is_unlocked(Subject::Math, &world, i + 1));
        }
        let boss_node = world_node_id(Subject::Math, &world, 7).unwrap();
        assert_eq!(boss_node, boss_id(Subject::Math, 0));
        assert!(progress.record_result(&boss_node, 80));
        assert!(progress.is_unlocked(Subject::Math, &world, 8));
        assert_eq!(progress.revealed_segments(Subject::Math, &world), 2);
    }

    #[test]
    fn unlock_requires_previous_pass() {
        let lessons = synthetic_world(Subject::Pinyin, 3);
        let mut progress = WorldProgress::default();
        assert!(progress.is_unlocked(Subject::Pinyin, &lessons, 0));
        assert!(!progress.is_unlocked(Subject::Pinyin, &lessons, 1));
        assert!(!progress.record_result(&lessons[0].id, 79));
        assert_eq!(progress.best_accuracy(&lessons[0].id), Some(79));
        assert!(!progress.is_unlocked(Subject::Pinyin, &lessons, 1));
        assert!(progress.record_result(&lessons[0].id, 80));
        assert!(progress.is_unlocked(Subject::Pinyin, &lessons, 1));
        assert_eq!(progress.next_node(Subject::Pinyin, &lessons), Some(1));
    }

    #[test]
    fn boss_passes_at_eighty_and_unlocks_next_segment() {
        let lessons = synthetic_world(Subject::Pinyin, 10);
        let mut progress = WorldProgress::default();
        for i in 0..7 {
            progress.record_result(&lessons[i].id, 100);
        }
        let boss_node = world_node_id(Subject::Pinyin, &lessons, 7).unwrap();
        assert!(boss_node.starts_with("quest_boss_pinyin_seg1"));
        assert!(progress.is_unlocked(Subject::Pinyin, &lessons, 7));
        assert!(!progress.record_result(&boss_node, 70));
        assert!(!progress.is_unlocked(Subject::Pinyin, &lessons, 8));
        assert_eq!(progress.revealed_segments(Subject::Pinyin, &lessons), 1);
        assert!(progress.record_result(&boss_node, 80));
        assert!(progress.boss_defeated(Subject::Pinyin, 0));
        assert!(progress.is_unlocked(Subject::Pinyin, &lessons, 8));
        assert_eq!(progress.next_node(Subject::Pinyin, &lessons), Some(8));
        assert_eq!(progress.revealed_segments(Subject::Pinyin, &lessons), 2);
    }

    #[test]
    fn non_chinese_worlds_keep_all_bank_lessons_without_hanzi() {
        // 地图渲染只给汉字森林传动态字表；拼音岛 / 英语城堡 / 数学王国不传也能拿到题库关卡。
        let mut all = synthetic_world(Subject::Pinyin, 24);
        all.extend(synthetic_world(Subject::English, 24));
        all.extend(synthetic_world(Subject::Math, 24));
        all.extend(synthetic_world(Subject::Chinese, 24));
        for subject in [Subject::Pinyin, Subject::English, Subject::Math] {
            let world = world_lessons_with(&all, subject, &[]);
            assert_eq!(world.len(), 24, "{subject:?}");
            assert!(world.iter().all(|lesson| lesson.subject == subject));
            assert_eq!(segment_count(world.len()), 3);
            let mut progress = WorldProgress::default();
            assert!(progress.is_unlocked(subject, &world, 0));
            assert_eq!(progress.revealed_segments(subject, &world), 1);
        }
        // 汉字森林：字表未就绪时保留 12 册语文关，字表来了以后排在最前。
        assert_eq!(world_lessons_with(&all, Subject::Chinese, &[]).len(), 24);
        let hanzi = synthetic_world(Subject::Chinese, 2);
        let chinese = world_lessons_with(&all, Subject::Chinese, &hanzi);
        assert_eq!(chinese.len(), 26);
        assert!(chinese[..2].iter().all(|l| l.id.starts_with("chinese_")));
    }

    #[test]
    fn revealed_segments_keep_legacy_progress_visible() {
        let lessons = synthetic_world(Subject::Math, 24);
        let mut progress = WorldProgress::default();
        progress.record_result(&lessons[17].id, 90);
        assert_eq!(progress.revealed_segments(Subject::Math, &lessons), 3);
    }

    #[test]
    fn legacy_index_progress_migrates_to_lesson_ids() {
        let raw = sample_lessons();
        let mut old = raw.clone();
        for i in 0..24 {
            let base = &raw[i % raw.len()];
            let mut cloned = base.clone();
            cloned.subject = Subject::Math;
            cloned.id = format!("old_math_{i}");
            cloned.grade = 1 + (i / 2) as u8;
            cloned.semester = 1 + (i % 2) as u8;
            old.push(cloned);
        }
        let mut legacy_world = LegacyWorld::default();
        legacy_world.best.insert("0".into(), 100);
        legacy_world.best.insert("7".into(), 85);
        legacy_world.passed = vec![0, 7, 10];
        let mut legacy = LegacyStore::default();
        legacy
            .worlds
            .insert(subject_key(Subject::Math).to_string(), legacy_world);
        let store = QuestStore::from_legacy(legacy, &old);
        let math = store.world(Subject::Math);
        let legacy_order = QuestStore::legacy_world_lessons(&old, Subject::Math);
        assert!(math.is_passed(&legacy_order[0].id));
        assert!(math.is_passed(&legacy_order[10].id));
        assert!(math.boss_defeated(Subject::Math, 0));
        assert_eq!(math.best_accuracy(&legacy_order[0].id), Some(100));
    }
}

pub fn active_segment(
    selected: Option<usize>,
    default_segment: usize,
    revealed_segments: usize,
) -> usize {
    if revealed_segments == 0 {
        return 0;
    }
    selected.unwrap_or(default_segment).min(revealed_segments - 1)
}

#[cfg(test)]
mod segment_tests {
    use super::active_segment;

    #[test]
    fn active_segment_defaults_and_clamps_to_revealed() {
        // 新地图：默认第 1 段。
        assert_eq!(active_segment(None, 0, 1), 0);
        // 旧进度落在最后一段：revealed 很大，默认仍显示下一关所在段；手动翻段不超过已揭示范围。
        assert_eq!(active_segment(None, 0, 33), 0);
        assert_eq!(active_segment(Some(4), 0, 33), 4);
        assert_eq!(active_segment(Some(40), 0, 33), 32);
        assert_eq!(active_segment(None, 100, 3), 2);
        assert_eq!(active_segment(Some(1), 0, 0), 0);
    }
}

use std::collections::BTreeMap;

use edu_quest_core::{Lesson, Question, Subject};
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

pub const QUEST_KEY: &str = "starsprout_quest_v1";
/// 通关正确率线：普通关卡与 Boss 关都要达到 80%。
pub const PASS_ACCURACY: u8 = 80;
/// 每段 8 关，第 8/16/24 关为 Boss 综合挑战。
pub const NODES_PER_SEGMENT: usize = 8;
/// 每张世界地图 24 关。
pub const TOTAL_NODES: usize = 24;
/// Boss 关题目数量。
pub const BOSS_QUESTIONS: usize = 10;
/// 每张世界地图分 3 段。
pub const SEGMENTS: usize = 3;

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

/// 英语新学习路径（P2 CVC 拼读 + P4 高频词）的关卡 ID 前缀，源文件 english_path.json。
pub const ENGLISH_PATH_PREFIX: &str = "english_path_";

/// 按 g1_s1 → g6_s2 的顺序取出某学科的全部 24 关。
/// 英语城堡先走英语新学习路径（P2 拼读 + P4 高频词），其余节点沿用旧英语关卡补齐 24 关。
pub fn world_lessons(all: &[Lesson], subject: Subject) -> Vec<Lesson> {
    let mut out: Vec<Lesson> = all
        .iter()
        .filter(|lesson| lesson.subject == subject)
        .cloned()
        .collect();
    // 稳定排序：同学期两关保持题库原有先后顺序。
    out.sort_by_key(|lesson| (lesson.grade, lesson.semester));
    if subject == Subject::English {
        let mut path: Vec<Lesson> = all
            .iter()
            .filter(|lesson| lesson.id.starts_with(ENGLISH_PATH_PREFIX))
            .cloned()
            .collect();
        if !path.is_empty() {
            path.truncate(TOTAL_NODES);
            let remaining = TOTAL_NODES.saturating_sub(path.len());
            let skip = out.len().saturating_sub(remaining);
            path.extend(out.into_iter().skip(skip).take(remaining));
            return path;
        }
    }
    out
}

/// 第 8/16/24 关（下标 7/15/23）是 Boss 综合挑战。
pub fn is_boss(node_index: usize) -> bool {
    (node_index + 1) % NODES_PER_SEGMENT == 0
}

pub fn segment_of(node_index: usize) -> usize {
    node_index / NODES_PER_SEGMENT
}

pub fn segment_range(segment: usize) -> (usize, usize) {
    (
        segment * NODES_PER_SEGMENT,
        (segment + 1) * NODES_PER_SEGMENT,
    )
}

/// 随机整数 [0, n)。
pub fn rand_below(n: usize) -> usize {
    if n == 0 {
        0
    } else {
        ((js_sys::Math::random() * n as f64).floor() as usize).min(n - 1)
    }
}

/// 生成某学科某一段的 Boss 综合挑战：从该段 8 关各抽 1–2 题，凑满 10 题并乱序。
pub fn build_boss_lesson(
    subject: Subject,
    segment: usize,
    all: &[Lesson],
    mut rng: impl FnMut(usize) -> usize,
) -> Option<Lesson> {
    let lessons = world_lessons(all, subject);
    let (start, end) = segment_range(segment);
    let seg = lessons.get(start..end)?;
    if seg.len() < NODES_PER_SEGMENT {
        return None;
    }

    // 8 关先各抽 1 题；再随机挑 2 个不同关卡各多抽 1 题，凑成 10 题。
    let mut extra_levels: Vec<usize> = Vec::new();
    while extra_levels.len() < BOSS_QUESTIONS - NODES_PER_SEGMENT {
        let idx = rng(seg.len()) % seg.len();
        if !extra_levels.contains(&idx) {
            extra_levels.push(idx);
        }
    }

    let mut questions: Vec<Question> = Vec::new();
    for (i, lesson) in seg.iter().enumerate() {
        let take = 1 + extra_levels.iter().filter(|&&e| e == i).count();
        let mut pool: Vec<Question> = lesson.questions.clone();
        for _ in 0..take {
            if pool.is_empty() {
                break;
            }
            let pick = rng(pool.len()) % pool.len();
            questions.push(pool.remove(pick));
        }
    }

    let count = questions.len();
    for i in (1..count).rev() {
        let j = rng(i + 1) % (i + 1);
        questions.swap(i, j);
    }

    let first = &seg[0];
    Some(Lesson {
        id: format!("quest_boss_{}_{}", subject_key(subject), segment + 1),
        subject,
        grade: first.grade,
        semester: first.semester,
        title: format!("Boss 综合挑战 · 第 {} 段", segment + 1),
        subtitle: format!(
            "从本段 8 关各抽 1–2 题，共 {BOSS_QUESTIONS} 题，正确率 ≥{PASS_ACCURACY}% 击败 Boss"
        ),
        xp: 80,
        questions,
    })
}

/// 一张世界地图的闯关进度。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorldProgress {
    /// 每关历史最佳首次作答正确率。
    #[serde(default)]
    pub best: BTreeMap<usize, u8>,
    /// 已通过（正确率 ≥80%）的关卡下标。
    #[serde(default)]
    pub passed: Vec<usize>,
}

impl WorldProgress {
    pub fn is_passed(&self, node_index: usize) -> bool {
        self.passed.contains(&node_index)
    }

    /// 第 1 关默认解锁；后续关卡（含 Boss 与下一段）必须前一关通过才解锁。
    pub fn is_unlocked(&self, node_index: usize) -> bool {
        node_index == 0 || self.is_passed(node_index - 1)
    }

    pub fn best_accuracy(&self, node_index: usize) -> Option<u8> {
        self.best.get(&node_index).copied()
    }

    pub fn passed_count(&self) -> usize {
        self.passed.len()
    }

    pub fn boss_defeated(&self, segment: usize) -> bool {
        let (_, end) = segment_range(segment);
        end <= TOTAL_NODES && self.is_passed(end - 1)
    }

    pub fn defeated_bosses(&self) -> usize {
        (0..SEGMENTS).filter(|&s| self.boss_defeated(s)).count()
    }

    /// 下一个可挑战的关卡下标；全部通过时返回 None。
    pub fn next_node(&self) -> Option<usize> {
        (0..TOTAL_NODES).find(|&i| !self.is_passed(i) && self.is_unlocked(i))
    }

    /// 记录一次闯关结果，返回本次是否首次通关。
    pub fn record_result(&mut self, node_index: usize, accuracy: u8) -> bool {
        let entry = self.best.entry(node_index).or_insert(0);
        if accuracy > *entry {
            *entry = accuracy;
        }
        if accuracy >= PASS_ACCURACY && !self.is_passed(node_index) {
            self.passed.push(node_index);
            self.passed.sort_unstable();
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

impl QuestStore {
    pub fn load() -> Self {
        LocalStorage::get(QUEST_KEY).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = LocalStorage::set(QUEST_KEY, self);
    }

    pub fn world(&self, subject: Subject) -> WorldProgress {
        self.worlds
            .get(subject_key(subject))
            .cloned()
            .unwrap_or_default()
    }

    /// 记录一次闯关结果并返回本次是否首次通关（调用方负责 save）。
    pub fn record_result(&mut self, subject: Subject, node_index: usize, accuracy: u8) -> bool {
        self.worlds
            .entry(subject_key(subject).to_string())
            .or_default()
            .record_result(node_index, accuracy)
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

    #[test]
    fn boss_draws_ten_questions_covering_eight_levels() {
        let base: Vec<Lesson> = sample_lessons()
            .into_iter()
            .filter(|lesson| lesson.subject == Subject::Pinyin)
            .collect();
        assert_eq!(base.len(), 2);
        let mut all = Vec::new();
        for copy in 0..4 {
            for lesson in &base {
                let mut cloned = lesson.clone();
                cloned.id = format!("{}_{copy}", lesson.id);
                for q in &mut cloned.questions {
                    q.node_id = cloned.id.clone();
                }
                all.push(cloned);
            }
        }
        let mut counter = 0usize;
        let lesson = build_boss_lesson(Subject::Pinyin, 0, &all, |n| {
            // 触发 q1 下界和上界的简单测试桩，覆盖随机调用次数。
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
    fn english_world_starts_with_new_path_and_keeps_24_nodes() {
        const ENGLISH_PATH: &str = include_str!("../../../assets/curriculum/english_path.json");
        let path = load_lessons_from_json(ENGLISH_PATH).unwrap();
        assert_eq!(path.len(), 10);
        let old = sample_lessons();
        // 复制旧英语关卡到 24 关，模拟 12 册题库里的英语关卡。
        let mut all = path;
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
        assert_eq!(world.len(), 24);
        assert!(world[0].id.starts_with(ENGLISH_PATH_PREFIX));
        assert!(world[9].id.starts_with(ENGLISH_PATH_PREFIX));
        assert!(!world[10].id.starts_with(ENGLISH_PATH_PREFIX));
        assert!(is_boss(7) && is_boss(15) && is_boss(23));
    }

    #[test]
    fn unlock_requires_previous_pass() {
        let mut progress = WorldProgress::default();
        assert!(progress.is_unlocked(0));
        assert!(!progress.is_unlocked(1));
        assert!(!progress.record_result(0, 79));
        assert_eq!(progress.best_accuracy(0), Some(79));
        assert!(!progress.is_unlocked(1));
        assert!(progress.record_result(0, 80));
        assert!(progress.is_unlocked(1));
        assert_eq!(progress.next_node(), Some(1));
    }

    #[test]
    fn boss_passes_at_eighty_and_unlocks_next_segment() {
        let mut progress = WorldProgress::default();
        for i in 0..7 {
            progress.record_result(i, 100);
        }
        assert!(progress.is_unlocked(7));
        assert!(!progress.record_result(7, 70));
        assert!(!progress.is_unlocked(8));
        assert!(progress.record_result(7, 80));
        assert!(progress.boss_defeated(0));
        assert!(progress.is_unlocked(8));
        assert_eq!(progress.next_node(), Some(8));
    }
}

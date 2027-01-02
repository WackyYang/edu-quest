use serde::{Deserialize, Serialize};

/// 每日挑战每场抽题数量。
pub const CHALLENGE_QUESTIONS: usize = 10;
/// 每日挑战星级阈值：首次作答正确率 ≥90% 三星、≥70% 两星，其余一星。
pub const THREE_STAR_ACCURACY: u8 = 90;
pub const TWO_STAR_ACCURACY: u8 = 70;

pub fn challenge_stars(accuracy: u8) -> u8 {
    if accuracy >= THREE_STAR_ACCURACY {
        3
    } else if accuracy >= TWO_STAR_ACCURACY {
        2
    } else {
        1
    }
}

/// 每日挑战的持久化记录：今天是否已完成、最近成绩与连续挑战天数。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyChallengeRecord {
    /// 最近一次完成挑战的日期（YYYY-MM-DD），等于今天即表示今天已完成。
    #[serde(default)]
    pub last_date: String,
    /// 当前连续挑战天数；断一天后在下次完成时重新从 1 开始。
    #[serde(default)]
    pub streak: u32,
    /// 历史最长连续挑战天数。
    #[serde(default)]
    pub longest_streak: u32,
    #[serde(default)]
    pub last_total: u32,
    #[serde(default)]
    pub last_correct: u32,
    #[serde(default)]
    pub last_accuracy: u8,
    #[serde(default)]
    pub last_stars: u8,
    #[serde(default)]
    pub best_stars: u8,
}

/// 一场每日挑战的结算结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyChallengeOutcome {
    pub day: String,
    pub total: u32,
    pub correct: u32,
    pub accuracy: u8,
    pub stars: u8,
    pub streak: u32,
    pub longest_streak: u32,
}

impl DailyChallengeRecord {
    /// 当天是否已经完成挑战（完成后当天不能再开新挑战）。
    pub fn completed_on(&self, day: &str) -> bool {
        !day.is_empty() && self.last_date == day
    }

    /// 以 `day` 为今天看连续挑战天数：今天或昨天完成过才算连续，断档归零。
    pub fn current_streak(&self, day: &str) -> u32 {
        if day.is_empty() {
            return 0;
        }
        if self.last_date == day
            || prev_day(day).as_deref() == Some(self.last_date.as_str())
        {
            self.streak
        } else {
            0
        }
    }

    /// 记录一场完成的挑战：连续天数 +1（同一天重复记录不重复加），
    /// 断档后重新从 1 开始并保留最长记录/最佳星级。
    pub fn record(&mut self, day: &str, total: u32, correct: u32) -> DailyChallengeOutcome {
        let total = total.max(correct);
        let correct = correct.min(total);
        let accuracy = if total == 0 {
            0
        } else {
            ((correct * 100) / total).min(100) as u8
        };
        let stars = challenge_stars(accuracy);
        if !day.is_empty() && self.last_date != day {
            let continued = prev_day(day).as_deref() == Some(self.last_date.as_str());
            self.streak = if continued {
                self.streak.saturating_add(1).max(1)
            } else {
                1
            };
            self.last_date = day.to_string();
            if self.streak > self.longest_streak {
                self.longest_streak = self.streak;
            }
        }
        self.last_total = total;
        self.last_correct = correct;
        self.last_accuracy = accuracy;
        self.last_stars = stars;
        if stars > self.best_stars {
            self.best_stars = stars;
        }
        DailyChallengeOutcome {
            day: day.to_string(),
            total,
            correct,
            accuracy,
            stars,
            streak: self.streak,
            longest_streak: self.longest_streak,
        }
    }
}

fn prev_day(date: &str) -> Option<String> {
    let (y, m, d) = parse_date(date)?;
    Some(civil_from_days(days_from_civil(y, m, d) - 1))
}

fn parse_date(s: &str) -> Option<(i32, u32, u32)> {
    let mut parts = s.split('-');
    let y = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    let d = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> String {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_completion_counts_as_streak_one_and_grades_stars() {
        let mut rec = DailyChallengeRecord::default();
        assert!(!rec.completed_on("2027-01-02"));
        assert_eq!(rec.current_streak("2027-01-02"), 0);

        let outcome = rec.record("2027-01-02", 10, 9);
        assert_eq!(outcome.accuracy, 90);
        assert_eq!(outcome.stars, 3);
        assert_eq!(outcome.streak, 1);
        assert_eq!(outcome.longest_streak, 1);
        assert!(rec.completed_on("2027-01-02"));
        assert_eq!(rec.current_streak("2027-01-02"), 1);
        assert_eq!(rec.last_correct, 9);
        assert_eq!(rec.last_total, 10);
    }

    #[test]
    fn star_thresholds_match_90_and_70_percent() {
        assert_eq!(challenge_stars(100), 3);
        assert_eq!(challenge_stars(90), 3);
        assert_eq!(challenge_stars(89), 2);
        assert_eq!(challenge_stars(70), 2);
        assert_eq!(challenge_stars(69), 1);
        assert_eq!(challenge_stars(0), 1);
    }

    #[test]
    fn consecutive_days_increment_streak_and_keep_longest() {
        let mut rec = DailyChallengeRecord::default();
        rec.record("2027-01-01", 10, 8);
        let day2 = rec.record("2027-01-02", 10, 7);
        assert_eq!(day2.streak, 2);
        assert_eq!(day2.longest_streak, 2);
        assert_eq!(day2.stars, 2);
        assert_eq!(rec.current_streak("2027-01-02"), 2);
        // 昨天完成、今天还没做，连续天数仍然有效。
        assert_eq!(rec.current_streak("2027-01-03"), 2);
        assert!(!rec.completed_on("2027-01-03"));
    }

    #[test]
    fn gap_resets_streak_but_keeps_longest_record() {
        let mut rec = DailyChallengeRecord::default();
        rec.record("2027-01-01", 10, 10);
        rec.record("2027-01-02", 10, 10);
        rec.record("2027-01-03", 10, 10);
        // 断了 1 月 4 日，1 月 5 日再完成：连续天数重新从 1 开始。
        assert_eq!(rec.current_streak("2027-01-05"), 0);
        let back = rec.record("2027-01-05", 10, 6);
        assert_eq!(back.streak, 1);
        assert_eq!(back.longest_streak, 3);
        assert_eq!(rec.longest_streak, 3);
        assert_eq!(rec.best_stars, 3);
    }

    #[test]
    fn same_day_record_does_not_double_count_streak() {
        let mut rec = DailyChallengeRecord::default();
        rec.record("2027-01-02", 10, 5);
        let again = rec.record("2027-01-02", 10, 10);
        assert_eq!(again.streak, 1);
        assert_eq!(rec.streak, 1);
        assert_eq!(rec.longest_streak, 1);
        assert_eq!(rec.best_stars, 3);
        assert_eq!(rec.last_accuracy, 100);
    }

    #[test]
    fn empty_pool_record_does_not_panic_or_break_streak() {
        let mut rec = DailyChallengeRecord::default();
        let outcome = rec.record("2027-01-02", 0, 0);
        assert_eq!(outcome.total, 0);
        assert_eq!(outcome.accuracy, 0);
        assert_eq!(outcome.stars, 1);
        assert_eq!(rec.last_total, 0);
        assert_eq!(rec.completed_on("2027-01-02"), true);
    }

    #[test]
    fn current_streak_is_zero_for_missing_day_and_bad_dates() {
        let mut rec = DailyChallengeRecord::default();
        rec.record("2027-01-02", 10, 9);
        assert_eq!(rec.current_streak("2027-01-04"), 0);
        assert_eq!(rec.current_streak(""), 0);
        assert!(!rec.completed_on(""));
        // 跨月边界：1 月 1 日的昨天是 12 月 31 日。
        let mut rec2 = DailyChallengeRecord::default();
        rec2.record("2026-12-31", 10, 9);
        let next = rec2.record("2027-01-01", 10, 9);
        assert_eq!(next.streak, 2);
    }
}

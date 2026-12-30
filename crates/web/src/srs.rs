/// 遗忘曲线复习间隔（天）：答对一次依次 1 → 3 → 7 → 15 → 30 天，答错重置回第 1 档。
pub const REVIEW_INTERVALS: [u32; 5] = [1, 3, 7, 15, 30];

/// 当前档位对应的复习间隔天数。
pub fn interval_for_stage(stage: u32) -> u32 {
    let idx = (stage as usize).min(REVIEW_INTERVALS.len() - 1);
    REVIEW_INTERVALS[idx]
}

/// 答对后进入下一档；已经在最后一档时返回 None（表示已掌握毕业）。
pub fn next_stage(stage: u32) -> Option<u32> {
    if (stage as usize) + 1 >= REVIEW_INTERVALS.len() {
        None
    } else {
        Some(stage + 1)
    }
}

/// 给 ISO 日期（YYYY-MM-DD）加天数，返回同格式日期；解析失败时原样返回。
pub fn add_days(date: &str, days: u32) -> String {
    let Some((y, m, d)) = parse_date(date) else {
        return date.to_string();
    };
    let next = days_from_civil(y, m, d) + days as i64;
    format_civil(next)
}

fn parse_date(date: &str) -> Option<(i64, u32, u32)> {
    let mut parts = date.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

/// Howard Hinnant 的 civil date 算法：1970-01-01 为第 0 天。
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m as i64) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn format_civil(z: i64) -> String {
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
    fn intervals_follow_curve_and_reset() {
        assert_eq!(interval_for_stage(0), 1);
        assert_eq!(interval_for_stage(1), 3);
        assert_eq!(interval_for_stage(2), 7);
        assert_eq!(interval_for_stage(3), 15);
        assert_eq!(interval_for_stage(4), 30);
        assert_eq!(interval_for_stage(9), 30);
        assert_eq!(next_stage(0), Some(1));
        assert_eq!(next_stage(3), Some(4));
        assert_eq!(next_stage(4), None);
    }

    #[test]
    fn add_days_handles_month_year_and_leap_boundaries() {
        assert_eq!(add_days("2026-12-30", 1), "2026-12-31");
        assert_eq!(add_days("2026-12-31", 1), "2027-01-01");
        assert_eq!(add_days("2028-02-28", 1), "2028-02-29");
        assert_eq!(add_days("2028-02-28", 2), "2028-03-01");
        assert_eq!(add_days("2026-01-01", 30), "2026-01-31");
        assert_eq!(add_days("not-a-date", 1), "not-a-date");
    }
}

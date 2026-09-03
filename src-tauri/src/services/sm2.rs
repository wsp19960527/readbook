//! SM-2 间隔重复算法：根据复习质量更新 ease factor 与下次复习间隔。

/// 简化版 SM-2 调度；返回 `(ease_factor, interval_days, repetitions)`。
pub fn sm2_schedule(
    ease_factor: f64,
    interval_days: i64,
    repetitions: i64,
    quality: i64,
) -> (f64, i64, i64) {
    let q = quality.clamp(0, 5);
    if q < 3 {
        let ef = ease_factor.max(1.3);
        return (ef, 1, 0);
    }

    let mut ef = ease_factor + (0.1 - (5 - q) as f64 * (0.08 + (5 - q) as f64 * 0.02));
    if ef < 1.3 {
        ef = 1.3;
    }

    let reps = repetitions + 1;
    let interval = if repetitions <= 0 {
        1
    } else if repetitions == 1 {
        6
    } else {
        ((interval_days as f64) * ef).round() as i64
    };

    (ef, interval.max(1), reps)
}

pub fn next_review_date_from_today(interval_days: i64) -> String {
    let today = chrono::Local::now().date_naive();
    (today + chrono::Duration::days(interval_days.max(0)))
        .format("%Y-%m-%d")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_recall_resets_progress() {
        let (ef, interval, reps) = sm2_schedule(2.5, 10, 3, 2);
        assert_eq!(reps, 0);
        assert_eq!(interval, 1);
        assert!(ef >= 1.3);
    }

    #[test]
    fn successful_recall_increases_interval() {
        let (ef, interval, reps) = sm2_schedule(2.5, 0, 0, 5);
        assert_eq!(reps, 1);
        assert_eq!(interval, 1);
        assert!(ef >= 2.5);

        let (_, interval2, reps2) = sm2_schedule(ef, interval, reps, 5);
        assert_eq!(reps2, 2);
        assert_eq!(interval2, 6);
    }
}

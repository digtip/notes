//! 间隔记忆算法（简化 SM-2）
//!
//! 记忆质量三档：0=忘记、1=模糊、2=认识。
//! 新卡从"明天"开始出现；认识后间隔按 1 → 3 → 前间隔×难度系数 递增；
//! 忘记则回到 1 天后重新记忆，并降低难度系数。

/// 计算一次复习后的新状态，返回 (新难度系数, 新间隔天数, 新连续次数)
pub fn next_state(ease: f64, interval_days: i64, reps: i64, quality: i64) -> (f64, i64, i64) {
    match quality {
        0 => ((ease - 0.2).max(1.3), 1, 0),
        1 => ((ease - 0.1).max(1.3), interval_days.max(1), reps + 1),
        _ => {
            let ease = (ease + 0.05).min(2.8);
            let interval = if reps == 0 {
                1
            } else if reps == 1 {
                3
            } else {
                ((interval_days.max(1) as f64) * ease).round() as i64
            };
            (ease, interval, reps + 1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_card_first_remember() {
        // 新卡（reps=0）认识 → 1 天后再见，难度系数上调
        let (ease, interval, reps) = next_state(2.5, 0, 0, 2);
        assert_eq!(interval, 1);
        assert_eq!(reps, 1);
        assert!((ease - 2.55).abs() < 1e-9);
    }

    #[test]
    fn progression_one_three_then_multiply() {
        let mut ease = 2.5;
        let mut interval = 0;
        let mut reps = 0;
        for expected in [1, 3] {
            let (e, i, r) = next_state(ease, interval, reps, 2);
            assert_eq!(i, expected);
            ease = e;
            interval = i;
            reps = r;
        }
        // 第三次认识：interval ≈ round(3 * ease)
        let (_, i3, _) = next_state(ease, interval, reps, 2);
        assert_eq!(i3, (3.0 * ease).round() as i64);
    }

    #[test]
    fn forget_resets() {
        let (ease, interval, reps) = next_state(2.6, 15, 5, 0);
        assert_eq!(interval, 1);
        assert_eq!(reps, 0);
        assert!((ease - 2.4).abs() < 1e-9);
    }

    #[test]
    fn ease_bounded() {
        // 连续认识，难度系数封顶 2.8
        let (ease, _, _) = next_state(2.8, 30, 8, 2);
        assert_eq!(ease, 2.8);
        // 连续忘记，难度系数不低于 1.3
        let (ease, _, _) = next_state(1.3, 3, 1, 0);
        assert_eq!(ease, 1.3);
    }

    #[test]
    fn fuzzy_keeps_interval() {
        let (ease, interval, reps) = next_state(2.5, 7, 3, 1);
        assert_eq!(interval, 7);
        assert_eq!(reps, 4);
        assert!((ease - 2.4).abs() < 1e-9);
    }
}

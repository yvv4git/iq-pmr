use crate::domain::Score;

const TABLE: [(f64, u32, u32); 20] = [
    (1.00, 99, 150),
    (0.98, 99, 147),
    (0.95, 98, 143),
    (0.92, 96, 139),
    (0.88, 93, 134),
    (0.84, 89, 129),
    (0.80, 84, 124),
    (0.75, 77, 118),
    (0.70, 68, 112),
    (0.65, 59, 106),
    (0.60, 50, 100),
    (0.55, 41, 95),
    (0.50, 33, 90),
    (0.45, 26, 86),
    (0.40, 20, 82),
    (0.35, 15, 78),
    (0.30, 11, 74),
    (0.20, 5, 69),
    (0.10, 2, 66),
    (0.00, 1, 65),
];

pub fn score(correct: u32, total: u32) -> Score {
    let ratio = if total == 0 {
        0.0
    } else {
        correct as f64 / total as f64
    };

    let (_, percentile, iq) = TABLE
        .iter()
        .find(|(min, _, _)| ratio >= *min)
        .copied()
        .unwrap_or(TABLE[TABLE.len() - 1]);

    Score {
        correct,
        total,
        percentile,
        iq,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_boundary() {
        let value = score(0, 20);
        assert_eq!(value.correct, 0);
        assert_eq!(value.total, 20);
        assert_eq!(value.percentile, 1);
        assert_eq!(value.iq, 65);
    }

    #[test]
    fn middle_value() {
        let value = score(10, 20);
        assert_eq!(value.percentile, 33);
        assert_eq!(value.iq, 90);
    }

    #[test]
    fn high_boundary() {
        let value = score(20, 20);
        assert_eq!(value.percentile, 99);
        assert_eq!(value.iq, 150);
    }

    #[test]
    fn monotonic_iq() {
        let low = score(0, 20).iq;
        let mid = score(10, 20).iq;
        let high = score(20, 20).iq;
        assert!(low < mid && mid < high);
    }

    #[test]
    fn zero_total_is_safe() {
        let value = score(0, 0);
        assert_eq!(value.total, 0);
        assert_eq!(value.iq, 65);
    }
}

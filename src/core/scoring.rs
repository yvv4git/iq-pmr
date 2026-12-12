use crate::domain::Score;

const TABLE: [(f64, u32, u32); 14] = [
    (1.00, 99, 135),
    (0.95, 97, 130),
    (0.90, 93, 125),
    (0.85, 88, 120),
    (0.80, 80, 115),
    (0.75, 72, 111),
    (0.70, 63, 107),
    (0.60, 50, 102),
    (0.50, 38, 97),
    (0.40, 25, 91),
    (0.30, 15, 84),
    (0.20, 7, 77),
    (0.10, 3, 70),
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
        assert_eq!(value.percentile, 38);
        assert_eq!(value.iq, 97);
    }

    #[test]
    fn high_boundary() {
        let value = score(20, 20);
        assert_eq!(value.percentile, 99);
        assert_eq!(value.iq, 135);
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

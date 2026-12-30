//! The only source of randomness, so that the same data always draws the same picture.

/// A number from 0 up to 1 that depends only on `a` and `b`.
pub fn noise(a: i64, b: u32) -> f64 {
    let a = (a as u32)
        .wrapping_add(374_761_393)
        .wrapping_mul(668_265_263);
    let b = b.wrapping_add(1_274_126_177).wrapping_mul(2_246_822_519);
    let h = a ^ b;
    let h = (h ^ h >> 13).wrapping_mul(1_274_126_177);
    f64::from(h ^ h >> 16) / 4_294_967_296.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_depends_only_on_its_arguments_and_stays_below_one() {
        for a in -100..100 {
            assert!((0.0..1.0).contains(&noise(a, 7)));
            assert_eq!(noise(a, 7), noise(a, 7));
        }
        assert_ne!(noise(1, 7), noise(2, 7));
        assert_ne!(noise(1, 7), noise(1, 8));
    }
}

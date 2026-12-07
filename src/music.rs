const OFFSET: f64 = -36.376_316_562_295_92; // 69.0 - 12.0 * 440.0_f64.log2()
const MIN_HZ: f64 = 7.943_049_790_954_413; // 440.0 * 2.0_f64.powf(-69.5 / 12.0)
const MAX_HZ: f64 = 12_911.416_928_321_77; // 440.0 * 2.0_f64.powf(58.5 / 12.0)

#[inline]
fn frequency_to_midi(hz: f64) -> Option<u8> {
    if !(hz > MIN_HZ && hz < MAX_HZ) {
        return None;
    }

    let m = (OFFSET + 12.0 * hz.log2()).round();
    Some(m as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frequency_to_midi() {
        assert_eq!(frequency_to_midi(440.0), Some(69));
        assert_eq!(frequency_to_midi(450.0), Some(69));
        assert_eq!(frequency_to_midi(455.0), Some(70));
        assert_eq!(frequency_to_midi(220.0), Some(57));
        assert_eq!(frequency_to_midi(880.0), Some(81));
        assert_eq!(frequency_to_midi(8.175798915643707), Some(0));
        assert_eq!(frequency_to_midi(12_543.853951415975), Some(127));
        assert_eq!(frequency_to_midi(0.0), None);
        assert_eq!(frequency_to_midi(-1.0), None);
        assert_eq!(frequency_to_midi(1.0), None);
        assert_eq!(frequency_to_midi(20_000.0), None);
        assert_eq!(frequency_to_midi(f64::NAN), None);
        assert_eq!(frequency_to_midi(f64::INFINITY), None);
        assert_eq!(frequency_to_midi(f64::NEG_INFINITY), None);
        assert_eq!(frequency_to_midi(12_911.42), None);
    }
}

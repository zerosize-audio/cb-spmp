//! The analog core in a group: every voice of a group of four or eight gives the samples of the same
//! analog voice through the engine for one voice.
#[path = "common/analog_voices.rs"]
mod voices;

use cb_spmp_handover::exact::V3Filter;
use cb_spmp_handover::lanes::{Group, Width, set_avoid_avx512};
use cb_spmp_handover::simd::set_force_scalar;
use voices::{WAVES, group, one};

fn check<const V: usize>(vectors: &str)
where
    Group: Width<V>,
{
    let filter = V3Filter::new();
    let ticks = 8_000;
    for wave in WAVES {
        let together = group::<V>(&filter, wave, ticks);
        let (mut worst, mut peak) = (0.0_f64, 0.0_f64);
        for v in 0..V {
            let alone = one(&filter, wave, v, ticks);
            assert_eq!(alone.len(), together.len());
            for (a, b) in alone.iter().zip(&together) {
                worst = worst.max((a - b[v]).abs());
                peak = peak.max(a.abs());
            }
        }
        println!("{V} voices, {vectors}, {wave:?}: worst difference {worst:.1e}, peak {peak:.2}");
        assert!(peak > 0.5 && worst < 1e-8, "{V} voices, {vectors}, {wave:?}: {worst:e}");
    }
}

/// One test, because the choice of vectors is one setting for the whole process.
#[test]
fn every_analog_voice_of_a_group_is_its_own_voice() {
    for (vectors, narrow, plain) in
        [("best vectors", false, false), ("vectors of four", true, false), ("plain Rust", false, true)]
    {
        set_avoid_avx512(narrow);
        set_force_scalar(plain);
        check::<4>(vectors);
        check::<8>(vectors);
    }
    set_avoid_avx512(false);
    set_force_scalar(false);
}

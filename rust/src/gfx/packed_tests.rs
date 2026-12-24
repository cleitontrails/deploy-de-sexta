use crate::prelude::*;

/// Back to 32 bits, as the video card reads it.
fn whole(half: u16) -> f32 {
    let (exponent, fraction) = (i32::from(half >> 10), f32::from(half & 1023) / 1024.0);
    if exponent == 0 { fraction * 2.0_f32.powi(-14) } else { (1.0 + fraction) * 2.0_f32.powi(exponent - 15) }
}

#[test]
fn packed_colours_keep_eleven_bits_and_the_tiles_are_exact() {
    for tile in 0..333 {
        assert!(whole(half(tile as f32)) == tile as f32);
    }
    let mut value = 0.0001;
    while value < 60000.0 {
        assert!((whole(half(value)) / value - 1.0).abs() < 0.0005, "{value}");
        value *= 1.01;
    }
    assert!(half(0.0) == 0 && half(-1.0) == 0 && whole(half(1.0e9)) == 65504.0);
    assert!((whole(half(0.00001)) - 0.00001).abs() < 0.0000001);
    assert!(size_of::<PackedVertex>() == 40);
}

// USBOutput.cpp's native keyboard layout, in SliderShim's bottom/top order.
#[rustfmt::skip]
pub const GROUND_KEYS: [i32; 32] = [
  0x41, 0x31, 0x5a, 0x51, 0x53, 0x32, 0x58, 0x57,
  0x44, 0x33, 0x43, 0x45, 0x46, 0x34, 0x56, 0x52,
  0x47, 0x35, 0x42, 0x54, 0x48, 0x36, 0x4e, 0x59,
  0x4a, 0x37, 0x4d, 0x55, 0x4b, 0x38, 0xbc, 0x49,
];

pub const AIR_KEYS: [i32; 6] = [0xbf, 0xbe, 0xde, 0xba, 0xdd, 0xdb];

pub fn keyboard_ground(mut pressed: impl FnMut(i32) -> bool) -> [u8; 32] {
  GROUND_KEYS.map(|key| if pressed(key) { 255 } else { 0 })
}

pub fn led_frame(ground: &[u8; 93], brightness: u8, correct_colors: bool) -> [u8; 100] {
  let mut frame = [0; 100];
  frame[..2].fill(0xaa);
  for (dest, source) in frame[2..95]
    .chunks_exact_mut(3)
    .zip(ground.chunks_exact(3).rev())
  {
    for (index, dest) in dest.iter_mut().enumerate() {
      let source_index = if correct_colors { (index + 2) % 3 } else { index };
      *dest = (source[source_index] as u16 * brightness as u16 / 255) as u8;
    }
  }
  // Pixel 32 is unused; the last two bytes pad the firmware's 100-byte read.
  frame
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frames_match_firmware_key_and_divider_lookup() {
    let mut ground = [0; 93];
    for (i, rgb) in ground.chunks_exact_mut(3).enumerate() {
      rgb.copy_from_slice(&[i as u8, 100 + i as u8, 200 + i as u8]);
    }
    let frame = led_frame(&ground, 255, false);
    assert_eq!(frame.len(), 100);
    assert_eq!(&frame[..2], &[0xaa, 0xaa]);
    for key in 0..16 {
      let offset = 2 + 3 * (30 - key * 2);
      assert_eq!(&frame[offset..offset + 3], &ground[key * 6..key * 6 + 3]);
    }
    for divider in 0..15 {
      let offset = 2 + 3 * (29 - divider * 2);
      assert_eq!(
        &frame[offset..offset + 3],
        &ground[divider * 6 + 3..divider * 6 + 6]
      );
    }
    assert_eq!(&frame[95..], &[0; 5]);
  }

  #[test]
  fn brightness_scales_rgb_without_overflow_or_affecting_header() {
    let ground = [255; 93];
    for brightness in [0, 63, 255] {
      let frame = led_frame(&ground, brightness, false);
      assert_eq!(&frame[..2], &[0xaa, 0xaa]);
      assert!(frame[2..95].iter().all(|byte| *byte == brightness));
      assert_eq!(&frame[95..], &[0; 5]);
    }
    assert_eq!(&led_frame(&[0; 93], 255, false)[2..], &[0; 98]);
    assert_eq!(led_frame(&[128; 93], 63, false)[2], 31);
    let mut special = [0; 93];
    special[..3].copy_from_slice(&[0xaa, 0xbb, 0xff]);
    assert_eq!(&led_frame(&special, 255, false)[92..95], &[0xaa, 0xbb, 0xff]);
  }

  #[test]
  fn correction_reverses_reported_color_rotation_without_changing_framing() {
    let colors = [
      [255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [255, 255, 255],
    ];
    for color in colors {
      let mut ground = [0; 93];
      ground[..3].copy_from_slice(&color);
      ground[90..93].copy_from_slice(&color);
      let frame = led_frame(&ground, 255, true);
      let encoded = &frame[2..5];
      assert_eq!(&frame[92..95], encoded);
      // Observed hardware output: encoded green -> red, blue -> green, red -> blue.
      assert_eq!([encoded[1], encoded[2], encoded[0]], color);
      assert_eq!(&frame[..2], &[0xaa, 0xaa]);
      assert_eq!(&frame[95..], &[0; 5]);
    }
    let mut ground = [0; 93];
    ground[..3].copy_from_slice(&[200, 100, 40]);
    assert_eq!(&led_frame(&ground, 128, true)[92..95], &[20, 100, 50]);
  }

  #[test]
  fn native_keys_map_to_bottom_top_and_release_cleanly() {
    let ground = keyboard_ground(|key| [0x41, 0x51, 0xbc, 0x49].contains(&key));
    let active: Vec<_> = ground
      .iter()
      .enumerate()
      .filter_map(|(index, value)| if *value > 0 { Some(index) } else { None })
      .collect();
    assert_eq!(active, vec![0, 3, 30, 31]);
    assert_eq!(keyboard_ground(|_| false), [0; 32]);
    assert_eq!(keyboard_ground(|_| true), [255; 32]);
  }
}

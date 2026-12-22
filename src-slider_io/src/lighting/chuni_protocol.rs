#[derive(Debug, PartialEq)]
pub enum LedFrame {
  Ground([u8; 93]),
  LeftAir([u8; 9]),
  RightAir([u8; 9]),
}

pub struct LedParser;

impl LedParser {
  pub fn new() -> Self {
    Self
  }

  pub fn feed(&mut self, _byte: u8) -> Result<Option<LedFrame>, &'static str> {
    todo!("Decode the game LED pipe stream")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn encode(board: u8, payload: &[u8]) -> Vec<u8> {
    let mut wire = vec![0xe0, board];
    for byte in payload {
      if *byte == 0xd0 || *byte == 0xe0 {
        wire.extend([0xd0, *byte - 1]);
      } else {
        wire.push(*byte);
      }
    }
    wire
  }

  #[test]
  fn fragmented_slider_frame_reverses_pixels_and_converts_brg_to_rgb() {
    let mut payload = [0; 93];
    for (i, pixel) in payload.chunks_exact_mut(3).enumerate() {
      pixel.copy_from_slice(&[i as u8, 0xd0, 0xe0]);
    }
    let wire = encode(2, &payload);
    let mut parser = LedParser::new();
    for byte in &wire[..wire.len() - 1] {
      assert_eq!(parser.feed(*byte), Ok(None));
    }
    let frame = parser.feed(*wire.last().unwrap()).unwrap().unwrap();
    let LedFrame::Ground(rgb) = frame else { panic!("Expected slider frame") };
    for (i, pixel) in rgb.chunks_exact(3).enumerate() {
      assert_eq!(pixel, &[0xd0, 0xe0, (30 - i) as u8]);
    }
  }

  #[test]
  fn interleaved_boards_complete_only_at_their_exact_lengths() {
    let mut left = [7; 159];
    let mut right = [8; 189];
    left[150..].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
    right[180..].copy_from_slice(&[9, 8, 7, 6, 5, 4, 3, 2, 1]);
    let wire = [encode(0, &left), encode(2, &[0; 93]), encode(1, &right)].concat();
    let mut parser = LedParser::new();
    let frames: Vec<_> = wire.into_iter().filter_map(|b| parser.feed(b).unwrap()).collect();
    assert_eq!(frames, vec![
      LedFrame::LeftAir([1, 2, 3, 4, 5, 6, 7, 8, 9]),
      LedFrame::Ground([0; 93]),
      LedFrame::RightAir([9, 8, 7, 6, 5, 4, 3, 2, 1]),
    ]);
  }

  #[test]
  fn truncated_frames_and_invalid_escapes_resynchronize_without_publishing() {
    let mut parser = LedParser::new();
    for byte in [0xe0, 2, 1, 2] {
      assert_eq!(parser.feed(byte), Ok(None));
    }
    assert!(parser.feed(0xe0).is_err());
    assert_eq!(parser.feed(2), Ok(None));
    assert_eq!(parser.feed(0xd0), Ok(None));
    assert!(parser.feed(4).is_err());
    assert!(parser.feed(0xe0).unwrap().is_none());
    assert!(parser.feed(99).is_err());
    for byte in encode(2, &[0; 93]).into_iter().take(94) {
      assert_eq!(parser.feed(byte), Ok(None));
    }
    assert_eq!(parser.feed(0), Ok(Some(LedFrame::Ground([0; 93]))));
  }
}

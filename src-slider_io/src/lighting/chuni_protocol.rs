#[derive(Debug, PartialEq)]
pub enum LedFrame {
  Ground([u8; 93]),
  LeftAir([u8; 9]),
  RightAir([u8; 9]),
}

pub struct LedParser {
  awaiting_board: bool,
  board: Option<u8>,
  escaped: bool,
  position: usize,
  payload: [u8; 189],
}

impl LedParser {
  pub fn new() -> Self {
    Self {
      awaiting_board: false,
      board: None,
      escaped: false,
      position: 0,
      payload: [0; 189],
    }
  }

  pub fn feed(&mut self, mut byte: u8) -> Result<Option<LedFrame>, &'static str> {
    if byte == 0xe0 {
      let interrupted = self.board.is_some();
      self.awaiting_board = true;
      self.board = None;
      self.position = 0;
      self.escaped = false;
      return if interrupted { Err("Truncated LED board frame") } else { Ok(None) };
    }
    if self.awaiting_board {
      self.awaiting_board = false;
      if byte > 2 {
        return Err("Unsupported LED board");
      }
      self.board = Some(byte);
      return Ok(None);
    }
    let Some(board) = self.board else { return Ok(None) };
    if self.escaped {
      self.escaped = false;
      if byte != 0xcf && byte != 0xdf {
        self.board = None;
        return Err("Invalid LED payload escape");
      }
      byte += 1;
    } else if byte == 0xd0 {
      self.escaped = true;
      return Ok(None);
    }
    self.payload[self.position] = byte;
    self.position += 1;
    if self.position != [159, 189, 93][board as usize] {
      return Ok(None);
    }
    self.board = None;
    Ok(Some(match board {
      0 => LedFrame::LeftAir(self.payload[150..159].try_into().unwrap()),
      1 => LedFrame::RightAir(self.payload[180..189].try_into().unwrap()),
      _ => {
        // The arcade slider stream is right-to-left BRG, unlike cabinet RGB.
        let mut rgb = [0; 93];
        for (dest, source) in rgb.chunks_exact_mut(3).zip(self.payload[..93].chunks_exact(3).rev()) {
          dest.copy_from_slice(&[source[1], source[2], source[0]]);
        }
        LedFrame::Ground(rgb)
      }
    }))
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

#pragma once
#include <stdint.h>

// The cabinet boards contain many billboard pixels before the three air pixels.
class BoardDecoder {
public:
  BoardDecoder() : phase(Waiting), board(0), position(0), escape(false) {}

  int receive(uint8_t byte) {
    if (byte == 0xE0) {
      phase = Header;
      position = 0;
      escape = false;
      return -1;
    }
    if (phase == Header) {
      board = byte;
      phase = board < 3 ? Payload : Waiting;
      return -1;
    }
    if (phase != Payload) return -1;

    if (escape) {
      escape = false;
      if (byte != 0xCF && byte != 0xDF) {
        phase = Waiting;
        return -1;
      }
      ++byte;
    } else if (byte == 0xD0) {
      escape = true;
      return -1;
    }

    const uint16_t lengths[] = {159, 189, 93};
    const uint16_t offset = board == 0 ? 150 : 180;
    if (board < 2 && position >= offset) {
      rgb[position - offset] = byte;
    }
    if (++position != lengths[board]) return -1;
    phase = Waiting;
    return board < 2 ? board : -1;
  }

  uint8_t rgb[9] = {};

private:
  enum Phase { Waiting, Header, Payload };
  Phase phase;
  uint8_t board;
  uint16_t position;
  bool escape;
};

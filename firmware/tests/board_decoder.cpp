#include "../ChuniAirLighting/BoardDecoder.h"
#include <assert.h>
#include <vector>

static std::vector<uint8_t> frame(uint8_t board, const std::vector<uint8_t>& data) {
  std::vector<uint8_t> wire = {0xE0, board};
  for (uint8_t byte : data) {
    if (byte == 0xD0 || byte == 0xE0) {
      wire.push_back(0xD0);
      wire.push_back(byte - 1);
    } else {
      wire.push_back(byte);
    }
  }
  return wire;
}

int main() {
  BoardDecoder decoder;
  for (uint8_t board = 0; board < 2; ++board) {
    const unsigned length = board == 0 ? 159 : 189;
    std::vector<uint8_t> data(length, 3);
    for (unsigned i = 0; i < 9; ++i) data[length - 9 + i] = i % 2 ? 0xD0 : 0xE0;
    const auto wire = frame(board, data);
    for (unsigned i = 0; i + 1 < wire.size(); ++i) {
      assert(decoder.receive(wire[i]) == -1);
    }
    assert(decoder.receive(wire.back()) == board);
    for (unsigned i = 0; i < 9; ++i) assert(decoder.rgb[i] == data[length - 9 + i]);
  }
  for (uint8_t byte : frame(2, std::vector<uint8_t>(93, 0xE0))) {
    assert(decoder.receive(byte) == -1);
  }
  for (uint8_t byte : std::vector<uint8_t>{0xE0, 0, 4, 0xD0, 4, 0xE0, 99}) {
    assert(decoder.receive(byte) == -1);
  }
  const auto recovered = frame(0, std::vector<uint8_t>(159, 0));
  for (unsigned i = 0; i + 1 < recovered.size(); ++i) assert(decoder.receive(recovered[i]) == -1);
  assert(decoder.receive(recovered.back()) == 0);
  for (uint8_t byte : decoder.rgb) assert(byte == 0);
}

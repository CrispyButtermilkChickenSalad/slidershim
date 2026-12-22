// Independently authored firmware for the documented six-sensor interface.
#include <Keyboard.h>
#include <FastLED.h>
#include "BoardDecoder.h"

namespace {
const uint8_t pins[6] = {4, 7, 5, 8, 6, 9};
const char keys[6] = {'/', '.', '\'', ';', ']', '['};
bool pressed[6] = {};
CRGB towers[2][3];
BoardDecoder decoder;
bool pendingLighting = false;
unsigned long displayedAt = 0;
}

void setup() {
  for (uint8_t sensor = 0; sensor < 6; ++sensor) {
    pinMode(pins[sensor], INPUT_PULLUP);
  }
  Keyboard.begin();
  Serial.begin(115200);
  FastLED.addLeds<WS2811, A0, RGB>(towers[0], 3).setCorrection(TypicalLEDStrip);
  FastLED.addLeds<WS2811, A1, RGB>(towers[1], 3).setCorrection(TypicalLEDStrip);
  FastLED.setBrightness(64);
  for (uint8_t side = 0; side < 2; ++side) {
    fill_solid(towers[side], 3, CRGB(0x7F, 0, 0x23));
  }
  FastLED.show();
}

void loop() {
  for (uint8_t sensor = 0; sensor < 6; ++sensor) {
    const bool active = digitalRead(pins[sensor]) == HIGH;
    if (active != pressed[sensor]) {
      if (active) Keyboard.press(keys[sensor]);
      else Keyboard.release(keys[sensor]);
      pressed[sensor] = active;
    }
  }

  // Bound serial work so a continuous LED stream cannot starve sensor polling.
  for (uint8_t count = 0; count < 64 && Serial.available(); ++count) {
    const int side = decoder.receive(static_cast<uint8_t>(Serial.read()));
    if (side < 0) continue;
    for (uint8_t pixel = 0; pixel < 3; ++pixel) {
      const uint8_t* color = decoder.rgb + pixel * 3;
      towers[side][pixel] = CRGB(color[0], color[1], color[2]);
    }
    pendingLighting = true;
  }
  const unsigned long now = millis();
  if (pendingLighting && now - displayedAt >= 16) {
    FastLED.show();
    displayedAt = now;
    pendingLighting = false;
  }
}

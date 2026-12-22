# Air-tower lighting firmware

`ChuniAirLighting` is independently authored for the wiring and keyboard interface
below. It is not a redistribution of CrazyRedMachine/ChunithmIO, which has no
detected license. The previously installed firmware and its binary are not included.
This source is covered by this repository's MIT license; its dependencies retain
their own licenses.

| Sensor, bottom to top | Arduino pin | Keyboard character |
| --- | --- | --- |
| 1 | 4 | `/` |
| 2 | 7 | `.` |
| 3 | 5 | `'` |
| 4 | 8 | `;` |
| 5 | 6 | `]` |
| 6 | 9 | `[` |

Sensors use `INPUT_PULLUP` and active HIGH. Each press and release is reported
through USB Keyboard, independently of lighting. Each tower has three WS2811
pixels in RGB order: left data on A0, right on A1. Brightness is 64/255; startup
color is RGB `7F 00 23`. Keep the existing six game bindings unchanged.

## Build, not flash

Install Arduino CLI, `arduino:avr` **1.8.8**, **Keyboard 1.0.7** and
**FastLED 3.10.10**, then build:

```powershell
arduino-cli compile --fqbn arduino:avr:micro --build-path .\air-build .\firmware\ChuniAirLighting
```

Use the exact library versions recorded in the release notes if they differ.
The release contains the generated `.ino.hex` and build material. **Do not flash
merely to enable SliderShim's named-pipe mode: the already-working framed cabinet
firmware needs no update for that routing change.** The new image is an optional
replacement, not a hardware-verified upgrade. A flash resets the USB keyboard and
can change port enumeration; obtain the hardware owner's approval first, retain
a rollback image locally, and verify all six presses/releases afterwards.

## Wire protocol

USB serial is 115200, 8-N-1. Frames start `E0`, then board number 0, 1 or 2.
Payload `D0` and `E0` are escaped as `D0 CF` and `D0 DF`. Decoded payload sizes
are 159, 189 and 93 bytes respectively. Board 0's last nine bytes are left-tower
RGB; board 1's last nine bytes are right-tower RGB. Board 2 is consumed but ignored.
Only complete frames are displayed; invalid escapes and interrupted frames
resynchronize at the next `E0`. Lighting is updated at most once every 16 ms,
with bounded serial processing between sensor scans. There is no serial TX,
EEPROM write, calibration or controller-input remapping.

## Dependencies and redistribution

Arduino AVR Boards: <https://github.com/arduino/ArduinoCore-avr> (core LGPL-2.1;
individual bundled files have their own notices). Keyboard:
<https://github.com/arduino-libraries/Keyboard> (the installed 1.0.7 package
includes an LGPL-3.0 license; source files retain their individual notices). FastLED:
<https://github.com/FastLED/FastLED> (MIT, with per-file notices).
Preserve dependency notices and supply corresponding dependency source and
relinkable build objects when redistributing a linked firmware binary. The build
archive distributed with this fork's release includes those materials.

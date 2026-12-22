# Gated input and launchers

## Keyboard gate (v0.6.9 development build)

The gate defaults on when `keyboardGated` is absent, including in older
configurations; an explicitly saved off setting remains off. Use **Gate
keyboard output to configured games** and Apply to control it. When on it restricts
host-generated slider and vendor-HID air keys to a configured running game or
the ten-second Test. Configure the game's exact absolute executable path.
Stopping a test does not disable a still-running configured game; hiding the
window, Apply and Quit end the test. The gate cannot control a native USB
keyboard or gamepad output. Lighting is independent.

When ungated, quit SliderShim
to stop host-generated keys; they may reach any focused application. The option
does not change firmware, ports, polling or mappings. The v0.6.7 and v0.6.5
sections below describe historical versions. The owner reports that v0.6.8
works with X-VERSE-X and that slider delay is fixed.

## Current installed v0.6.7 status

This is an experimental feature-branch build, not a new stable release.
The hardware owner confirmed that Reactive 16 -> Chunithm Named Pipe clears the
old colors while slider input preview continues responding. Logs confirmed
lighting-only updates without restarting slider, keyboard or air input.
At the time, startup Diva information-handshake stalls and random gameplay
slider-note drops were unresolved. Resource counters did not establish their
cause, and no frame-time or per-input trace was captured.

The installed host is **ungated**: game detection does not enable or disable
keyboard output. Quit SliderShim to stop output; keys can reach any focused app.
Test/Stop controls are absent, and legacy `test`/`stop` pipe requests return errors.
Fault blocking, the independent key-release guardian and stale-air releases remain.
`enabled=true` alone does not prove device connectivity or physical key delivery.

The new vendor-HID air firmware is retained and compatible. Six sensor reports
reach SliderShim through HID; the game owns the controller's separate CDC serial
interface for tower lighting (COM9 in the tested installation). Slider input and
LED output use COM4. Chunithm Named Pipe reads `\\.\pipe\chuni_led`; it does not
open the tower serial port. Serial LED input is a different protocol, not a
substitute for this pipe. Keep existing polling and mappings; no firmware flash
or configuration migration is needed for this host update.

Source and README:
[feature branch](https://github.com/CrispyButtermilkChickenSalad/slidershim/tree/crispybuttermilkchickensalad-slider-and-air-lighting).
The v0.6.5 sections below are historical, not current installed behavior.

## v0.6.7: lighting changes preserve a working Diva connection

Applying only lighting settings replaces the lighting reader without restarting
the Diva slider, keyboard output, air HID or game watcher. The old reader is
stopped and joined before the replacement starts. Device/output/air changes still
rebuild the context. This does not recover a previously incomplete handshake.
The previous colors are cleared when changing sources, so a pipe waiting for the
game does not leave reactive colors latched.

Serial lighting and Chunithm Named Pipe lighting use different protocols. Serial
opens its configured LED-input COM port, which must not be the slider's COM port.
Chunithm Named Pipe reads `\\.\pipe\chuni_led`; tower serial lighting stays with
the game. Firmware and keyboard mappings are unchanged.

## v0.6.6: ungated keyboard output

v0.6.6 removes the v0.6.5 game/Test requirement. Slider and vendor-HID air
keyboard output are available without a game, with the UI hidden and after game
exit. Quit SliderShim to stop output; do not touch controllers with an unsafe
application focused. The air firmware, lighting routes, mappings and configured
polling are unchanged. The key-release guardian and stale-air releases remain.

The Test/Stop buttons are removed. Legacy pipe `test` and `stop` requests return
an explicit error. `enabled` reports output availability rather than game
permission; `gameActive` still reports game detection. Availability is not proof
that the slider handshake or HID connection has succeeded.

The following sections describe **v0.6.5 only**. Removing gating is not a
confirmed fix for slider-note drops.

v0.6.5 adds default-off host keyboard emulation, configured-game detection,
timed keyboard testing, game launch buttons and a separate vendor HID air reader.
It is a prerelease. Physical validation and the prior stutter investigation are
not complete; do not treat the v0.6.4 lighting acceptance as acceptance of this build.

## Input and lighting ownership

```text
COM4 slider -> SliderShim -> gated keyboard -> game
Vendor HID air reports -> SliderShim -> same gated keyboard -> game
Game slider pipe -> SliderShim -> COM4 slider LEDs
Game cabinet serial -> COM8 -> air tower LEDs
```

SliderShim does not open COM8 to read air sensors. The separate vendor HID
interface requires new firmware without a keyboard descriptor. The currently
installed USB-keyboard air firmware bypasses the app's gate; selecting HID mode
does not suppress it or flash anything. See the firmware work in
[Airslider-Ain1](https://github.com/CrispyButtermilkChickenSalad/Airslider-Ain1).
The legacy optional v0.6.4 keyboard firmware is not a gated HID replacement.

Preserve slider input settings, the existing LED pipe route and game cabinet
serial output. Native keyboard devices, including the original Openithm mode,
cannot be made default-off solely by this host gate. Gamepad behavior is unchanged.

## Configuration and launch

Under **Configured Games**, specify a name, the absolute actual game `.exe`
image path, and the existing `.exe`/`.bat`/`.cmd` launch path. Save with **Apply**
before launch. For example:

```json
{
  "gameProfiles": [
    {
      "name": "Chunithm",
      "executablePath": "C:\\Games\\Chunithm\\bin\\chusanApp.exe",
      "launchPath": "C:\\Games\\Chunithm\\Play.bat"
    }
  ],
  "airInputMode": "vendor-hid",
  "airVendorId": 9025,
  "airProductId": 32823,
  "airSerialNumber": "",
  "airKeyCodes": [191, 190, 222, 186, 221, 219],
  "airsliderLauncherPath": "C:\\Tools\\Airslider.exe"
}
```

These are example paths, not an installed configuration. Retain existing
device/output/lighting settings when merging fields. Game lists default empty
and air HID defaults off for old configurations.

Keyboard emission is enabled only for a configured exact executable path or a
deliberate ten-second test. The watcher detects externally started games too,
polls every 500 ms, and expires after one second if it stops refreshing.
Unqueryable processes do not qualify; no elevated monitoring is requested.
Multiple configured games keep output enabled until the last one exits.

**Open Airslider** runs the configured external launcher and preserves its own
menu/diagnostics/lighting code. Use Airslider for its existing UMIGURI lighting
journal and restoration; direct game buttons do not rewrite those settings.
SliderShim does not change game configuration or automatically install hardware.

## Testing and crash releases

Use **Test keyboard output (10s)** only with a safe focused application. It emits
real mapped keys, not a synthetic screenshot/test success. **Stop test** releases
the test grant, but a still-running configured game continues to permit output.
Hide, window close, Apply or Quit also stops testing. Tests are not saved or
automatically renewed. Missing hardware remains missing.

An out-of-process same-executable guardian receives snapshots of owned mapped
keys before emission and releases them on parent pipe EOF, including host crash.
The host refuses output if the guardian cannot start. A killed guardian or
system-wide failure is outside that protection; transmission failures are logged.
Air disconnect/invalid reports or a 250-ms reporting gap clear only the six air
states, retaining the slider state.

## Firmware/host report contract

Application USB VID/PID defaults: `2341:8037`. Match usage page `FF60`, usage
`01` as well; a bootloader ID or another Arduino keyboard is not this interface.
An empty serial number is allowed only when exactly one matching interface exists.
Multiple matches fail closed until a unique USB serial is selected.

Reports are exactly `10 01 mask`: report ID `10`, protocol version `01`, then
six sensor bits (bit 0 to bit 5; upper bits zero). Firmware sends complete
unchanged reports periodically, approximately every 30 ms, without blocking CDC
lighting when the endpoint is not ready. Bits follow pins `4,7,5,8,6,9`.
Default mapped virtual keys are `/ . ' ; ] [`, preserving the old Pro Micro
key order; the Tasoller layout's native air order is different. The game bindings
are not altered. Report parsing/build checks do not prove physical enumeration.

## Local control interface

Named pipe: `\\.\pipe\slidershim_input_control`. It rejects remote clients, owns
a unique first instance, and blocks keyboard permission if it cannot own control.
Do not run two keyboard-emitting SliderShim instances.

Each connection sends one newline-terminated JSON request, receives one
newline-terminated response and closes. Requests are limited to 1024 bytes;
connected clients have a 500-ms request timeout. No raw air data, keyboard events,
COM commands or game launches are accepted through this interface.

```json
{"command":"status"}
```

The response contains `enabled`, `testing`, `gameActive`, `airConnected`, and
`revision`. These are gate/report states, not proof of physical key delivery.

```json
{"command":"test","expectedRevision":123}
{"command":"stop"}
```

Use the current status revision for test. Starting/stopping a test or replacing
context advances revision; stale test requests return `error` and cannot undo
Stop or re-enable a replaced context. Stop is unconditional and never starts a
test. There is no heartbeat/automatic test renewal. Unsupported commands and
invalid requests return/log errors.

## Acceptance before activation

Do not install or flash without approval, backups and a rollback image. Check:

1. Existing keyboard-output config starts off without configured games.
2. Deliberate testing works and expires; Stop, Hide, Apply and Quit release keys.
3. Exact configured games enable output when launched inside or outside SliderShim;
   similarly named executables elsewhere do not.
4. Game exit/crash and host crash release held slider and air keys.
5. All 32 slider positions and six air presses/releases preserve their bindings.
6. COM8 remains available to the game; slider and both tower lighting stay correct.
7. Air disconnect/stale reports release air without disturbing slider input.
8. Existing Airslider menu/diagnostics and UMIGURI restoration remain available.
9. Gameplay performance is acceptable; prior stutter is not considered resolved.

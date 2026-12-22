<img align="right" alt="logo" width="100" height="100" src="public/icon.png">

# [slidershim](https://github.com/4yn/slidershim)

Software adapter for various Chunithm slider controllers with a built-in Brokenithm web controller. Has support for keyboard/gamepad output and LED lighting. Requires Windows 8 or later.

[Download this fork](https://github.com/CrispyButtermilkChickenSalad/slidershim/releases) | [Demo Video (Brokestalgia)](https://youtu.be/1PEtBP3cOew) | [UMIGURI setup instructions](https://user-images.githubusercontent.com/8877057/175786037-c0c3238b-5032-4d69-833c-5fb147d85734.mp4)

> Starting 0.2.0, there are reports that windows defender may block this software. You may need to disable windows defender the first time you run slidershim. If you are not comfortable with this, you can [download an older version here](https://github.com/4yn/slidershim/releases/tag/v0.1.4) that is known to be OK with windows defender.

<img alt="screenshot" src="res/screenshots/demo.png">

## Changelog

- v0.6.9 (development build)
  - Default the optional keyboard gate on when no setting is saved; preserve explicit off settings.
- v0.6.8 (development build)
  - Restore game/Test keyboard gating as an opt-in setting; existing configurations remain ungated.
- v0.6.7 (this fork, experimental build)
  - Keep an existing Diva slider, keyboard output and air HID connection alive
    when only lighting settings change; stop the old lighting reader before replacement
    and clear its leftover colors while waiting for the new source.
  - Reject a Serial lighting input configured to open the Diva slider's own COM port.
- v0.6.6 (this fork)
  - Remove game/Test keyboard gating while retaining vendor-HID air input,
    synchronized lighting, launchers and the independent key-release guardian.
  - Keyboard output works outside games. Quit SliderShim to stop output.
- v0.6.5 (this fork, prerelease)
  - Default keyboard emulation off outside configured games or a deliberate
    ten-second test; release owned keys when disabled and through a crash guardian.
  - Detect configured games launched anywhere by their exact executable paths.
  - Add game-launch buttons and a configurable external Airslider launcher module.
  - Add separate six-sensor vendor HID input without opening the air lighting COM port.
    Replacement firmware and physical acceptance are required for gated air input.
- v0.6.4 (this fork)
  - Add **Chunithm Named Pipe** lighting input, allowing game-driven slider
    lighting alongside separately routed serial air-tower lighting.
  - Include independently authored optional six-sensor air firmware and decoder tests.
- v0.6.1
  - Fix timer speed toggle for reactive layout and umgr WS
- v0.6.0
  - Support Laverita v3. Thanks @sr1canskhsia
- v0.5.1
  - Support SSL/wss if brokenithm used with tunnelling. Thanks @kokarare1212
- v0.5.0
  - Support for Yubideck 3.0 firmware

<details>

<summary>Older changelog</summary>

- v0.4.3
  - Make Yubideck USB reports more flexible when reading data
- v0.4.2
  - Fix HORI Project Diva gamepad slider output order
- v0.4.1
  - Fix misplaced checkbox label (clicking on "use DirectInput" would check "disable air" instead)
  - Make Yuancon USB reports more flexible when reading data
- v0.4.0
  - Add DirectInput keyboard emulation using [oblitum/Interception](https://github.com/oblitum/Interception)
  - Add slide LED support for some controllers
- v0.3.1
  - Fix wrong key in UMIGURI keyboard layout
- v0.3.0
  - Add UMIGURI LED controller server support
  - Add UMIGURI default keyboard layout
- v0.2.8
  - Add slider only layout (no buttons) for Project Diva gamepad output
  - Add options button to Project Diva gamepad output
- v0.2.7
  - Add HORI Project Diva gamepad output and lighting mode
- v0.2.6
  - Add Yubideck controller support
  - Add option to change Brokenithm sever port
- v0.2.5
  - Add 6k and 4k keyboard output options
  - Add settings for reactive LED colors
- v0.2.4
  - Restore support for older tablet devices for brokenithm by compiling brokenithm JS with older babel preset
  - Fix keys staying pressed even after brokenithm controller is closed
  - New Brokestalgia 28k web touch controller option
- v0.2.3
  - Fix first and last buttons not working with brokenithm
  - Add option to disable air strings for controllers
  - Add option to slow down lighting updates
- v0.2.2
  - Retcon serial slider name
  - Fix crash on some systems due to time math
  - Add link to repo
- v0.2.1
  - Reactive + Rainbow mode
  - Fixed byte order for serial slider lights
- v0.2.0
  - Added support for serial slider protocol
  - Added 16 key keyboard layout
- v0.1.4
  - Initial public release

</details>

## Setup Instructions

### Optional keyboard gate (development build)

**Gate keyboard output to configured games** defaults on when no preference has
been saved, including in older configurations. An explicit saved off setting is
preserved. When on, the gate restricts SliderShim-generated keyboard output to configured running games or a
deliberate ten-second test. Add the absolute game executable under **Configured
Games**. Stop test ends the test grant, but does not stop output while a
configured game is running. Hiding the window, applying settings, or quitting
ends the test; gate expiry releases host-generated keys. The gate does not
affect native device keyboards, gamepad output, or lighting.

When switched off and applied, host-generated keys can reach any focused
application until SliderShim quits. The checkbox also covers
vendor-HID air input, not a controller's own USB keyboard. No firmware, port,
polling, or key mapping changes are required.

The tested v0.6.7 build is on
[the feature branch](https://github.com/CrispyButtermilkChickenSalad/slidershim/tree/crispybuttermilkchickensalad-slider-and-air-lighting),
not a new stable release. The hardware owner confirmed that changing Reactive 16
to Chunithm Named Pipe clears the previous colors and preserves slider input
preview. The owner reports that slider delay is fixed and v0.6.8 works with
X-VERSE-X. Previously observed startup handshake stalls have not been diagnosed.
See the
[current wiki guidance](https://github.com/CrispyButtermilkChickenSalad/slidershim/wiki/Gated-input-and-launchers).

1. [Download this fork here](https://github.com/CrispyButtermilkChickenSalad/slidershim/releases)
2. Run the msi installer (recommended for first run) or extract zip to any location you like.
3. Run `slidershim.exe`.
4. Pick your input device, output method and preferred lighting.
5. Click **Apply**. When the gate is enabled, keyboard output requires a
   configured running game or a Test grant.
6. Optionally add executable and launcher paths under **Configured Games**.
   Quit SliderShim to stop its keyboard output.

### Historical v0.6.5/v0.6.6 behavior, air capture and launchers

**v0.6.6 removes the gating described below for v0.6.5.** Slider and vendor-HID
air keyboard output remain available before launch, after game exit and with the
window hidden. The Test/Stop controls are removed; legacy pipe `test`/`stop`
requests return an explicit error. The `enabled` status now reports output
availability, not game permission; device connectivity must be checked separately.
Game detection, launchers, air freshness releases and crash key-release protection
remain. No air firmware update is required. This change is not a confirmed fix
for missed slider notes. Existing polling and mappings are not automatically changed.

v0.6.5 gates **host-generated keyboard output**, not device power or lighting.
The slider connection remains available for lighting and input preview. Preserve
the working COM4 slider settings, output layout, Chunithm pipe lighting and COM8
cabinet serial route. Gamepad output and keyboards generated directly by native
controller firmware are not governed by this gate.

Add each game with a display name, the **absolute path of its actual `.exe` image**,
and a launch path (`.exe`, `.bat` or `.cmd`). These can differ: for example,
`C:\Games\Chunithm\bin\chusanApp.exe` and `C:\Games\Chunithm\Play.bat`.
**Apply** hardware/profile settings before using the launch button. The game
watcher matches complete image paths, not similarly named executables or only
processes started by SliderShim. It polls every 500 ms, works for external
launches, and expires its permission after one second if the watcher stops.
When the last configured game exits, keyboard keys release. Launchers run without
requesting elevation; existing batch scripts control their own startup behavior.
No game configuration, lighting flags, mappings or service settings are rewritten.

**Test keyboard output (10s)** temporarily enables real slider/air keyboard
emission. It expires even with the UI hidden or disconnected; **Stop test**,
hiding/closing the window, applying settings or quitting ends the test sooner.
Stop test does not override a still-running configured game. Avoid testing with
a password field, terminal or other unsafe focused application. A separate
same-executable guardian remembers owned keys and releases them if the host
process dies; output refuses to start if its guardian cannot initialize.
This does not protect against a system-wide failure or an externally killed
guardian, and SendInput/Interception failures are logged.

For the current Pro Micro air-controller design, choose **Six-sensor vendor HID**
only with replacement firmware that **does not enumerate or emit a USB keyboard**.
The existing air firmware emits keys directly: app-only gating cannot suppress
those keys. Selecting a mode is not a firmware update, and this work does not
flash the controller. Firmware development is maintained in
[Airslider-Ain1](https://github.com/CrispyButtermilkChickenSalad/Airslider-Ain1);
do not substitute the legacy optional v0.6.4 keyboard sketch for this HID design.

The HID interface is independent of CDC serial, so the game retains COM8 for
air-tower lighting. Defaults are VID **9025** (`2341` hex), PID **32823**
(`8037` hex), usage page **FF60**, usage **01**. A missing or ambiguous device
stays disconnected; use an explicit USB serial number when multiple identical
boards exist. No serial-air read, COM sharing, new HID driver or administrator
permission is required. Invalid, disconnected or 250-ms-stale reports release
all six air inputs without clearing slider input.

The default air virtual keys in report-bit order are
`191,190,222,186,221,219` (`/ . ' ; ] [` on the existing US layout), matching
the prior Pro Micro firmware rather than the different Tasoller air order.
They can be configured independently of the slider layout. Keep the game's
already-working bindings unchanged; physical sensor height/order still needs
acceptance testing after an approved flash.

**Open Airslider** opens the configured existing Airslider executable as a
separate launcher module. Its menu, diagnostics and UMIGURI lighting handoff
remain in Airslider; they are not copied or silently replaced. Direct game
buttons do not reproduce Airslider's UMIGURI settings journal: use the existing
Airslider launch path when that handoff is needed.

This is a **prerelease, not a physically accepted upgrade**. The earlier
occasional stutter remains unresolved; no repeat tracing, live installation or
game/hardware changes were made for this feature. See the
[input/launcher wiki](https://github.com/CrispyButtermilkChickenSalad/slidershim/wiki/Gated-input-and-launchers)
for the control interface and acceptance checklist.

### Extra Pointers

- With a Diva slider, applying only lighting changes in v0.6.7 does not restart
  its serial handshake or keyboard/air workers. Changing device, output or air
  settings still rebuilds the hardware context. This preserves a working
  connection; it does not repair a handshake that was already stalled.
- **Serial** expects the legacy serial LED-input format and opens its configured
  port. **Chunithm Named Pipe** reads `\\.\pipe\chuni_led`; use it for separately
  routed game slider lighting. The game retains the tower serial port.
- Less resources are used when the configuration window is hidden.
- Un-hide the configuration window from the system tray.
- For gamepad output, you will need to install [ViGEmBus](https://github.com/ViGEm/ViGEmBus/releases/latest) for it to work.
- For keyboard output, keyboard emulation is achieved via SendKeys or DirectInput. SendKeys will work out of the box but some games may not detect it. For other games, DirectInput may work but you will need to install the [Interception](https://github.com/oblitum/Interception/releases/tag/v1.0.1) driver first.
- For serial LED input, you may need to install [com0com](https://sourceforge.net/projects/com0com/files/com0com/2.2.2.0/) to bridge slidershim with the LED data stream.

### Simultaneous Chunithm slider and air-tower lighting

Use this fork's [v0.6.4 release](https://github.com/CrispyButtermilkChickenSalad/slidershim/releases/tag/v0.6.4)
with an existing hook that implements the outbound **`\\.\pipe\chuni_led`**
protocol. SliderShim is not a game hook and does not install or redistribute one.

**Why Serial mode can leave the slider dark:** SliderShim's existing Serial LED
input expects fixed 100-byte `AA AA` frames, not framed `E0` cabinet-board data.
A physical serial port is not a broadcast channel: the game and SliderShim cannot
independently own the same port. Also, `controllerLedOutputSerial=0` disables
slider serial output; `controllerLedOutputOpeNITHM=1` alone does not enable it.
These are routing/protocol limitations, not a limitation of the slider's existing
LED output implementation.

Keep the working cabinet/air route, and send slider lighting through the pipe:

```ini
; Merge only these LED options into your existing [led] section.
cabLedOutputSerial=1
cabLedOutputPipe=0
controllerLedOutputSerial=0
controllerLedOutputPipe=1
serialPort=COM8
serialBaud=115200
```

`COM8` is an example air-controller port, not a universal default. Preserve the
actual working port, `controllerLedOutputOpeNITHM`, all input bindings, and all
unrelated configuration. Do not copy a complete game configuration from elsewhere.
Restart the game only when the player has finished and approved the change.

1. Close SliderShim when safe, back up its executable and configuration, and
   install this fork's build.
2. Keep **Input Device: Slider over Serial**, the working slider port (for example
   COM4), brightness and keyboard output layout unchanged.
3. Select **LED Mode: Chunithm Named Pipe**, then **Apply**. This mode does not
   open COM8, require com0com, or change slider/air inputs.
4. Start the game with controller pipe output enabled. SliderShim reconnects
   when the game starts or restarts. Do not run another reader of `chuni_led`
   simultaneously: it is not a broadcast pipe.
5. In the game's output test, check slider red/green/blue and left/right tower
   colors, then verify all slider positions and all six air presses **and releases**.
   Finally check lighting during gameplay. Separate boards follow their respective
   game colors; this does not force the towers to mirror every slider pixel.

The adapter decodes fragmented/escaped board frames, reverses the slider's
right-to-left BRG pixels into internal left-to-right RGB, and uses the existing
controller output path. Optional cabinet pipe frames update the air preview, but
**this mode does not transmit to a separate air controller**: keep cabinet serial
output enabled for that hardware. It leaves the last valid lighting state on
disconnect and logs the interruption; it does not claim a physical connection
merely because a mode was selected.

Reference framing/routing:
[Project-HINATA/segatools-banafix at c58467a](https://github.com/Project-HINATA/segatools-banafix/tree/c58467a77199311ace6e71d8f1eba8f6d1e46626/games/chuniio)
and [board/color documentation](https://github.com/parhelion-rev/chuniio-proxy/blob/caea12905fb2143bc5eb11d84c4fb7d0696daa67/README.md).
These references do not establish the exact version of an installed hook.
Prior live capture confirmed changing board 0/1/2 pipe frames; the existing air
firmware's cabinet serial colors were confirmed by the hardware owner. After
activation, the owner also confirmed correct slider colors/positions, both air
towers, every slider position, all six air presses/releases and simultaneous
lighting during gameplay. **v0.6.4 remains a prerelease:** an occasional game
stutter reported after this update is under investigation. CPU/GPU monitoring
alone does not establish its cause or verify frame pacing.

The already-working air firmware needs **no reflash** for this routing change.
Optional replacement source, wiring, build instructions and licensing notes are
in [`firmware/README.md`](firmware/README.md). Do not redistribute an unlicensed
third-party sketch or old binary under this repository's MIT license.
See also the [wiki guide](https://github.com/CrispyButtermilkChickenSalad/slidershim/wiki/Slider-and-air-lighting);
a repository copy is in [`docs/wiki/Slider-and-air-lighting.md`](docs/wiki/Slider-and-air-lighting.md).

For rollback, restore the backed-up executable/configuration and only the LED
settings you changed. The prior COM8 Serial mode is not a working simultaneous
slider route; it merely restores the previous state. No controller flash or sensor
binding change is part of this setup.

### Brokenithm Setup

1. Set the device option to "Brokenithm" and apply.
2. Allow firewall access to `slidershim.exe`
   > For more info on setting up firewall, check out [instructions at brokenithm-kb](https://github.com/4yn/brokenithm-kb#setup)
3. Connect a touch device to the same wifi or local network as your windows machine
   > Windows hotspot works too, but make sure to give "public" firewall access
4. Open the web controller in your touch device web browser. One of the links should work.
   1. Either manually type in the IP address if you know what IP it is;
   2. Or scan the generated "Broknenithm QR" to get a list of clickable links and save some typing.
5. (Optional) Add the webpage to home screen and/or enable guided access to avoid accidentally exiting the web controller.

### Openithm (original Teensy) Setup

This mode is for the original [Yona-W/OpeNITHM](https://github.com/Yona-W/OpeNITHM) Teensy board, not Chu Pico. **SliderShim needs this new adapter; upstream Teensy firmware already supports serial lighting and does not need a new protocol or a flash.** The firmware currently installed on your controller must still be checked against upstream; a Teensy USB ID or COM port alone cannot identify its firmware.

1. Close the Openithm configuration utility and any serial monitors using the controller.
2. Select **Openithm (original Teensy, native keyboard)** as Input Device, set **Openithm LED Port** to **COM8** (or your controller's actual port), and start with brightness **63** out of 255.
3. Leave **Output Mode: None**. The Teensy supplies USB NKRO keyboard input directly to the game. SliderShim deliberately disables emulation in this mode to avoid duplicate input and keyboard feedback loops.
4. For touch-reactive lighting, select **Reactive, 16-Zone**, choose the colors, then **Apply**. The preview observes the original firmware's bottom/top keyboard pairs. Both 16-sensor (single/double press) and 32-sensor firmware use these pairs.
5. For game-driven lighting, select **UMIGURI Websocket**, keep port **7124**, and **Apply**. In UMIGURI's LED controller settings, connect to **`ws://127.0.0.1:7124/`**. SliderShim receives the game's key/divider colors and forwards them over COM8. Allow firewall access if Windows prompts. UMIGURI's server is unchanged and binds all network interfaces; use it only on a trusted network.
6. Configure the game's keyboard bindings to match the Teensy's native layout. Do not select SliderShim's UMIGURI keyboard output to remap it: the original firmware differs from that layout at the rightmost bottom key and air keys.

The native ground layout, left to right, is:

```text
Top:    1 Q 2 W 3 E 4 R 5 T 6 Y 7 U 8 I
Bottom: A Z S X D C F V G B H N J M K ,
```

Discrete air-sensor firmware uses `/ . ' ; ] [` from bottom to top; analog air firmware instead sends Home/Page Up/Page Down/End events directly to the game. The observer does not reconstruct analog height. Reactive lighting reads Windows keyboard state, so an ordinary keyboard can also trigger it, non-US layouts or custom firmware mappings may differ, and inaccessible desktop keyboard state can prevent observation. UMIGURI lighting does not depend on that observer. Slider LEDs are supported; upstream serial lighting does not control air-tower LEDs.

**LED Mode: None** leaves COM8 unopened and lets the firmware use its own reactive lighting. On quitting/changing away from Openithm, the serial connection closes and firmware falls back when its watchdog expires. No calibration, EEPROM/configuration, or reset commands are sent. Hardware and installed-firmware compatibility have not been validated; do not flash just to try this adapter.

#### Teensy LED wire protocol

Verified against upstream commit [`89e9a43f7484e8949cd31bbff79c32f21ea3ec1d`](https://github.com/Yona-W/OpeNITHM/tree/89e9a43f7484e8949cd31bbff79c32f21ea3ec1d/Firmware/OpeNITHM), specifically `OpeNITHM.ino`, `SerialProcessor`, `SerialLeds`, and `USBOutput`:

- USB serial at **115200**, with exactly **100 bytes** per message: `AA AA`, 96 RGB bytes (32 pixels), then two zero padding bytes. There is no checksum, byte escaping, or serial touch-input stream.
- SliderShim's 31 left-to-right interleaved key/divider RGB pixels are reversed into payload pixels 0-30. Pixel 31 is unused/black. Firmware reads key `i` from pixel `30 - 2*i` and divider `i` from pixel `29 - 2*i`. Firmware handles its own physical strip reversal.
- Brightness is applied to RGB channels in SliderShim; no brightness command is sent. The firmware's own brightness limit still applies.
- Frames refresh roughly every **20 ms**, including unchanged colors. Upstream's fallback uses **300 loop iterations**, not a reliable five-second timer despite its comment. The keepalive interval needs hardware confirmation.
- A failed/partial write is logged and transmission stops until **Apply**. Since upstream cannot resynchronize a misaligned stream, reconnect the USB controller before retrying after a partial write.

#### Optional game serial lighting

The existing **LED Mode: Serial** is a separate arcade-slider-protocol *input*, not the Openithm LED protocol. If your game setup already exposes that stream, connect it to a virtual serial pair (for example game COM4 -> SliderShim COM5 using com0com), choose COM5 for LED Serial Port, and keep COM8 exclusively for Openithm output. SliderShim translates the received lighting state into the Teensy frame above. Do not connect an arcade serial stream directly to COM8.

This optional path does not supply arcade slider input, install game hooks, or establish compatibility with a particular game dump. It has not been tested with a game; use native keyboard input and reactive lighting or UMIGURI first.

## Output Layouts

![layouts](./res/layouts/layout.png)

Voltex layout disables air tower, Neardayo layout enables air tower.

## Troubleshooting

<details>
<summary><strong>slidershim crashes when I am running it for the first time</strong></summary>

- Use the .msi installer file instead of the .zip. You may be missing some windows addons that the installer will take care of (specifically Edge WebView).

</details>

<details>
<summary><strong>My controller is not recognised</strong></summary>

- slidershim supports the GAMO2 Tasoller, Yuancon Laverita v2 and ZhouSensor 大四 / Yubideck controllers on HID firmware.
  - If you are using a Tasoller controller, make sure it has the correct HID firmware installed.
  - If your hardware controller is not one of these, it will not work.
- If you have a device that communicates using serial protocol, chances are it will work with the "Slider over Serial" option
- Hotplug is not supported. If you plugged in the controller after starting slidershim, re-connect your controller by just clicking the "Apply" button (even if it is grey).

</details>

<details>
<summary><strong>I am using a controller and my keyboard buttons are pressed too often</strong></summary>

- Adjust the sensitivity options.
- The higher the number, the harder it is for keyboard buttons to be pressed.

</details>

<details>
<summary><strong>Keyboard / XBOX Controller output feels sluggish</strong></summary>

- Increase output polling rate. This does not change how fast your controller is updated, but it does reduce lag with keyboard / XBOX controller simulation.

</details>

<details>
<summary><strong>The Brokenithm controller cannot be loaded</strong></summary>

- Make sure that you can load the controller in your web browser _from the same windows machine that is running slidershim_.
  - Close the windows machine web browser afterwards once you have tested it.
- Double check that your tablet device is connected to the same wifi or local network.
- Try restarting slidershim.

</details>

<details>
<summary><strong>The Brokenithm controller is stuck</strong></summary>

- Applying changes to the slidershim configuration will reset the brokenithm controller.
- Refresh the web page or force-stop the controller from your tablet device's task switcher and re-open the controller.

</details>

<details>
<summary><strong>slidershim 0.2.0 crashes right after I turn it on</strong></summary>

- I'm not sure why this happens. I suspect some cases are because of windows defender and other antivirus software stopping the process while running.
- Try disabling antivirus or using an [older version of slidershim](https://github.com/4yn/slidershim/releases/tag/v0.1.4).

</details>

<details>
<summary><strong>I am still having problems</strong></summary>

- Join the [Cons&amp;Stuff Discord](https://discord.com/invite/zFGemg4r) and ping me there.
- Try to bring your logs.

</details>

<details>
<summary><strong>Neardayo layout?</strong></summary>

- [Neardayo layout.](https://youtu.be/8dA-RCSB-qA?t=25)

</details>

## Technical Information

- Built with Rust, [tauri](https://github.com/tauri-apps/tauri) + [Svelte](https://github.com/sveltejs/svelte), [rusb](https://github.com/a1ien/rusb), [vigem](https://github.com/ViGEm/ViGEmClient)[-client](https://github.com/CasualX/vigem-client), [hyper](https://github.com/hyperium/hyper/), [tokio-](https://github.com/snapview/tokio-tungstenite)[tungstenite](https://github.com/snapview/tungstenite-rs), [serialport](https://crates.io/crates/serialport), [dtolnay/cxx](https://github.com/dtolnay/cxx), [wjwwood/serial](https://github.com/wjwwood/serial), [oblitum/Interception](https://github.com/oblitum/Interception) and [bozbez/interception-rs](https://github.com/bozbez/interception-rs)
- USB device and serial polling is done on a dedicated thread while everything else is done on a async runtime.

### Building from Source

1. Install [Visual Studio Community 2019/2022](https://visualstudio.microsoft.com/vs/) with C++ developer kit
2. Install [rustup](https://rustup.rs/) with nightly toolchain
3. Install [node.js](https://nodejs.org/en/download/) and [yarn](https://www.npmjs.com/package/yarn)
4. (Optional) Setup [VSCode](https://code.visualstudio.com/) with [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=matklad.rust-analyzer)
5. Clone this repository
6. (Optional) If using powershell, `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass` to whitelist `yarn` script
7. `yarn install`
8. `yarn tauri dev` / `yarn tauri build`

### Repository Layout

- [`public`](./public) / [`src`](./src): Svelte frontend
- [`src-tauri`](./src-tauri): Tauri adapter between frontend and backend
- [`src-slider_io`](./src-slider_io): Backend logic for handling usb, brokenithm, output emulation and lighting.
- [`src-wwserial`](./src-wwserial): FFI to [wjwwood/serial](https://github.com/wjwwood/serial) using [dtolnay/cxx](https://github.com/dtolnay/cxx). For some reason [serialport](https://crates.io/crates/serialport) does not work well with hardware devices, so we use this as an alternative.
- [`src-interception`](./src-interception): Vendored [bozbez/interception-rs](https://github.com/bozbez/interception-rs) that statically links against [oblitum/Interception](https://github.com/oblitum/Interception) for DirectInput keyboard emulation.
- [`res`](./res): Miscellaneous tools such as Brokenithm QR parser and keyboard layout visualisation.

## Planned Features

- Major:
  - ✅ DONE: Support AC slider serial protocol
  - ✅ DONE: Output and LED websocket adapters when UMIGURI comes out
- QOL:
  - Documentation
  - Comprehensive logging and error handling

# Slider and air lighting

## Current development build

The optional keyboard gate defaults on from v0.6.9 when no preference is saved;
an explicit off setting remains off. The owner confirmed v0.6.8 works with
X-VERSE-X and reports slider delay fixed. See [keyboard gate](Gated-input-and-launchers)
for setup and limitations. The historical v0.6.7 description below predates
the toggle.

## Historical v0.6.7 installation

See [current host and firmware status](Gated-input-and-launchers) for the
experimental ungated host and retained vendor-HID air firmware. The tested
Reactive 16 -> Chunithm Named Pipe switch clears old colors and preserves slider
input preview without restarting the slider. Startup handshake stalls and random
gameplay slider-note drops remain unresolved; this is not a new stable release.
The tested tower CDC port is now COM9; use the actual assigned port, not a
historical example. The v0.6.4/v0.6.5 material below is retained as historical
setup guidance; its USB-keyboard air path and gating descriptions are not the
current installed input behavior.

This fork adds **Chunithm Named Pipe** LED input in v0.6.4. It keeps the working
slider input/output adapter and uses a separate game lighting route, without
sharing the air controller's serial port.

For v0.6.5, see [Gated input and launchers](Gated-input-and-launchers). Keyboard
emulation now requires a configured game or deliberate timed test. The new
vendor HID air mode needs replacement firmware; it is separate from the
already-accepted v0.6.4 lighting route described below.

## Routing

```text
Game board 2 -> chuni_led named pipe -> SliderShim -> slider controller
Game boards 0/1 -> cabinet serial -> air controller -> left/right tower LEDs
Slider controller -> existing SliderShim keyboard output -> game
Air sensors -> air controller USB keyboard -> game
```

The existing Serial LED mode reads fixed `AA AA` frames. It cannot receive the
game's framed `E0` cabinet stream, and the game and SliderShim cannot both own a
single physical COM port. The game's controller-serial flag must be enabled for
serial slider output; its OpeNITHM-format flag alone does not enable output.

## Setup

Install the [fork release](https://github.com/CrispyButtermilkChickenSalad/slidershim/releases/tag/v0.6.4)
when the player is not using the controller. Back up the current executable and
configuration first. Keep the working slider serial port, brightness, device
mode and output layout; select **Chunithm Named Pipe**, then **Apply**.

In the existing hook's `[led]` configuration, keep cabinet serial enabled
and its actual working air-controller port/baud. Enable
`controllerLedOutputPipe=1`, keep `controllerLedOutputSerial=0`, and keep
`cabLedOutputPipe=0` for the separate-serial-air arrangement. Do not alter the
six air bindings or unrelated settings. Restart the game only with approval.
Only one reader should connect to `\\.\pipe\chuni_led`.

No com0com or firmware update is required for this arrangement. The hook must
implement the documented pipe protocol; SliderShim does not install a hook.

## Acceptance test

Check red, green, blue and black in the game's slider output test, including
left/right orientation and dividers. Check both air towers in their output tests.
Then check the slider and air lighting together during gameplay. Each board
follows its game-controlled colors, rather than being a synthetic mirrored effect.

Confirm every slider position and all six air sensor presses/releases. The input
paths are intentionally unchanged. This route's Windows protocol/integration
checks do not replace physical verification with the installed hook/controller.

The hardware owner has confirmed all of these lighting and input checks on the
tested installation. An occasional game stutter reported after the update is
still under investigation, so **v0.6.4 remains a prerelease**. Do not interpret
correct lighting or low SliderShim CPU usage as proof of unchanged frame pacing.

## Diagnostics and rollback

The logs say when the pipe connects, is unavailable, disconnects, or contains a
malformed frame. If the pipe never appears, check `controllerLedOutputPipe` and
whether the installed hook implements `chuni_led`. If the port is busy, ensure
SliderShim is not in Serial LED mode on the air port. If colors are swapped,
verify the controller firmware and the hook's board-2 format: the reference is
right-to-left **BRG**, while cabinet boards are RGB.

SliderShim retains the last complete frame on disconnect and reconnects once
the game returns. Applying another lighting mode or quitting releases the pipe.
Restore the executable/configuration backups and the LED flags changed during
setup to roll back. No input remapping, EEPROM writes or controller flash is
performed.

## Optional firmware and provenance

See [firmware source and instructions](https://github.com/CrispyButtermilkChickenSalad/slidershim/tree/main/firmware).
The optional image is independently authored for the documented six-sensor
wiring and framed cabinet stream. It is not the unlicensed
CrazyRedMachine/ChunithmIO sketch or a relabelled copy of the installed binary.
Do not flash without explicit approval and a rollback image; the existing
working air firmware is already compatible with this routing.

Protocol references:
[board lengths, escaping and output gates](https://github.com/Project-HINATA/segatools-banafix/tree/c58467a77199311ace6e71d8f1eba8f6d1e46626/games/chuniio),
[board-2 pixel ordering](https://github.com/parhelion-rev/chuniio-proxy/blob/caea12905fb2143bc5eb11d84c4fb7d0696daa67/README.md).
An earlier live pipe capture confirmed changing board 0/1/2 data, and the hardware
owner confirmed cabinet serial air colors. The installed hook's exact revision
is not established by those source references.

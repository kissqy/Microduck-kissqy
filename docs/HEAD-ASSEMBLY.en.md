[简体中文](HEAD-ASSEMBLY.md) | **English**

# Head assembly and wiring · photo guide

Follow the real assembly photos: ToF → IMX219 → ZERO 3W → HAT → cable routing. Assemble with power disconnected. Select the face-panel print for your IMX219 camera variant.

[Open the web photo guide (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [3D head reference](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?part=head#assembly-3d)

[M4 face print files and plate layout](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=en#print)

[Six-step M4 integrated face board installation](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)

## 01 · Mount the ToF module

Fasten the ToF module to its mounting points inside the face panel. Route its four wires to the side, leaving room for the camera and the boards above it.

<a href="assets/head-assembly/01-tof-mount.jpg"><img src="assets/head-assembly/01-tof-mount.jpg" width="480" alt="Mount the ToF module" /></a>

In this module photo, the four pads used are VIN, GND, SCL and SDA from top to bottom.

## 02 · Install the IMX219 and its ribbon cable

Align the camera with the face opening and secure its four mounting points. Connect the camera ribbon to the ZERO's CSI connector and close the latch after seating it fully.

<a href="assets/head-assembly/02-camera-ribbon.jpg"><img src="assets/head-assembly/02-camera-ribbon.jpg" width="480" alt="Install the IMX219 and its ribbon cable" /></a>

Choose the face-panel print for your camera variant. Check the actual connector to determine ribbon contact orientation.

## 03 · Mount the ZERO and leave room for the ribbon

Mount the ZERO on the face-panel standoffs. Use this side view to check the space behind the camera. Let the ribbon bend naturally through the gap, clear of screws and standoffs.

<a href="assets/head-assembly/03-zero-clearance.jpg"><img src="assets/head-assembly/03-zero-clearance.jpg" width="480" alt="Mount the ZERO and leave room for the ribbon" /></a>

Keep the ribbon relaxed without sharp creases. Check the orientation of the 40-pin header and the HAT's mating socket.

## 04 · Connect the ToF and speaker to the HAT

Connect the four-wire ToF harness to HAT J5 and the speaker lead to J1. J2 and J9 are microphone connectors. Check the mating orientation before joining the HAT and ZERO.

<a href="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched"><img src="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched" width="480" alt="Connect the ToF and speaker to the HAT" /></a>

Match connector numbers and signal names. The ToF and speaker pin tables are below.

## 05 · Fit the head shell and secure the wiring

Fit the stacked ZERO/HAT assembly and speaker into the head. Tuck spare cable into the side gaps and secure it as shown. Leave slack for the servos, mouth and opening the cover.

<a href="assets/head-assembly/05-head-overview.jpg"><img src="assets/head-assembly/05-head-overview.jpg" width="480" alt="Fit the head shell and secure the wiring" /></a>

Before closing: keep the ribbon clear of standoffs, wiring clear of moving parts, and plugs free of tension.

## ToF and speaker pinout

Look at the component side of the AMP2.0 HAT Rev.A with the 40-pin header holes at the top. The four J5 pins below run from top to bottom. Match the labels at both ends.

<a href="assets/hat-reva-amp20-tof-pinout.webp"><img src="assets/hat-reva-amp20-tof-pinout.webp" width="480" alt="HAT connector locations and J5 ToF pinout, pins 4 to 1 from top to bottom" /></a>

| J5 pin | HAT signal | ToF module pad |
| --- | --- | --- |
| 4 | SCL | SCL |
| 3 | SDA | SDA |
| 2 | 3.3 V | VIN |
| 1 | GND | GND |

J5 (SH1.0 / 4P) accepts a separate ToF module or the M4 face board. Leave INT and LPn open on the separate module shown here.

The speaker connects to J1 (HP1.25 / 2P). Pin 1 is SPK_R_P (+) and pin 2 is SPK_R_N (−). Keep the differential speaker output on pin 2 isolated from ground. J2 is the left microphone and J9 is the right microphone.

[HAT connector reference and wiring photo](../hardware/AMP2.0-VERSION.en.md#tof-and-speaker-wiring-photo) · [Full build guide](MICRODUCK-BUILD-GUIDE.en.md)

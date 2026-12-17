[简体中文](HEAD-ASSEMBLY.md) | **English**

# Head assembly and wiring · photo guide

Use this guide for the non-LED IMX219 face panel on plate 3 and the separate ToF R2 board. Disconnect power before assembly. Check the markings on your board against the pinout below.

[Open the web photo guide](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#head-photos) · [3D head reference](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?part=head#assembly-3d)

[Print set · plate 3 for the non-LED panel, plates 1, 2 and 8 for M4 head parts](../hardware/3d-print-frankenduck/README.en.md)

[Six-step M4 integrated face board installation](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#face-m4-install)

## 01 · Mount the ToF R2 board

Lay the face panel inside up with the straight edge on the left. Point the sensor through the small window and the white four-pin socket to the right. Secure the top and bottom screws.

<a href="assets/head-assembly/01-tof-r2-white.webp"><img src="assets/head-assembly/01-tof-r2-white.webp" width="480" alt="Mount the ToF R2 board" /></a>

Check from the front that the opening is clear.

## 02A · Fit the IMX219 camera

Centre the lens in the round opening with the IMX219 marking facing up. Guide the gold ribbon between the two lower posts, then fasten all four corners.

<a href="assets/head-assembly/02a-imx219-white.webp"><img src="assets/head-assembly/02a-imx219-white.webp" width="480" alt="Fit the IMX219 camera" /></a>

Check the lens from the front and make sure the board does not pinch the ribbon.

## 02B · Connect the two cables

Place the ZERO 3W at lower right with the microSD slot facing up. Open the CSI latch. Keep the gold contacts on the end of the ribbon facing up, away from the board. Slide the ribbon straight in until fully seated, then close the latch. Use the supplied four-wire lead to connect the ToF board to J5 on the HAT at upper right.

<a href="assets/head-assembly/02b-csi-tof-white.webp"><img src="assets/head-assembly/02b-csi-tof-white.webp" width="480" alt="Connect the two cables" /></a>

The illustration highlights the gold contacts. The connector hides most of them when the ribbon is fully seated. Connect both cables before stacking the boards.

## 03A · Fasten the ZERO to the panel

Let the ribbon curve gently between the camera and the ZERO. With the 40-pin header at the top and the USB-C ports at the bottom, fasten the board to all four posts.

<a href="assets/head-assembly/03a-zero-mount-white.webp"><img src="assets/head-assembly/03a-zero-mount-white.webp" width="480" alt="Fasten the ZERO to the panel" /></a>

The ToF lead comes from behind the panel, passes below the USB-C port and stays connected to the HAT.

## 03A · Side view · Check the camera ribbon

Hold the ZERO in place and look from the side. Let the gold ribbon loop gently between the camera and the board. Check that the posts and board edges do not pinch it before you tighten the screws.

<a href="assets/head-assembly/03-zero-clearance.jpg"><img src="assets/head-assembly/03-zero-clearance.jpg" width="480" alt="Check the camera ribbon" /></a>

The coloured wires are for an older ToF module. For the ToF R2, follow step 02B.

[Original photo](assets/head-assembly/originals/03-zero-clearance.jpg)

## 03B · Align and seat the HAT

Turn the HAT 180° on the table so the solder rows are at the top and the white J13 socket is on the left. Check pin 1, align J4 underneath with both rows of pins on the ZERO and press evenly at both ends.

<a href="assets/head-assembly/03b-hat-stack-white.webp"><img src="assets/head-assembly/03b-hat-stack-white.webp" width="480" alt="Align and seat the HAT" /></a>

Check that the boards are parallel and the ToF lead loops freely around the edge.

## 04 · Check J5 and connect the speaker

Check that the ToF lead is seated in J5 on the HAT, then connect the speaker to J1. J2 and J9 are microphone sockets.

<a href="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched"><img src="assets/head-assembly/04-hat-wiring.jpg?v=20261109-retouched" width="480" alt="Check J5 and connect the speaker" /></a>

Check the board markings against the connector diagram below.

## 05 · Fit the head shell and secure the wiring

Fit the stacked ZERO/HAT assembly and speaker into the head. Tuck spare cable into the side gaps and secure it as shown. Leave slack for the servos, mouth and opening the cover.

<a href="assets/head-assembly/05-head-overview.jpg"><img src="assets/head-assembly/05-head-overview.jpg" width="480" alt="Fit the head shell and secure the wiring" /></a>

Before closing: keep the ribbon clear of standoffs, wiring clear of moving parts, and plugs free of tension.

## ToF and speaker pinout

Look at the component side of the AMP2.0 HAT Rev.A with the 40-pin header holes at the top. The four J5 pins below run from top to bottom. Match the labels at both ends.

<a href="assets/hat-reva-amp20-tof-pinout.webp"><img src="assets/hat-reva-amp20-tof-pinout.webp" width="480" alt="HAT connector locations and J5 ToF pinout, pins 4 to 1 from top to bottom" /></a>

| J5 pin | HAT signal | Soldered ToF module pad |
| --- | --- | --- |
| 4 | SCL | SCL |
| 3 | SDA | SDA |
| 2 | 3.3 V | VIN |
| 1 | GND | GND |

The ToF R2 in step 01 plugs into J5 (SH1.0 / 4P) with the supplied cable. J5 also accepts the M4 face board. Only soldered modules use the pad names in the table. Leave INT and LPn open on those modules.

The speaker connects to J1 (HP1.25 / 2P). Pin 1 is SPK_R_P (+) and pin 2 is SPK_R_N (−). Keep the differential speaker output on pin 2 isolated from ground. J2 is the left microphone and J9 is the right microphone.

[HAT connector reference and wiring photo](../hardware/AMP2.0-VERSION.en.md#tof-and-speaker-wiring-photo) · [Full build guide](MICRODUCK-BUILD-GUIDE.en.md)

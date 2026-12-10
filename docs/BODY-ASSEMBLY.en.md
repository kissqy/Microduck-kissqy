[简体中文](BODY-ASSEMBLY.md) | **English**

# Torso, legs and head/neck connections · photo guide

These photos cover the four-way HUB harness, torso prewiring, battery-holder and IMU mounting, the leg/torso assembly and the head/neck connection. Assemble with power disconnected. Follow the connector signals and the actual mounting positions.

[Web assembly guide (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#body-photos) · [Inside the head](HEAD-ASSEMBLY.en.md) · [3D reference](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#assembly-3d)

## 01 · Prepare the four HUB branches

Seat four three-wire harnesses in the HUB. The branches serve the head/neck, left leg, right leg and IMU. Choose cable lengths for their installed locations.

<a href="assets/body-assembly/01-hub-harness.jpg"><img src="assets/body-assembly/01-hub-harness.jpg" width="480" alt="Prepare the four HUB branches" /></a>

The four bus ports share the same electrical nets; branch-to-port positions are not fixed. Match GND, power and DATA signals rather than relying on the all-black wire colors.

## 02 · Prewire the torso and leave the branches accessible

Connect the HUB, torso servos and IMU branch as shown. Route the harnesses through the bracket gaps before installing the battery holder, while the wiring is still accessible.

<a href="assets/body-assembly/02-body-prewire.jpg"><img src="assets/body-assembly/02-body-prewire.jpg" width="480" alt="Prewire the torso and leave the branches accessible" /></a>

This is the prewiring stage: the IMU is temporarily loose. Secure it to the battery-holder mounting position in the next step before operation.

## 03 · Secure the battery holder and IMU, then tuck the wiring

Install the battery holder on the torso and fasten the IMU flat against its locating position on the backplate, in the specified orientation. Tuck spare cable to the sides, clear of the battery slide and latch.

<a href="assets/body-assembly/03-imu-holder.jpg"><img src="assets/body-assembly/03-imu-holder.jpg" width="480" alt="Secure the battery holder and IMU, then tuck the wiring" /></a>

Secure the board and plugs before tucking spare cable. Keep wiring clear of servos, bearings and moving brackets, and match the IMU orientation in the 3D assembly reference.

## 04 · Fit the banana board to the battery contacts

Insert the dual banana contacts into the NP-F550 battery at the top of the holder. The board is ¥39; leave space at its right-angle AMP2.0 socket.

<a href="assets/boards/banana-battery-front-white.jpg"><img src="assets/boards/banana-battery-front-white.jpg" width="480" alt="Fit the banana board to the battery contacts" /></a>

Original design by community member 小鹏造旗舰. Thank you for generously sharing it. [EasyEDA Pro project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [Personal non-commercial use](https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/LICENSE)

## 05 · Connect power and tuck cables along the backplate

Connect the matching power harness to HUB V3 CN1: VIN to pin 2, GND to pin 3, pin 1 NC. Compare the rear view when tucking cables.

<a href="assets/boards/banana-battery-rear-white.jpg"><img src="assets/boards/banana-battery-rear-white.jpg" width="680" alt="Connect power and tuck cables along the backplate" /></a>

Match actual signals, not wire colors. The third power position is not DATA; keep cable slack clear of the battery latch and joints.

## 06 · Join both legs to the torso

Attach the assembled legs to the torso. Compare the white brackets, metal support plates and foot orientation with the photograph, then check each joint position and ID.

<a href="assets/body-assembly/04-legs-body.jpg"><img src="assets/body-assembly/04-legs-body.jpg" width="680" alt="Join both legs to the torso" /></a>

Left and right refer to the robot itself: right leg 10–14, left leg 20–24. Leave slack across joints, with no cable trapped between brackets.

## 07 · Connect the head and neck, leaving cable slack

Join the head shell to the white neck bracket, checking the bracket, bearing and fastener positions. Route the black bus harness along the side with a relaxed bend for head rotation and pitch movement.

<a href="assets/body-assembly/05-head-neck.jpg"><img src="assets/body-assembly/05-head-neck.jpg" width="480" alt="Connect the head and neck, leaving cable slack" /></a>

Do not trap spare cable between the head-shell opening and the bracket. This photo shows the head/neck connection; the neck assembly must still be joined to the torso.

## 08 · Neck board installation photos

Mount the board behind the two neck servos and route the cables from the sockets on the side.

<a href="assets/boards/neck-integrated-white-20261207.jpg"><img src="assets/boards/neck-integrated-white-20261207.jpg" width="480" alt="Neck board installation photos" /></a>

Enlarge the photos in the bottom row to check plug orientation and mounting position. Leave a gentle bend in the cables so they can move freely as the head turns and tilts. [EasyEDA Pro project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2)

## Match the branch connections

| Branch | Connection reference |
| --- | --- |
| Head/neck | HAT → 34 → 33 → 32 → 31 → 30 → HUB |
| Right leg | HUB → 10 → 11 → 12 → 13 → 14 |
| Left leg | HUB → 20 → 21 → 22 → 23 → 24 |
| IMU | HUB → IMU bus connector J1 |

The four HUB bus ports share their nets. Port-to-branch positions in a photo are not mandatory. With an all-black harness, check GND, power and DATA by connector signals rather than wire color.

[HUB hardware and power connections](../hardware/README.en.md) · [Full build guide](MICRODUCK-BUILD-GUIDE.en.md)

[简体中文](BODY-ASSEMBLY.md) | **English**

# Torso, legs and head/neck connections · illustrated guide

[Web assembly guide (Chinese)](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#body-photos) · [Inside the head](HEAD-ASSEMBLY.en.md) · [3D reference](https://kissqy.github.io/Microduck-kissqy/build/assembly.html#assembly-3d)

After setting the servo IDs and centre positions, disconnect external power and remove the battery. Follow pin numbers and connector markings, never wire colours. Select a retouched image to enlarge it. Use “View original photo” to check markings, mounting holes and cable routing.

## Hip servos and HUB wiring

### 01 · Mount servos 10 and 20

Fit the two hip servos behind the metal plate. Both horns come through the round openings with their centre screws facing out.

<a href="assets/body-assembly/torso-01-studio.webp"><img src="assets/body-assembly/torso-01-studio.webp" width="600" alt="Mount servos 10 and 20" /></a>

Fasten the screws at the two lower corners as shown. Keep the slot clear for the cables.

[View original photo ↗](assets/body-assembly/torso-01.webp?v=studio2)

### 02 · Turn the plate over

Find the two three-pin sockets on each servo. Both output shafts should be at the same end.

<a href="assets/body-assembly/torso-02-studio.webp"><img src="assets/body-assembly/torso-02-studio.webp" width="600" alt="Turn the plate over" /></a>

The inner sockets face the slot. The outer sockets face the edges of the plate.

[View original photo ↗](assets/body-assembly/torso-02.webp?v=studio2)

### 03 · Pass the inner leads through the slot

Plug two three-wire leads into each servo. Pass the two inner leads through to the horn side. Keep the outer leads on the socket side.

<a href="assets/body-assembly/torso-03-studio.webp"><img src="assets/body-assembly/torso-03-studio.webp" width="600" alt="Pass the inner leads through the slot" /></a>

The inner leads go to the next two leg servos. The outer leads go to the HUB.

[View original photo ↗](assets/body-assembly/torso-03.webp?v=studio2)

### 04 · Wire the four HUB branches

Connect both outer leads to the HUB. Add the torso IMU lead and a lead long enough to reach the neck through the top opening.

<a href="assets/body-assembly/torso-04-studio.webp"><img src="assets/body-assembly/torso-04-studio.webp" width="600" alt="Wire the four HUB branches" /></a>

CN2–CN5 share the bus. Choose ports to suit the routing. CN1 on the other side is for power only.

[View original photo ↗](assets/body-assembly/torso-04.webp?v=studio2)

### 05 · Turn the HUB over and secure one end

Face the capacitor and four bus sockets down and CN1 up. Lay the HUB across the servos with its long edges running front to back.

<a href="assets/body-assembly/torso-05-studio.webp"><img src="assets/body-assembly/torso-05-studio.webp" width="600" alt="Turn the HUB over and secure one end" /></a>

Pass the IMU lead through the slot. Fit the top two screws shown and leave the other holes for the cradle.

[View original photo ↗](assets/body-assembly/torso-05.webp?v=studio2)

## Battery cradle, IMU and power board

### 06 · Mount the IMU on the battery backplate

Seat the torso IMU flat on the backplate with the three-pin J1 socket at the top, next to the crosspiece. Secure all four corners.

<a href="assets/body-assembly/torso-06-studio.webp"><img src="assets/body-assembly/torso-06-studio.webp" width="600" alt="Mount the IMU on the battery backplate" /></a>

In this view the five pads are on the right. Use J1 to check the orientation.

[View original photo ↗](assets/body-assembly/torso-06.webp?v=studio2)

### 07 · Fit the cradle and connect the power board

Secure the cradle at the two remaining HUB holes. Seat the switched banana board in the top slot and connect its power lead to CN1 on HUB V3.

<a href="assets/body-assembly/torso-07-studio.webp"><img src="assets/body-assembly/torso-07-studio.webp" width="600" alt="Fit the cradle and connect the power board" /></a>

Check CN1 against the board markings. Pin 1 is unused, pin 2 is VIN and pin 3 is GND.

[View original photo ↗](assets/body-assembly/torso-07.webp?v=studio2)

### 08 · Turn back to the horn side and plug in J1

Plug the IMU lead you routed through the slot into J1. Separate the two leg leads to the left and right.

<a href="assets/body-assembly/torso-08-studio.webp"><img src="assets/body-assembly/torso-08-studio.webp" width="600" alt="Turn back to the horn side and plug in J1" /></a>

The middle lead goes to the IMU. Leave one free plug per side, clear of the horns and battery rails.

[View original photo ↗](assets/body-assembly/torso-08.webp?v=studio2)

<details><summary>Plain banana board without a switch</summary>

**Fit the banana board to the battery contacts**

Use both original shells from plate 8 and omit the button. Align the two pins at the top of the cradle with the NP-F550 contacts. The photo shows the final fit.

<a href="assets/boards/banana-battery-front-white.jpg"><img src="assets/boards/banana-battery-front-white.jpg" width="460" alt="Fit the banana board to the battery contacts" /></a>

Original design by community member 小鹏造旗舰. Thank you for generously sharing it. [EasyEDA project](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) · [Personal non-commercial use](https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/LICENSE)

**Connect power and tuck cables along the backplate**

Plug the matching AMP2.0 power lead into HUB V3 CN1. Leave pin 1 open, connect VIN to pin 2 and GND to pin 3.

<a href="assets/boards/banana-battery-rear-white.jpg"><img src="assets/boards/banana-battery-rear-white.jpg" width="460" alt="Connect power and tuck cables along the backplate" /></a>

Check polarity against the markings. Keep the cable clear of the battery latch and joints.

</details>

## Button cap and shell

### 09 · Match the left shell and button cap

The photo shows the round switch. Match the TPU cap to the opening in the left shell.

<a href="assets/body-assembly/torso-09-studio.webp"><img src="assets/body-assembly/torso-09-studio.webp" width="600" alt="Match the left shell and button cap" /></a>

Use plate 10 for round or 7 for square, with the right shell from plate 8. For the plain board, use both original shells from plate 8 and follow steps 11 and 13 without a button.

[View original photo ↗](assets/body-assembly/torso-09.webp?v=studio2)

### 10 · Insert the cap from inside

Push the button face out through the opening. Seat the square flange in the recess with its centre pocket facing the switch.

<a href="assets/body-assembly/torso-10-studio.webp"><img src="assets/body-assembly/torso-10-studio.webp" width="600" alt="Insert the cap from inside" /></a>

Check the lower-right corner of the photo. The flange should sit flat and the button should move freely.

[View original photo ↗](assets/body-assembly/torso-10.webp?v=studio2)

### 11 · Check both banana pins

Look into the battery bay. Seat the green board in its groove with one gold pin projecting through each cutout into the bay.

<a href="assets/body-assembly/torso-11-studio.webp"><img src="assets/body-assembly/torso-11-studio.webp" width="600" alt="Check both banana pins" /></a>

Neither pin should press against the shell. Keep the battery slide clear.

[View original photo ↗](assets/body-assembly/torso-11.webp?v=studio2)

### 12 · Fit the left shell first

Align the recess in the cap with the switch and seat the shell against the assembly. Let the power cable curve back to the HUB.

<a href="assets/body-assembly/torso-12-studio.webp"><img src="assets/body-assembly/torso-12-studio.webp" width="600" alt="Fit the left shell first" /></a>

Bring the neck cable out through the top. Make sure the cap is centred over the switch.

[View original photo ↗](assets/body-assembly/torso-12.webp?v=studio2)

### 13 · Close the right shell

Align the halves before tightening. Check that no cable is pinched at the top opening, side exits or seam.

<a href="assets/body-assembly/torso-13-studio.webp"><img src="assets/body-assembly/torso-13-studio.webp" width="600" alt="Close the right shell" /></a>

With power disconnected, press the switched version twice to check that it latches and releases without rubbing.

[View original photo ↗](assets/body-assembly/torso-13.webp?v=studio2)

## Hip bearings and leg servos

### 14 · Seat the bearings in the hip brackets

Press each bearing evenly into its circular seat. The left example shows the side and the right example shows the face.

<a href="assets/body-assembly/torso-14-studio.webp"><img src="assets/body-assembly/torso-14-studio.webp" width="600" alt="Seat the bearings in the hip brackets" /></a>

Check that each bearing sits level and turns smoothly.

[View original photo ↗](assets/body-assembly/torso-14.webp?v=studio2)

### 15 · Fasten the brackets to the horns

Face the bearings toward the metal plate. Align each bracket with its horn and tighten four screws per side in a cross pattern.

<a href="assets/body-assembly/torso-15-studio.webp"><img src="assets/body-assembly/torso-15-studio.webp" width="600" alt="Fasten the brackets to the horns" /></a>

Bring the two leg leads out beside the brackets, away from the bearings and screw holes.

[View original photo ↗](assets/body-assembly/torso-15.webp?v=studio2)

### 16 · Fit one leg servo first

Use the empty bracket as a guide. Align the centre hole of the next servo, then fasten the two sides.

<a href="assets/body-assembly/torso-16-studio.webp"><img src="assets/body-assembly/torso-16-studio.webp" width="480" alt="Fit one leg servo first" /></a>

The left of the photo shows the installed servo. Use the robot’s own left and right for the IDs.

[View original photo ↗](assets/body-assembly/torso-16.webp?v=studio2)

### 17 · Mirror the second servo and connect both legs

Mount the other servo as a mirror image. Loop the leads from step 03 around their respective sides and plug them into the outer sockets.

<a href="assets/body-assembly/torso-17-studio.webp"><img src="assets/body-assembly/torso-17-studio.webp" width="480" alt="Mirror the second servo and connect both legs" /></a>

Connect 10 to 11 on the right and 20 to 21 on the left. Leave both inner sockets free for the rest of each leg.

[View original photo ↗](assets/body-assembly/torso-17.webp?v=studio2)

### 18 · Check the front of both horns

Both circular horns should face you near the bearings above them. Check the centre screws and the orientation on each side.

<a href="assets/body-assembly/torso-18-studio.webp"><img src="assets/body-assembly/torso-18-studio.webp" width="480" alt="Check the front of both horns" /></a>

Before fitting the plates, make sure the leads clear the moving horns and brackets.

[View original photo ↗](assets/body-assembly/torso-18.webp?v=studio2)

### 19 · Fit both cover plates

Centre each opening over its horn and fasten all four corners of each cover. Leave the neck lead accessible at the top.

<a href="assets/body-assembly/torso-19-studio.webp"><img src="assets/body-assembly/torso-19-studio.webp" width="480" alt="Fit both cover plates" /></a>

Check that both horns clear the covers, the bearings turn smoothly and the cables have slack throughout the motion.

[View original photo ↗](assets/body-assembly/torso-19.webp?v=studio2)

## Join both legs to the torso

Check the brackets and feet against the assembled view. Fit servos 10 and 20 to the torso plate, then add 11 and 21 after the hip brackets as shown in the torso guide.

<a href="assets/body-assembly/04-legs-body.jpg"><img src="assets/body-assembly/04-legs-body.jpg" width="680" alt="Join both legs to the torso" /></a>

Left and right refer to the robot itself: right leg 10–14, left leg 20–24. Leave slack across joints, with no cable trapped between brackets.

## Connect the head and neck, leaving cable slack

Join the head shell to the white neck bracket, checking the bracket, bearing and fastener positions. Route the black bus harness along the side with a relaxed bend for head rotation and pitch movement.

<a href="assets/body-assembly/05-head-neck.jpg"><img src="assets/body-assembly/05-head-neck.jpg" width="480" alt="Connect the head and neck, leaving cable slack" /></a>

Do not trap spare cable between the head-shell opening and the bracket. This photo shows the head/neck connection; the neck assembly must still be joined to the torso.

## Neck board installation photos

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

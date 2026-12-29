[简体中文](README.md) | **English** | [Русский](README.ru.md)

# Microduck · STEP solids for the 3D print set

**[Download all 45 STEP files](https://codeload.github.com/kissqy/Microduck-kissqy/zip/f62b2f1306b1d4ed7c90fd606528a099fb0cb23a)** · [Original STL and 3MF print pack](../README.en.md) · [Part data](parts/STP-INDEX.csv) · [SHA-256](parts/SHA256SUMS)

This set matches the **December 25, 2026** print pack. The full download is about 106 MiB. Unzip it, then extract the group you need. The 11 groups are organized by body part. See the [print guide](../README.en.md) for plate numbers.

| Download ZIP | Files | Contents | Size |
| --- | ---: | --- | ---: |
| [01 · Face](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-01-Face.zip) | 5 | M4 face with LEDs, IMX219 face without LEDs, eye, lens holder and beak | 4.5 MiB |
| [02 · Upper head shell](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-02-UpperShell.zip) | 1 | Vented top shell. Open this dense part on its own. | 13.4 MiB |
| [03 · Head and neck](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-03-HeadNeck.zip) | 6 | Lower head shell, integrated cover, tilt and swivel parts, left and right neck mounts | 6.3 MiB |
| [04 · Body](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-04-Body.zip) | 4 | Original left and right shells, battery holder and torso base | 9.2 MiB |
| [05 · Switches](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-05-Switches.zip) | 4 | Two left shells and matching caps for square and round switches | 6.7 MiB |
| [06 · Hips](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-06-Hips.zip) | 6 | Left and right tilt parts, rotary parts and plates | 9.3 MiB |
| [07 · Hip covers](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-07-HipCovers.zip) | 2 | Left and right covers | 7.4 MiB |
| [08 · Legs](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-08-Legs.zip) | 5 | Leg plates, knee supports and the leg for an aluminium insert | 7.7 MiB |
| [09 · Feet](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-09-Feet.zip) | 6 | Left and right feet, footplates and soles | 12.4 MiB |
| [10 · Roller frames](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-10-RollerFrames.zip) | 2 | Left and right frames | 14.7 MiB |
| [11 · Rollers](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-11-Rollers.zip) | 4 | Four files, one per original roller STL | 15.3 MiB |

## Editing

Each STEP file contains one faceted solid in millimetres, with its original STL coordinates and orientation. Use **Fit All** after opening a part. There are no assembly constraints.

Sketch on a plane and extrude to add material or cut a slot. Holes have polygonal walls. To enlarge a hole, sketch a new circle and cut through. To reduce it, fill the existing hole first. The original sketches, dimensions and feature history are unavailable. Rebuild smooth surfaces where needed. Use the original 3MF to keep the print settings.

## Conversion checks

The 45 files in the [STL manifest](../FILE-MANIFEST.json) were converted to STEP AP214 on December 29, 2026. Coplanar facets were merged. Local mesh cleanup affected only copies of the upper head shell, both hip covers and the right footplate.

Open CASCADE read all **45 of 45** as single valid closed solids. Bounding dimensions matched to 0.001 mm. The largest relative volume change was about 0.00042%. Two-way sampling of locally repaired surfaces showed a maximum observed separation of about 0.034 mm on the upper head shell. Check critical fits and tolerances before machining.

[Battery holder for the assembly viewer](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/Assembly-Reference-Battery-Holder.zip) is a separate [reference model](../../../docs/assets/assembly-battery-holder.stl). Its geometry differs from the print-pack holder in group 04. The full download includes only the 45 print-pack parts.

Based on Microduck by Pollen Robotics and community contributions, adapted by kissqy. Original credits and terms apply. [License index](../../../LICENSE)

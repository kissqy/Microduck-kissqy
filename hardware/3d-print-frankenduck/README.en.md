[简体中文](README.md) | **English**

# 🖨️ Complete duck printing parts · FrankenDuck edition

**This set combines improvements from several community makers with modifications kissqy made while assembling, running, and maintaining the real robot. That is why it is called the “FrankenDuck” edition.** This package supplies the author's complete duck printing parts, reference plate layout, and a summary of the main improvements.

The files below are available for self-printing. [Contact the author about printed parts and colors](../../docs/assets/purchase-wechat-qr.jpg).

For the M4 face and matching head shells, use the separate head upgrade pack. [M4 face print profile on MakerWorld](https://makerworld.com.cn/zh/models/3415902-ledya-lian-ji-cheng-tou-gai-da-yin-mo-xing#profileId-4046694) · [Download the M4 face print pack (RAR)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v360/LED_DUCK_FACE._3D_Print.rar) · [Plate layout and printing notes](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=en#print)

**[MakerWorld model and print profile](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-feng-he-guai-ban#profileId-3849553)**

**[⬇️ Download the complete package (RAR, 15.34 MiB)](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/Microduck-Print-FrankenDuck-20261120.rar)** · [SHA256](SHA256SUMS) · [Package file list](FILES.md) · [Duck shopping guide](../../DUCK-SHOPPING-LIST.en.md) · [Homepage](../../README.en.md)

Current version: **November 19, 2026**. The archive contains **37 STL files and one 3MF project with 5 plates**. Original filenames and layouts are preserved; file counts are not assembly quantities. The original archive is supplied without editing the models or plate project.

**October 21, 2026 update:**

- **Added ramps to the leg supports** to ease foot installation and reduce the chance of forcing the foot apart during assembly.
- **Removed the outer counterbores from both leg shells** to retain more material around the screw holes and reduce the risk of breakage in a fall.
- **Integrated an interchangeable-foot design based on the official roller shoes**, making it easier to swap feet and roller assemblies without removing the servos.

## Aluminum-inlay duck leg

This right knee support takes a **1 mm aluminum insert**. Print the plastic support at **100% scale**, then line up the two square cutouts in the insert with the raised tabs on the print so the insert sits flat.

**[Download the printable right knee support (STL)](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/%E5%90%88%E9%87%91%E5%B5%8C%E5%85%A5%E5%BC%8F%E8%85%BF%E9%83%A8.stl)**

<p>
  <a href="previews/knee-inlay-assembly.jpg"><img src="previews/knee-inlay-assembly.jpg" width="47%" alt="Assembled right knee with the gray insert seated on the orange printed support"></a>
  <a href="previews/knee-inlay-insert.jpg"><img src="previews/knee-inlay-insert.jpg" width="47%" alt="Aluminum insert showing its outline and two square locating holes"></a>
</p>

The left view shows the assembled knee with the print in orange. The right view shows the insert on its own.

## What this edition improves

| Improvement | Assembly and use |
| --- | --- |
| **Print orientation** | The part arrangement considers assembly clearance, bearing load support, and structural strength. Use the supplied plates as a reference when printing. |
| **Battery holder** | Thicker retaining plates. The author reports over a hundred battery removal/insertion cycles without broken latches, and no battery-contact power interruption during repeated falls of the author's robot. |
| **IMU mounting** | Fits the author's separate IMU setup. The author's calibration data can be a reference, but each robot still needs its own servo and IMU calibration. |
| **Roller changes** | Swap feet and roller assemblies without removing the servos. |
| **Head cooling** | Head ventilation openings help the controller dissipate heat. |
| **Assembly details** | Revised hip-rotation components, easier leg assembly, stronger screw-hole areas, mounting posts for both camera sizes, and adaptation to the complete Feetech setup. |

The rollers use **623ZZ bearings (3 mm bore × 10 mm outer diameter × 4 mm width)**. [Product from the supplied order](https://item.taobao.com/item.htm?id=618009195719), seller **EVT进口轴承**, exact variant **“623 内3外10厚4”**. Roller bearings are purchased separately as an option.

## Choose the battery holder

Both files are under `3D打印缝合怪版/stl模型/躯体部分/` in the archive:

| Variant | Filename | Use |
| --- | --- | --- |
| **HUB-clamping holder** | `电池仓_加厚卡扣_HUB优化_IMU定位_香蕉板优化.stl` | Choose when the holder also needs to clamp the HUB board. HUB combination structure using M2.5 screws; choose as needed. |
| **Official-style holder with thicker latches** | `电池仓_卡扣加厚.stl` | Official-style battery holder with thicker latch sections; import this STL to replace the holder on the plate if preferred. |

Both fit [this repository's IMU](../README.en.md). Adapt the mount for another IMU board shape, dimensions, and fastening method. Flashing and wiring instructions are in the [FT6 guide](../IMU-FIRMWARE.en.md).

## Use the package

1. Download and extract the RAR. **`缝合怪摆盘.3mf`** at its root is the reference plate project; `stl模型/` contains the individual models by category.
2. Open the 3MF as a project in Bambu Studio. Its recorded setup is **BambuStudio 02.08.02.61 / Bambu Lab P2S / 0.4 mm nozzle / 0.20 mm Standard**. Adjust the printer, nozzle, and material settings for your setup.
3. Choose the battery-holder variant. Import the individual STL files to change layout or quantities, or to reprint a part.
4. **Plate 5 is named TPU; `TPU部分/` contains the two soles and the tire.** The saved project material presets are PLA. Before printing this plate, select the **TPU material profile** you actually use.

Choose slicing settings for rigid parts according to your material, printer, and assembly needs. The supplied layout preserves the author's arrangement, and its settings must be adapted to the target equipment.

## Original plate previews

These images come directly from the supplied 3MF project. Plate 5 is the TPU group.

<table>
  <tr>
    <td align="center"><b>Plate 1</b><br><img src="plate-1.png" width="240" alt="Original FrankenDuck plate 1 preview"></td>
    <td align="center"><b>Plate 2</b><br><img src="plate-2.png" width="240" alt="Original FrankenDuck plate 2 preview"></td>
    <td align="center"><b>Plate 3</b><br><img src="plate-3.png" width="240" alt="Original FrankenDuck plate 3 preview"></td>
  </tr>
  <tr>
    <td align="center"><b>Plate 4</b><br><img src="plate-4.png" width="240" alt="Original FrankenDuck plate 4 preview"></td>
    <td align="center"><b>Plate 5 · TPU</b><br><img src="plate-5.png" width="240" alt="Original FrankenDuck TPU plate 5 preview"></td>
  </tr>
</table>

## Sources and assembly

This set starts from the official Microduck structure, incorporates improvements from multiple community makers, and combines them with kissqy's practical robot modifications. Credit belongs to the upstream project and the contributing makers. Original works retain their source rights and licenses; kissqy's additions follow this project's [component licenses](../../microduck-hd1910/LICENSE).

Archive paths, sizes, and SHA256 hashes are recorded in [FILE-MANIFEST.json](FILE-MANIFEST.json).



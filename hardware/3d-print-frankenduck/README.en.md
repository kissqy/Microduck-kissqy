[简体中文](README.md) | **English** | [Русский](README.ru.md)

# FrankenDuck · Complete optimized print set

**[Download the complete RAR (18.37 MiB)](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/%E5%85%A8%E6%96%B0%E4%BC%98%E5%8C%96%E7%BC%9D%E5%90%88%E6%80%AA%E9%B8%AD%E9%B8%AD3D%E6%89%93%E5%8D%B0.rar)** · [MakerWorld print profile](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-quan-xin-you-hua-feng-he#profileId-4072396) · [File list](FILES.md) · [SHA-256](SHA256SUMS)

**December 13, 2026 update**　The non-LED IMX219 face now has a 45° outward flare around the ToF opening. To update just the face, slice plate 3 again or print `STL文件/鸭脸_仓库IMX219.stl`. The M4 LED face on plate 2 is unchanged.

The archive contains **46 STL files and one 11-plate 3MF project**. Open `全新优化版缝合怪摆盘.3mf` in Bambu Studio to keep the supplied orientations. Individual parts are in `STL文件/`. Select the variants that fit your hardware.

## What changed

| Area | Changes and part selection |
| --- | --- |
| Face and eyes | The standard IMX219 panel fits the updated M2 screw holes and eyes on plate 1. The M4 LED face has its own plate. The M4 lens holder prints flat and fits from inside the panel. Both panels have outward-flared ToF openings to reduce obstruction from the sidewalls. |
| Head shells | The upper shell has revised vents, rear ribs and indicator light openings. The lower shell has a vent grille. For an M4 head upgrade, select the lower shell from plate 1, both parts on plate 2 and the upper shell from plate 8. |
| Battery and switch | Plate 8 contains the shared battery holder and right shell. Choose one left shell to fit your build. Use the standard shell on plate 8, the square-switch shell and keycap on plate 7, or the round pair on plate 10. |
| Hips and knees | Hip pivots and retainers have their own plate so their thickness and orientation are preserved. Plate 8 has both standard knee supports. For 1 mm aluminium inserts, use both parts on plate 11 instead. |
| Feet and rollers | Swap shoes with the servos in place. The rigid brackets and flexible grip parts are split across plates. Use 90A TPU for soles and wheels, and 623ZZ bearings (3 × 10 × 4 mm) for the rollers. |

## Choose your plates

Select a plate number to enlarge its preview. Plates 3 and 11 show the layouts saved in the current 3MF. The other previews show the layout on the left and the extrusion paths from Bambu Studio 02.08.02.61 at the indicated height on the right.

| Plate | Parts | Selection and printing notes |
| --- | --- | --- |
| [01](../../docs/assets/frankenduck-print/plate-01.webp) | Lower head shell and common parts | Lower head shell, beak, eyes and both feet and footplates. Keep the saved orientations. |
| [02](../../docs/assets/frankenduck-print/plate-02.webp) | LED face and lens holder | Print the LED face and lens holder here. [The M4 head upgrade](https://kissqy.github.io/Microduck-kissqy/build/face.html#print) also takes the lower shell from plate 1 and the upper shell from plate 8. |
| [03](../../docs/assets/frankenduck-print/project-03.png) | IMX219 face without LEDs | The ToF opening flares outward at 45°. Use the eyes from plate 1. Choose plate 2 or 3 to match the fitted hardware. |
| [04](../../docs/assets/frankenduck-print/plate-04.webp) | Quick-change roller brackets | Left and right brackets. Use the four wheels from plate 9 and 623ZZ bearings to swap shoes. |
| [05](../../docs/assets/frankenduck-print/plate-05.webp) | Hip pivots and retainers | Both hip pivots and retainers. Use black filament and preserve the project orientation and thickness. |
| [06](../../docs/assets/frankenduck-print/plate-06.webp) | Torso platform and leg plates | Torso platform and two leg retainers. The author recommends 1 mm aluminium parts for these three pieces. |
| [07](../../docs/assets/frankenduck-print/plate-07.webp) | Square-switch left shell | Use the square-switch left shell with its matching keycap and the common right shell from plate 8. |
| [08](../../docs/assets/frankenduck-print/plate-08.webp) | Main structure and battery holder | Upper shell, head cover, battery holder, standard body shells, standard knee supports, hip and neck parts. Keep the saved orientations. |
| [09](../../docs/assets/frankenduck-print/plate-09.webp) | 90A TPU soles and wheels | Two soles and four wheels. Use 90A TPU for the grip surfaces and select the parts for your feet. |
| [10](../../docs/assets/frankenduck-print/plate-10.webp) | Round-switch left shell | Use the round-switch left shell with its matching keycap and the common right shell from plate 8. |
| [11](../../docs/assets/frankenduck-print/project-11.png) | Legs for aluminium inserts | Use both parts with 1 mm inserts in place of the standard knee supports on plate 8. |

[![Original layouts for plates 1–10. See the table for the revised plate 3.](../../docs/assets/frankenduck-print/plates-overview.webp)](../../docs/assets/frankenduck-print/plates-overview.webp)

## Slicing settings

The saved preset is **Bambu Lab P2S, 0.4 mm nozzle, 0.20 mm layers, two wall loops, 15% infill and automatic tree supports**. Preserve the orientations on plates 1, 5 and 8. Set the actual 90A TPU material for plate 9. If using another machine, select its printer, nozzle and filament presets before slicing the selected plate.

## Aluminium knee inlays

Slice plate 11 directly. If you prefer individual STLs, print `铝合金嵌入式鸭腿.stl.stl` and `铝合金嵌入式鸭腿1.stl.stl` at 100% scale. Align the square holes in the 1 mm insert with the locating bosses so it seats against the printed support. Plate 6 covers the torso platform and the two leg retaining plates.

[![Knee support with its aluminium insert](previews/knee-inlay-assembly.jpg)](previews/knee-inlay-assembly.jpg) · [Insert and locating holes](previews/knee-inlay-insert.jpg)

## Sources and credits

Based on the Pollen Robotics Microduck structure, with improvements by community makers and adaptations assembled and tested by kissqy. Upstream and community works retain their respective terms. The project’s component licenses cover kissqy’s original changes. [Licenses and credits](../../LICENSE)

[Face board assembly photos](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?lang=en#face-m4-install) · [Shopping list](../../DUCK-SHOPPING-LIST.en.md) · [Printing service](../../docs/assets/purchase-wechat-qr.jpg) · [Repository home](../../README.en.md)

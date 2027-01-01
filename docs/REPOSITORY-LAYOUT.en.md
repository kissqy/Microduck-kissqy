[简体中文](REPOSITORY-LAYOUT.md) | **English** | [Русский](REPOSITORY-LAYOUT.ru.md)

# Repository layout and versions

## Current website structure · 2026-12-06

The website has five content pages. All detailed content opens within its owning chapter; the 404 handler and Google verification file are technical files.

| Page | Content |
| --- | --- |
| [Home](https://kissqy.github.io/Microduck-kissqy/) | Project overview, four chapters, print set, videos, photos and community |
| [01 Shopping](https://kissqy.github.io/Microduck-kissqy/build/shopping.html) | Assembled boards, robot parts and the full hand-soldering checklist |
| [02 Assembly](https://kissqy.github.io/Microduck-kissqy/build/assembly.html) | 3D model, numbering, hardware tests and wiring |
| [03 Operation](https://kissqy.github.io/Microduck-kissqy/build/start.html) | Latest download, R4 image, connection, calibration, gamepad, phone and AI |
| [04 Training](https://kissqy.github.io/Microduck-kissqy/build/advanced.html) | Training workflow, source guide and embedded preview |

[Download Console V490 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) ([Baidu Drive · code emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb)) with ZERO application V198 and motion kernel V157. Use the R4 image for a new card or upgrade an existing R3 card in place. Existing version directories remain engineering archives.

Project status: documentation consolidation completed. Known-Good firmware, models, geometry and hardware validation remain governed by [the existing baseline](../microduck-hd1910/docs/BASELINE.en.md). This website change adds no hardware validation claim. The deployed five-page flow has been verified. Future documentation updates use this structure and the unified download entry.

## Larger files

| Content | Location and purpose |
| --- | --- |
| Ready-to-use downloads | [R4 image (.img.xz)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [Baidu Drive · code 6zyp](https://pan.baidu.com/s/11XkGaAf47ePkGCNjC_KLCQ?pwd=6zyp) · [Download Console V490 ZIP](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [V490 release notes](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490) |
| Training configuration and references | `microduck-hd1910/training-console/data/`, for the independent training console; the V167 snapshot retains its original training material. |
| Online-demo resources | `docs/`, the GitHub Pages publication directory; copied geometry and training parameters keep the demo independent. |
| Build baseline | One pinned V164 ZIP in `versions/v167/release-assets/build-baselines/`, used to reproduce V167. The root copy is removed; updated links and the legacy source packaging tools use this archive. |
| Historical reference evidence | `versions/v167/microduck-hd1910/firmware/verification/official-reference/`, containing pinned upstream sources, models and original capture records. |

The duplicate root `release-assets/` directory is removed. Archived ZIPs, checksum files and the fixed build baseline reuse existing file objects; only download and resource-location paths are adjusted. Frozen version source and release packages are unchanged.

## November 12, 2026 source cleanup

Removed 41 retired one-shot tools and one unlinked experiment module from the public V167/control.43 source. Another 59 identical model metadata copies are now restored from `policies/` by checksum-verified `prepare-V167.py`. In total, 101 tracked files / about 3.99 MiB were removed from the source tree; published runtime archives and Git history are unchanged.

See the [source cleanup audit (中文)](../versions/v167/microduck-hd1910/docs/SOURCE-CLEANUP-20261112.md) for the exact manifest, verification limits and pre-existing test incompatibilities.

## Earlier cleanup

- Consolidated identical official-reference snapshots, preserving original bytes and source records. The old duplicate directory is deleted; a SHA256 mapping remains in `REFERENCE-LAYOUT.json`.
- Removed the duplicate left-kick model alias and redirected the documentation index to the active directory.
- Deleted unused V160/V162/V163 build scripts, the V147 packager and the outdated standalone stand-up test; V167 remains the current build entry.
- Restored two historical stand-model binary copies from `policies/stand/` through checksum-verified `prepare-V167.py`, retaining old test paths.
- Updated online-demo labels to V167 / control.43; telemetry remains simulated.
- Added navigation pages for archived relative links without editing original snapshot bytes.

Compiled firmware and console ZIPs, model weights and training configuration data retain their published contents. Git history is retained, so old large files may still exist in historical objects.

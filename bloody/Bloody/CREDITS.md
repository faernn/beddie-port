# Credits

Bloody is a changed version of **Hustler**. Its notices stay in the source files.

- **Hustler** d137 by CoinTosser, with the DLSS, HDR, Reflex and frame generation work by CoinToss and the changes by Cody
- **LARP** and its contributors: the shader translator and the libraries below Hustler
- **Hustler for AMD**: the Radeon work (ray tracing structures, bounded tables, the drivers' caches, shaders for each kind of card)
- **Coroq** contributors: the even waits of thread groups in the shader translator (`emit/bitcode/meetings.rs`), native AVX2 title jobs and job-queue wait improvements
- **Coroq** and **Golden Hour** contributors: the shaders written by hand (two of Golden Hour's are in `setup/written`)
- **PengVIn** contributors: AVX2 scene visibility culling and async recording-thread context expansion
- **Darner** contributors: quick draw-table lookup and camera pose feeding for frame generation
- **larp-more-better (LMB)** 0.9: the settings "Made for this PC" chooses and SysDependency futex ideas
- **Tequila**, **Beer** and **VODKA**: ideas and pieces, named where they are used
- **MVFG**, **Skodar**, **eziogg** and the RTX MFG unlocker: frame generation
- **TrueKeys** by FiveNine (GPL-3.0), with Kenney Input Prompts (CC0): keyboard and mouse controls and keycap icons
- **opus** (Xiph.Org) and **libdeflate** (Eric Biggers), in `third-party` with their licences
- The word on the launcher is set in **Anton**, its text in **Bricolage Grotesque** (both SIL Open Font License)

DLSS, Streamline and Reflex are NVIDIA's, FidelityFX is AMD's, XeSS is Intel's and the Direct3D 12 Agility SDK is Microsoft's. They come with their own licences.

## Attribution & Reuse (GPL-3.0-or-later)

Bloody's original modifications—including its pipeline-thrashing and 6-core scheduler priority fixes, 8-shader RTX 40 shadow barrier patches (`render.fixes`), TrueKeys HUD prompt integration, launcher, and tuned defaults—are licensed under the **GNU General Public License v3.0 or later** (`LICENSE`).

Any derivative build, fork, or automated/AI-assisted port that copies or adapts code from Bloody **must**:
1. Preserve this `CREDITS.md` and the original GPL-3.0 notices in source files;
2. Credit **Bloody** (`rad:z3bcbfcmASuq98ipHRT2ejohnGnyj`); and
3. Release the full corresponding source code under **GPL-3.0-or-later**.

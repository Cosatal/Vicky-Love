# Vicky Love for VIctory Suspect

This optional build targets VIctory Suspect 1.2.0 and game version 1.0.2.1. It replaces Lucia with Vicki and keeps Jason unchanged. The Windows DLL works independently of the optional Linux voice tools.

## Install the character mod

1. Close the game. Back up your save and any existing `protagonist-swap.ini`.
2. Copy [vicky-love.dll](../mod/victory/vicky-love.dll) into the mods directory used by your VIctory launcher (`SUSPECT_MODS_DIR`). Load only one copy of Vicky Love. Disable other protagonist swaps and remove any duplicate VISE installation of this plugin.
3. Launch VIctory as usual. Check `protagonist-swap.log` beside the DLL for the menu startup message.

The regular installer still installs the original edition. A fresh VIctory configuration starts at look 3. Existing INI settings take priority.

## Controls

Press **F5** or **RB + D-pad Right** to open or close the menu. **Esc** or **B** closes it. Use Up and Down to select a row and Left and Right to change it. Enter or A also advances the selected value. The DLL saves changes to `protagonist-swap.ini`.

- **Replace Lucia** switches the character replacement on or off.
- **Vicki’s look** cycles through looks 0–15. Picking a fixed look turns the wardrobe off.
- **Wardrobe** enables outfits from shops and the story.
- **Lucia’s clothes** applies Lucia’s clothing to Vicki when the wardrobe is on.
- **Swap places** lets Lucia appear in Vicki’s original story scenes.

To uninstall, turn off **Replace Lucia** and follow the [original save and reload instructions](../README.md) before removing the DLL. The character menu does not control dialogue.

## Build the DLL

With Rust and the x64 MSVC toolchain, run these commands from the repository root.

```powershell
cd source
cargo test --locked --release --target x86_64-pc-windows-msvc --features victory
cargo build --locked --release --target x86_64-pc-windows-msvc --features victory
Copy-Item target/x86_64-pc-windows-msvc/release/protagonist_swap.dll ../mod/victory/vicky-love.dll
```

Omit `--features victory` for the original menu-free build. The menu adapts Sweet-Victory’s Protagonist Swap overlay. See the [project credits](../README.md#licence-and-credits) and [source attribution](../source/src/ui.rs).

## Optional compact voices on Linux

The character mod keeps the original dialogue unless you supply the compatible Vicki voice pack. This repository contains only the tools and an offset table. No recordings, game archives or third-party loader DLLs are included.

You need Linux x86-64, FUSE 3 with development headers, GCC, pkg-config, Bash, util-linux, GNU coreutils, and [vicerpf_mods.dll](https://github.com/0x000NULL/vicerpf-modloader) in your VIctory mods directory. Use a launcher that waits for the game to exit and exposes this same directory to Proton. Do not combine this with another replacement of `story000.rpf`.

From the repository root, build the reader once.

```bash
cd victory/voices
gcc -O2 vicki.c -o vicki $(pkg-config --cflags --libs fuse3)
```

If you already have the compact pack, use its directory as `AUDIO`. Otherwise, Python 3.11+ can extract it from your **full Vicki replacement** archive. The unmodified game alone cannot generate the voice recordings. The converter checks the exact replacement revision and requires a new output directory.

```bash
python3 compact.py /path/to/full-vicki/story000.rpf ./audio
```

Set the paths for your own installation. Keep the original game archive in place. The directory `$MODS/rpf/pack/story000` must be empty when starting the wrapper.

```bash
GAME=/path/to/original-game
MODS=/path/to/victory-mods
AUDIO=./audio
./with-voices.sh "$GAME" "$MODS" "$AUDIO" --verify
./with-voices.sh "$GAME" "$MODS" "$AUDIO" /path/to/your-victory-launcher
```

Verification reads the original and virtual archives in full and checks their SHA-256 digests without mounting anything. The compact files total 731,531,116 bytes. The virtual archive reports 20,003,033,744 bytes. Each pair of little-endian 64-bit integers in `index.bin` gives the start of a virtual range and its source offset. The high bit selects `voices.bin`. Other ranges come from the original game archive.

The wrapper mounts the archive read-only for the lifetime of the launcher. After an interrupted launch, close the game and run `fusermount3 -u "$MODS/rpf/pack/story000"` if the mount remains. Launch without the wrapper to restore the original voices.

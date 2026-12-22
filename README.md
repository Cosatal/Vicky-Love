# Vicky Love

**Play the whole game as Vicky, in place of Lucia**: gameplay, missions and cutscenes. One file, no menu, nothing to set up.

**VIctory Suspect 1.2.0** also has an [optional F5 menu build and compact voice tools](victory/README.md). The standard installation below stays menu-free.

![Vicky in the prison jumpsuit, at the start of the story](docs/vicky-prison.webp)

![Vicky in a cutscene](docs/vicky-cutscene.webp)

*Français plus bas.*

Vicky Love is a Vicky-only build of the [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) alpha 2.0 by Sweet-Victory. All the hard work (the hooks that dress Lucia as another character, Swap places) is theirs; this build keeps only Vicky and starts with her on.

**Works with:** the Xbox version of the game, **1.0.2.1** only, on any runner:

| Runner | How it loads |
|---|---|
| **Any runner with [VISE](https://github.com/letilav0/VISE)** (VIctory, ReVIctory, Vesper, LARPSLOP, Foxhound, OceanDrive, Ignition, CNF, LarpCity, GIMZZY/Causeway, Darner...) | `vicky-love.asi` in VISE's `plugins` folder |
| **larp runners** (LarpCity, CNF, GIMZZY/Causeway, larp-amd...) | `winmm.dll` next to `larp.exe` |
| **Darner** | `vicky-love.dll` in Darner's `mods` folder |

The mod finds the game in memory by itself, so it does not depend on the runner. No game files are included; you need your own copy.

## What it does

- **Lucia is Vicky** everywhere the game shows Lucia: in the world, in missions, in cutscenes. Vicky keeps Lucia's moves, phone and missions.
- **Swap places is on:** in the scenes where Vicky appears as herself, the game shows Lucia in her place, so Vicky is never there twice.
- **Vicky in Lucia's clothes:** Vicky wears the outfits the game gives Lucia (the save's, the story's: the orange jumpsuit in prison...), in game and in cutscenes, with her own face, hair and body. Which pieces are clothes comes from the Z-ROX item tables (KLVS and Z-ROX), as in the Modmee Character Editor.
- **`=`: naked.** Press `=` in game to take Vicky's clothes off, again to put her outfit back on (as the Modmee Character Editor's Naked switch, with the Z-ROX tables).
- **Jason stays Jason.**
- **No menu, no list.** The original mod's F5 menu and its 312 characters are gone.
- Voices stay as they are.

## Install

1. Download this repository (green **Code** button, **Download ZIP**) and unzip it.
2. Drag your runner's folder (the one with its exe, or its `bin` folder) onto **`Install.cmd`**. Or double-click it and paste the folder's path. It picks the way in by itself: VISE first if it is installed there, else `larp.exe`, else `darner.exe`.
3. Start the game as usual and load your save.
4. **Save, then load that save once.** After the change, the game's wardrobe only dresses Vicky after one load.

**By hand** (`mod\winmm.dll` and `mod\vicky-love.asi` are the same file under two names):

- **VISE:** copy `mod\vicky-love.asi` into the `plugins` folder next to `vise_core.dll`.
- **larp:** copy `mod\winmm.dll` next to `larp.exe` (in `bin\` for CNF and LarpCity).
- **Darner:** copy `mod\vicky-love.asi` into `%LOCALAPPDATA%\darner\mods` and rename it `vicky-love.dll`.
- **Another runner without VISE:** install [VISE](https://github.com/letilav0/VISE) into it first, then use the VISE way.

Installed twice (as `winmm.dll` and as a VISE plugin, say), only the first copy runs; the log says so. `protagonist-swap.ini` and `protagonist-swap.log` are next to the copy that runs.

Only one mod can sit next to `larp.exe` as `winmm.dll`. Do not use it with the full Protagonist Swap Mod, The Vicky Mod or Menyoo's "Wear Appearance Mode": they change the same things.

## Settings (optional)

At the first start the mod writes `protagonist-swap.ini` next to its own file (`winmm.dll`, `vicky-love.asi` or `vicky-love.dll`). It is read again every second while the game runs: edit, save, it applies.

| Line | What it does |
|---|---|
| `lucia_look = 0` | Vicky's own outfit, from `0` to `15` (`15`: her base skin). |
| `wardrobe = on` | `on`: the game's wardrobe, barber and shops dress Vicky. `off`: she always wears the outfit above. |
| `lucia_clothes = on` | `on`: Lucia's own outfits go on Vicky, clothes only (needs `wardrobe = on`). `off`: Vicky's own outfit in their place. |
| `swap_places = on` | `off`: Vicky's own story scenes show her twice. |
| `mod = on` | `off`: Lucia is Lucia again. |

## Removing the mod

A save made as Vicky keeps her clothes as Lucia's outfit. Before deleting the file:

1. Set `mod = off` in `protagonist-swap.ini`.
2. Save the game, then load that save once.
3. Play as Lucia and as Jason once each, then save again and quit.
4. Delete the mod's file (`winmm.dll`, `vicky-love.asi` or `vicky-love.dll`) and `protagonist-swap.ini`.

## Problems

Send `protagonist-swap.log` (next to the mod's file). A good start says:

```
Protagonist Swap alpha 2.0 (Vicky-only build: Vicky in place of Lucia, no menu) loaded as winmm.dll
game found at 0x... (game_scarlett_master.exe 1.0.2.1)
5 hooks placed (dress, build, repeat filter, session, every frame)
```

As a VISE plugin, the first line is `loaded by VISE as a plugin`, then `... loaded from a mods folder`.

Tested so far, on LarpCity v1.2.4 (NVIDIA): as `winmm.dll`, Vicky in place of Lucia in game; as a VISE 0.3.1 plugin, it loads and places its hooks. Other runners: tell us. The upstream mod's known issues apply too: see its [README](https://github.com/Sweet-Victory/protagonist-swap-mod#known-issues).

## Build from source

```
cd source
cargo build --release
```

The output `source\target\release\protagonist_swap.dll` is `mod\winmm.dll` and `mod\vicky-love.asi`. What changed from upstream is listed in `source\README.txt`.

## Licence and credits

GPL-3.0-or-later (see `LICENSE`), like the mod it comes from. The complete source is in `source\`.

- **Protagonist Swap Mod** by [Sweet-Victory](https://github.com/Sweet-Victory/protagonist-swap-mod): everything this mod does.
- Its hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- Model keys from Menyoo DX12 3.1.0's names.json (MIT).
- **KLVS and Z-ROX**: the item tables in `source\src\zrox.rs` (which pieces are clothes and which are face, hair and body), GPL-3.0-or-later; see `source\NOTICE-Z-ROX.md`.
- **[Modmee Character Editor](https://github.com/Modmee/modmee-character-editor)** (GPL-3.0): the way Lucia's clothes are put on another character, ported to Rust here.

---

## Français

**Joue tout le jeu avec Vicky à la place de Lucia** : en jeu, en mission et dans les cinématiques. Un seul fichier, pas de menu, rien à régler.

C'est une version « Vicky seule » du [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) alpha 2.0 de Sweet-Victory. Tout le gros du travail est le leur ; cette version ne garde que Vicky et l'active d'office.

**Pour :** la version Xbox du jeu en **1.0.2.1**, sur n'importe quel runner : tous ceux qui ont [VISE](https://github.com/letilav0/VISE) (VIctory, ReVIctory, Vesper, LARPSLOP, CNF, LarpCity, Causeway, Darner...), les larp (`winmm.dll` à côté de `larp.exe`) et Darner (dossier `mods`). Aucun fichier du jeu n'est fourni.

**Installation**

1. Télécharge ce dépôt (**Code**, **Download ZIP**) et décompresse-le.
2. Glisse le dossier de ton runner (celui avec son exe, ou son dossier `bin`) sur **`Install.cmd`**. Il choisit tout seul : VISE s'il est installé, sinon `larp.exe`, sinon `darner.exe`. Un autre runner sans VISE : installe d'abord VISE dedans.
3. Lance le jeu, charge ta save, **sauvegarde puis recharge une fois** pour que la garde-robe habille Vicky.

**Réglages** dans `protagonist-swap.ini`, à côté du fichier du mod (créé au premier lancement, relu chaque seconde) : `lucia_look` (tenue de Vicky, 0 à 15), `wardrobe` (on/off), `lucia_clothes` (on : Vicky porte les tenues de Lucia, combinaison de prison comprise, avec son visage et ses cheveux ; off : sa propre tenue), `swap_places` (on/off), `mod = off` pour retrouver Lucia. **`=`** en jeu : Vicky nue, encore `=` pour la rhabiller.

**Désinstaller** : `mod = off`, sauvegarde, recharge, joue Lucia et Jason une fois chacun, sauvegarde, puis supprime le fichier du mod (`winmm.dll`, `vicky-love.asi` ou `vicky-love.dll`). Sinon ta save garde les vêtements de Vicky.

**Un problème ?** Envoie `protagonist-swap.log`.

**Crédits** : Sweet-Victory (Protagonist Swap Mod), **KLVS et Z-ROX** (tables d'objets, GPL-3.0, voir `source\NOTICE-Z-ROX.md`), [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor) (GPL-3.0), Darner (`callhook`), Menyoo (names.json).

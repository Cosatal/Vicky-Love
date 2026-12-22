//! The mod's settings: `protagonist-swap.ini` beside the DLL, read again every second while the game
//! runs, and set from the F5 menu (which writes the file). For each of the two leads: which
//! character's look they wear, and which of that character's looks.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wardrobe {
    Off,
    On,
    Auto,
}

#[cfg(feature = "victory")]
pub const LABELS: [&str; 5] = ["Replace Lucia", "Vicki’s look", "Wardrobe", "Lucia’s clothes", "Swap places"];

#[cfg(feature = "victory")]
pub fn values() -> [String; 5] {
    let yes = |v| String::from(if v { "Yes" } else { "No" });
    let active = wardrobe(0) != Wardrobe::Off;
    [
        yes(!restore() && character_index(0) == 1),
        look(0).to_string(),
        yes(active),
        if active { yes(lucia_clothes()) } else { "—".into() },
        yes(swap_places()),
    ]
}

#[cfg(feature = "victory")]
pub fn change(row: usize, direction: isize) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    match row {
        0 => {
            if character_index(0) == 0 {
                CHARACTER[0].store(1, Relaxed);
                RESTORE.store(false, Relaxed);
            } else {
                RESTORE.store(!restore(), Relaxed);
            }
        }
        1 => {
            LOOK[0].store(
                (look(0) as isize + direction).rem_euclid(16) as usize,
                Relaxed,
            );
            WARDROBE[0].store(0, Relaxed);
        }
        2 => WARDROBE[0].store(if wardrobe(0) == Wardrobe::Off { 2 } else { 0 }, Relaxed),
        3 if wardrobe(0) != Wardrobe::Off => LUCIA_CLOTHES.store(!lucia_clothes(), Relaxed),
        4 => PLACES.store(!swap_places(), Relaxed),
        _ => return,
    }
    save();
}

/// A character a lead can wear the look of: the name in the file, the name in the menu, and the
/// game's 64-bit key of the character's model (0: the lead as the game has them). The keys are
/// those of Menyoo DX12 3.1.0's names.json (MIT), whose keys for cs_vicki and the two leads are
/// the ones this mod had already.
pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    pub key: u64,
    /// b'f' a woman, b'm' a man, b'?' not told by the name; 0 for the lead.
    pub kind: u8,
}

/// The leads: 0 Lucia, 1 Jason.
pub const LEADS: usize = 2;

/// The leads' own models (player_story000_00 and _01).
pub const LEAD_KEYS: [u64; LEADS] = [0x6b13_b6b4_3f95_9856, 0xfbf1_dae4_1545_b75d];
static ROSTERS: [OnceLock<Vec<Character>>; LEADS] = [OnceLock::new(), OnceLock::new()];

/// Vicky-only build: Lucia's list is Lucia herself (index 0) and Vicky (index 1); Jason's is
/// Jason himself alone.
pub fn roster(lead: usize) -> &'static [Character] {
    ROSTERS[lead].get_or_init(|| {
        let mut list = vec![Character { id: ["lucia", "jason"][lead], name: ["Lucia (herself)", "Jason (himself)"][lead], key: 0, kind: 0 }];
        if lead == 0 {
            list.extend(crate::roster::ALL.iter().map(|c| Character { id: c.0, name: c.1, key: c.2, kind: c.3 }));
        }
        list
    })
}

/// EXPERIMENTAL (alpha 1.5): the lead is built from the character's own model, skeleton and
/// all, where otherwise the lead keeps their own model and wears the character's look. Off
/// unless the file or the menu says so. See `wears::build_entered`.
static BODY: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Whether the body switch is offered at all. Off since alpha 1.5 test 6: on test 4 it worked
/// (a new game with Lucia built from Raul's model and Jason from Vicki's), but the lead built
/// that way had no voice once rebuilt, no melee, and a red health bar until a save and load
/// made while playing as them (the user, 2026-12-07). Left out of the release until what a
/// playable lead's model carries can be given to the other model. The file's lines are still
/// read and kept, so turning this on brings a setting back as it was.
pub const BODY_SWITCH: bool = false;

/// Whether the lead is to be built from the character's own model (experimental).
pub fn body_theirs(lead: usize) -> bool {
    BODY_SWITCH && BODY[lead].load(Relaxed)
}

/// What the file says of the body switch, kept as it is while the switch is not offered.
fn body_text(lead: usize) -> &'static str {
    if BODY[lead].load(Relaxed) { "theirs" } else { "own" }
}
/// Vicky-only build: Lucia starts as Vicky (index 1), Jason as himself.
static CHARACTER: [AtomicUsize; LEADS] = [AtomicUsize::new(1), AtomicUsize::new(0)];
const FIRST_LOOK: usize = if cfg!(feature = "victory") { 3 } else { 0 };
static LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(FIRST_LOOK), AtomicUsize::new(0)];
/// On unless the file says off: Lucia's 2 (the wardrobe's things go on, an outfit made for
/// Lucia herself does not), Jason's 1.
static WARDROBE: [AtomicU8; LEADS] = [AtomicU8::new(2), AtomicU8::new(1)];
static RESTORE: AtomicBool = AtomicBool::new(false);
/// "Swap places" (alpha 1.3): the character a lead plays as is shown as that lead wherever the
/// game has them, so that no scene shows the same character twice. On by default in the
/// Vicky-only build (Vicky's own story scenes show Lucia in her place).
static PLACES: AtomicBool = AtomicBool::new(true);
/// "Lucia's clothes" (Vicky Love): an outfit of Lucia's own is put on Vicky's body, clothes
/// only, while the wardrobe is on (`wears::Lead::clothes_merged`). On unless the file says off.
static LUCIA_CLOTHES: AtomicBool = AtomicBool::new(true);

pub fn lucia_clothes() -> bool {
    LUCIA_CLOTHES.load(Relaxed)
}
/// Whether Lucia has ever played as another character with this settings file. Only then does
/// the mod give her her own look back when she is herself again (`wears::Lead::worn`, "the way
/// back"). Before alpha 1.3.1 that ran for everyone, also with nothing chosen yet: a report of
/// 2026-12-06 (alpha 1.2 and 1.3, another build of the runtime, nobody chosen) crashed at every
/// load right after the mod had read an outfit of Lucia's own with only her head in it, which
/// that rule took for one made as another character.
static SWAPPED: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Held while the file is read or written, so that a read never puts back what the menu has
/// just changed.
static FILE: Mutex<()> = Mutex::new(());

pub fn character_index(lead: usize) -> usize {
    CHARACTER[lead].load(Relaxed).min(roster(lead).len() - 1)
}

pub fn character(lead: usize) -> &'static Character {
    &roster(lead)[character_index(lead)]
}

pub fn look(lead: usize) -> usize {
    LOOK[lead].load(Relaxed)
}

/// Whether the game's own composed outfits (its wardrobe, barber, shops, a save's) go on a
/// lead who wears a character. AUTO is Lucia's only; for Jason it counts as ON.
pub fn wardrobe(lead: usize) -> Wardrobe {
    match WARDROBE[lead].load(Relaxed) {
        1 => Wardrobe::On,
        2 => Wardrobe::Auto,
        _ => Wardrobe::Off,
    }
}

/// The mod off: nobody is dressed in another look, and Lucia gets her own look back.
pub fn restore() -> bool {
    RESTORE.load(Relaxed)
}

/// Whether a lead has ever played as another character (see [`SWAPPED`]).
pub fn swapped(lead: usize) -> bool {
    SWAPPED[lead].load(Relaxed)
}

/// Whether the character a lead plays as is shown as that lead (the two swap places).
pub fn swap_places() -> bool {
    PLACES.load(Relaxed)
}

const HEAD: &str = "\
; The Protagonist Swap mod, Vicky-only build (no menu). Read again every second while the game runs: edit, save, it applies.
; mod: on, or off (both leads as the game has them; set off, save and load once before removing the mod).
; lucia: vicky, or lucia (herself).   lucia_look: Vicky's outfit, from 0 to 15 (15: her base skin).
; wardrobe: off (always the look above) or on (the game's wardrobe, barber and shops on Vicky).
; lucia_clothes: on, Lucia's own outfits (the save's, the story's) go on Vicky's body, clothes only (needs wardrobe = on); off, Vicky's own outfit in their place.
; jason, jason_look, jason_wardrobe: Jason stays himself in this build.
; swap_places: on, Vicky's own place in the story is shown as Lucia (no doubles in scenes); off, as the game has them.
; lucia_body, jason_body: own (keep it so; theirs is experimental and not offered).
; lucia_was_swapped, jason_was_swapped: kept by the mod (yes once that lead has played as someone else: only then is their own look given back).
";

pub fn file() -> Option<PathBuf> {
    crate::SELF_PATH.get().map(|p| p.with_file_name("protagonist-swap.ini"))
}

fn text_now() -> String {
    #[cfg(feature = "victory")]
    let header = HEAD.replace("(no menu)", "(VIctory, F5 menu)");
    #[cfg(not(feature = "victory"))]
    let header = HEAD;
    let head: String = header.lines().map(|l| format!("{l}\r\n")).collect();
    format!(
        "{head}mod = {}\r\nlucia = {}\r\nlucia_look = {}\r\nwardrobe = {}\r\nlucia_clothes = {}\r\njason = {}\r\njason_look = {}\r\njason_wardrobe = {}\r\nswap_places = {}\r\nlucia_was_swapped = {}\r\njason_was_swapped = {}\r\nlucia_body = {}\r\njason_body = {}\r\n",
        if restore() { "off" } else { "on" },
        character(0).id,
        look(0),
        if wardrobe(0) == Wardrobe::Off { "off" } else { "on" },
        if lucia_clothes() { "on" } else { "off" },
        character(1).id,
        look(1),
        if wardrobe(1) == Wardrobe::Off { "off" } else { "on" },
        if swap_places() { "on" } else { "off" },
        if swapped(0) { "yes" } else { "no" },
        if swapped(1) { "yes" } else { "no" },
        body_text(0),
        body_text(1),
    )
}

fn summary() -> String {
    format!(
        "settings: mod {}, Lucia as {} look {}, wardrobe {:?}, Lucia's clothes {}, Jason as {} look {}, wardrobe {:?}, swap places {}",
        if restore() { "OFF" } else { "ON" },
        character(0).name,
        look(0),
        wardrobe(0),
        if lucia_clothes() { "ON" } else { "OFF" },
        character(1).name,
        look(1),
        wardrobe(1),
        if swap_places() { "ON" } else { "OFF" }
    )
}

/// Reads the file (writing one if there is none). Returns a line for the log when something
/// changed.
pub fn reload() -> Option<String> {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = file()?;
    if !path.exists() {
        let _ = std::fs::write(&path, text_now());
    }
    let text = std::fs::read_to_string(&path).ok()?;
    let before = summary();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        let number = v.parse::<usize>().ok().filter(|n| *n < 64);
        let named = |lead: usize| roster(lead).iter().position(|c| c.id == v);
        match k.as_str() {
            "mod" => RESTORE.store(matches!(v.as_str(), "off" | "0"), Relaxed),
            "wardrobe" | "lucia_wardrobe" => WARDROBE[0].store(
                match v.as_str() {
                    // "on" is what "auto" was (and "auto" is still read): the menu has
                    // only OFF and ON for Lucia since 0.6.0.
                    "on" | "1" | "auto" => 2,
                    _ => 0,
                },
                Relaxed,
            ),
            "jason_wardrobe" => WARDROBE[1].store(if matches!(v.as_str(), "off" | "0") { 0 } else { 1 }, Relaxed),
            "swap_places" => PLACES.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "lucia_clothes" => LUCIA_CLOTHES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_body" => BODY[0].store(v == "theirs", Relaxed),
            "jason_body" => BODY[1].store(v == "theirs", Relaxed),
            "lucia_was_swapped" => {
                // Never taken back by the file: once yes, yes.
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[0].store(true, Relaxed);
                }
            }
            "jason_was_swapped" => {
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[1].store(true, Relaxed);
                }
            }
            // `look` is alpha 4.0's name for Lucia's.
            "look" | "lucia_look" => {
                if let Some(n) = number {
                    LOOK[0].store(n, Relaxed);
                }
            }
            "jason_look" => {
                if let Some(n) = number {
                    LOOK[1].store(n, Relaxed);
                }
            }
            "lucia" => {
                if let Some(i) = named(0) {
                    CHARACTER[0].store(i, Relaxed);
                }
            }
            "jason" => {
                if let Some(i) = named(1) {
                    CHARACTER[1].store(i, Relaxed);
                }
            }
            _ => {}
        }
    }
    // A file of an earlier version, or one written by hand, with a character for Lucia: she has
    // played as someone else. Kept in the file from here on.
    for lead in 0..LEADS {
        if character(lead).key != 0 && !SWAPPED[lead].swap(true, Relaxed) {
            save();
        }
    }
    let after = summary();
    (after != before).then_some(after)
}

/// Writes the file with the current values (to a new file, then put in place, so that a read
/// never sees half of it). Called with [`FILE`] held.
fn save() {
    let Some(path) = file() else { return };
    let tmp = path.with_extension("ini.new");
    if std::fs::write(&tmp, text_now()).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

#[cfg(all(test, feature = "victory"))]
#[test]
fn victory_menu_persists_changes() {
    let dir = std::env::temp_dir().join(format!("vicky-love-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    crate::SELF_PATH.set(dir.join("vicky-love.dll")).unwrap();
    reload();
    assert_eq!(values(), ["Yes", "3", "Yes", "Yes", "Yes"]);
    assert_eq!(character_index(1), 0);
    let path = file().unwrap();
    std::fs::write(&path, "lucia_look = 15\nwardrobe = on\n").unwrap();
    reload();
    change(1, 1);
    assert_eq!(look(0), 0);
    assert_eq!(wardrobe(0), Wardrobe::Off);
    change(3, 1);
    assert!(lucia_clothes());
    change(2, 1);
    change(3, -1);
    change(4, 1);
    change(0, -1);
    assert_eq!(values(), ["No", "0", "Yes", "No", "No"]);
    let ini = std::fs::read_to_string(&path).unwrap();
    assert!(ini.contains("mod = off") && ini.contains("lucia_clothes = off") && ini.contains("swap_places = off"));
    change(1, -1);
    assert_eq!(look(0), 15);
    assert_eq!(character_index(1), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

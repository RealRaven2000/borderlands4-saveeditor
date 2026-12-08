# Changelog

## 1.0.14

- Keep keyboard focus and the selected item together during arrow-key navigation.

## 1.0.13

- Navigate visible backpack and bank items with the up and down arrow keys after selecting an item.

## 1.0.12

- Highlight the Save button in red when there are unsaved changes.

## 1.0.11

- Warn when adding a duplicate weapon to a backpack or bank, including when its level differs.
- Highlight the unsaved-changes dialog with a red title bar and border.

## 1.0.10

- Show a brief confirmation when copying an item's serial code.

## 1.0.9

- Remember the selected item separately for each save and Backpack, Bank or Lost Loot view during the app session.

## 1.0.8

- Align Equip/Unequip button text with the item status line.

## 1.0.7

- Add an Equip/Unequip toggle beside the selected item's equipment status.

## 1.0.6

- Add an action to unequip matching backpack items while keeping them in inventory.

## 1.0.5

- Replace the unsupported copy glyph with a visible SVG copy icon.

## 1.0.4

- Remember the selected tab when opening another save, including across tabs temporarily unavailable for profile-only saves.
- Add a copy-serial button beside the selected item's name.

## 1.0.3

- Accept transferred firmware parts from any gadget firmware pool during item validation.

## 1.0.2

- Bank entries show their slot number to make save-validation warnings easier to locate.

## 1.0.1

- Level cap 70 (game update): characters above level 60 could not be saved,
  and the level box clamped to 60. Character, specialization and item level
  caps now follow the game data (character 70, specialization 701).
- Heavy weapons: cooldown, magazine, DPS, sell value and name prefixes
  ("Junk-Drunk Sidewinder", "Eager Sprezzatura"), matching in-game cards.
- Ripper weapons: magazine, reload and DPS including the charge-up time.
- Shot cost line ("2/Shot") on weapons that use more than one round per shot.
- Weapon names no longer change between runs when two licensed-part tags match.

## 1.0.0

First release.

- Item editor for backpack, equipped gear, bank and Lost Loot (weapons, heavy
  weapons, shields, ordnance, repkits, enhancements, class mods): every part in
  a searchable dropdown limited to its slot, add/remove parts, level,
  favorite/junk, serial codes, duplicate, move, delete, build new items.
- Item card with full in-game name (stat and licensed-part prefixes), rarity (incl. pearlescent), manufacturer logo, element,
  firmware, effect text with real numbers and red flavour text.
- Weapon stats computed from the game data and checked against in-game cards:
  damage, accuracy, fire rate (incl. burst weapons), magazine, reload time,
  DPS, elemental DPS and chance, splash radius, crit, approximate sell value.
  Base stats for shields, ordnance and repkits.
- Validity check of every item against the game data; confirmation before
  saving items the game would reject; mod-only parts recognised.
- Scale an item, the backpack or the bank to the character level.
- Character level/XP, specialization, difficulty, True Mode, spawn checkpoint.
- Cash, eridium, SDU tokens, Vault Card tokens, ammo.
- UVH 1-7 unlock, SDU upgrades, equipment slots.
- Missions: complete story (game's own skip records), sets, missions,
  objective states.
- Cosmetics: equip and unlock.
- Automatic backup of the character and profile on open; saving blocked while
  the game runs; byte-identical writes; capacity checks; undo/redo.

# BL4 Save Editor 1.0.14

This is the first release of this fork. It builds on the original BL4 Save Editor with level 70 support, updated game data, and improvements to inventory management.

## What's new

Earlier updates added support for character and item levels up to 70 and specialization levels up to 701, updated the game database, and improved heavy weapon and Ripper stats, weapon names, and shot-cost information.

- Accepts valid firmware transferred between supported gadget pools. #3
- Keeps the selected page and remembers selected items separately for each save and inventory view during the app session. #1
- Adds a serial-copy icon and confirmation, an Equip/Unequip action, and bank slot numbers. #1 #2
- Warns when adding a duplicate weapon roll, even when its level differs, with options to overwrite, add anyway, or cancel. #2
- Highlights unsaved changes on the Save button and in the confirmation dialog. #2
- Adds Up and Down arrow navigation in the Backpack and Bank item lists. #2

## Installation

Download `BL4SaveEditor-1.0.14.exe` and `bl4db.json.gz` from the release assets into the same folder, then run the executable. The editor uses the database file beside it; the same database is also embedded in the executable.

Close Borderlands 4 before saving edits. The editor creates backups when opening saves; see the [release README](https://github.com/RealRaven2000/borderlands4-saveeditor/blob/v1.0.14/docs/releases/1.0.14/README.md) for details.

The database was generated from the game files available for testing, including installed content. Coverage of every Ultimate Edition item has not been independently verified.

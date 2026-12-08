# BL4 Save Editor 1.0.14

## Install and run

1. Download `BL4SaveEditor-1.0.14.exe` and `bl4db.json.gz` from the release assets into the same folder.
2. Quit Borderlands 4 completely. The editor blocks saving while the game is running.
3. Consider disabling Steam Cloud while editing, or choose the local saves if Steam asks which copy to keep.
4. Run `BL4SaveEditor-1.0.14.exe`. The editor looks for saves in `Documents\My Games\Borderlands 4\Saved\SaveGames\<steamid>\Profiles\client`.
5. Select a character, make changes, and use **Save** or Ctrl+S.

The editor backs up the character and profile files in `bl4editor_backups` beside your saves when they are opened. To restore a backup, copy it over the original `.sav` file and remove the timestamp from its filename.

## Database

The included `bl4db.json.gz` is the database used when testing this fork. It was generated from installed game data and may reflect installed content or mods. The editor also embeds this database; a file named `bl4db.json.gz` beside the executable takes precedence over the embedded copy. Coverage of all Ultimate Edition content has not been independently verified.

## Source and issues

Source code and issue tracking: https://github.com/RealRaven2000/borderlands4-saveeditor

This project is not affiliated with Gearbox Software or 2K.

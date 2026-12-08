# Building your own game database

The editor uses a compressed database of item definitions and other game data. A copy is embedded in the executable, and a file named `bl4db.json.gz` beside the executable takes precedence. You only need to build a database yourself when you want to use data from your own game installation or update it after a game patch.

The database reflects the game files available on the machine used to generate it, including installed content and, by default, mod PAKs. It does not grant access to downloadable content. The scripts read the game files and write extracted data under this repository; they do not modify the game installation.

## Requirements

- Windows, a local Borderlands 4 installation, and the content you want represented in the database.
- Python 3.11 and Rust with Cargo.
- The `bl4` NCS parser from [monokrome/bl4](https://github.com/monokrome/bl4), built as `bl4.exe`.
- `oo2core_9_win64.dll`, available with retoc, for Oodle decompression. By default the scripts look for it at `%USERPROFILE%\.cargo\bin\oo2core_9_win64.dll`.

The default parser location is `third_party\bl4\target\release\bl4.exe` in this repository. For example, from a PowerShell window at the repository root:

```powershell
git clone https://github.com/monokrome/bl4.git third_party/bl4
cargo build --release --manifest-path third_party/bl4/Cargo.toml -p bl4-cli
```

If the checkout already exists, use it instead of cloning again. You can also use a parser built elsewhere with the `--bl4` option below. The local `third_party/bl4` checkout and `build` output are ignored by Git.

## Configure paths

The extractor defaults to the standard Steam installation at `C:\Program Files (x86)\Steam\steamapps\common\Borderlands 4`. If your game is elsewhere, set `BL4_GAME` to the game installation folder, not its `Paks` subfolder. In Steam, **Manage → Browse local files** opens that folder.

In PowerShell, set the paths needed on your machine for the current session:

```powershell
$env:BL4_GAME = 'D:\SteamLibrary\steamapps\common\Borderlands 4'
$env:OODLE_DLL = 'C:\path\to\oo2core_9_win64.dll'
```

Only set those variables if the defaults do not apply. The extractor also searches the game's downloaded patch folder under `Documents\My Games\Borderlands 4\Saved\PersistentDownloadDir\Gearbox\Patch`. Set `BL4_PATCH_ROOT` if that folder is elsewhere.

## Extract and build

Run these commands from the editor repository root:

```powershell
py -3.11 tools/extract_game_data.py build/gamedata/installed
py -3.11 tools/extract_game_data.py build/gamedata/vanilla --vanilla
py -3.11 tools/build_db.py --out build/bl4db-candidate.json.gz
```

The first extraction includes detected mod PAKs; the `--vanilla` extraction excludes PAKs whose names do not begin with `pakchunk`. The builder compares the two sets to flag mod-added entries. Both extractions also consider downloaded patch PAKs. Read their output and investigate warnings or missing tables before using the candidate.

For a parser outside the default location, add `--bl4 'C:\path\to\bl4.exe'` to each extraction command. The extractor writes a `sources.json` file in each output folder showing the PAK selected for each extracted payload. Inspect it to understand which installed content or mods contributed data.

## Test and use the database

The command above writes a candidate under `build`, leaving the tracked database unchanged. To test it, copy the candidate beside a test executable and name it exactly `bl4db.json.gz`. This overrides the embedded database. Check representative characters and items, including content and mods you expect to support, before distributing it.

To embed an approved candidate in a new build, copy it to `data\bl4db.json.gz`, rebuild the editor, and test the resulting executable. The default builder output is also `data\bl4db.json.gz` if `--out` is omitted, so using `--out` first avoids overwriting it while experimenting. If your copy operation preserves an old modification time, update the file timestamp or otherwise ensure Cargo recompiles the database before relying on the embedded copy.

```powershell
Copy-Item build/bl4db-candidate.json.gz data/bl4db.json.gz
(Get-Item data/bl4db.json.gz).LastWriteTime = Get-Date
cargo test -p bl4core
cargo build --release -p bl4-save-editor
```

When sharing a database or editor build, identify the game version and installed content used to produce it, and disclose any included mod data.

# w3e-rs

Reader and writer for `war3map.w3e`, the terrain: tilesets and per grid
point the ground height, water, texture, cliffs and flags; a text form of
the header, and the points on their own beside it. [wc3-mcp](../wc3-mcp)'s terrain tools are built on it; the
wc3-rs editor opens `.w3e` as the header's text with inlay hints.

## At a glance

- **Code:** `src/lib.rs` (`parse`, `to_bytes`, `Terrain`: `point_mut`,
  `flags_version`, `set_version`, `world`; `Point`), `src/text.rs`
  (`Header`, `Header::apply`, `hint`, `Usage`), `src/points.rs` (the
  points' file, `join` with the header), `src/main.rs` (CLI:
  `w3e-rs file` check; `--info`: tilesets, size, points per texture).
- **Build / test:** `cargo test`; `W3E_CORPUS=<folder of map folders>
  cargo test --release corpus -- --ignored`. Exact on the game folder's
  272 maps (~4 million points), as text and points too.

## Rules

- **Exact:** a point keeps its fields as stored and reads its flags from
  them, so unnamed bits survive.
- A grid bigger than the file's bytes fails before anything is allocated.
  Errors are `parser_rs::BinError` with the offset.
- `set_version` moves every point's flags between 11 and 12, refusing a
  point the new version can't hold.
- Version 12 follows how other tools read Reforged maps; no map here is
  one, only tests check it.
- **The text has no comments:** what values mean is `text::hint`'s (which
  games write the version, custom tilesets, each texture with its point
  count from `Usage` and names from the game's files, size in cells, world
  span).
- **`Header::apply`** puts text onto the file it came from, keeping its
  points: the grid size can't change; textures are told by their codes
  (moved or added, the points are renumbered; another code in one's place
  retextures its points; removing a used one, or replacing one while others
  move, is refused: `Refused` names the field); a new version moves the flags;
  a field left out keeps the file's value. Unchanged text gives the exact
  bytes.

## Reference: format (little-endian)

| type        | field                                                        |
|-------------|--------------------------------------------------------------|
| char[4]     | `W3E!`                                                       |
| int         | version: 11; 12 in Reforged                                  |
| char        | base tileset letter (`L` ...; names in `UI\WorldEditData.txt` `[TileSets]`) |
| int         | custom tilesets: 1 / 0                                       |
| int, char[4] × a | ground textures (`TerrainArt\Terrain.slk`: `Ldrt` ...)  |
| int, char[4] × b | cliff textures (`TerrainArt\CliffTypes.slk`: `CLdi` ...) |
| int, int    | width, height: points (cells + 1)                            |
| float, float | X, Y of the bottom-left point                               |
|             | `width × height` points, row by row from the bottom:         |
| u16         | ground height; `0x2000` is zero                              |
| u16         | water height (low 14 bits), map edge (bit 14)                |
| u8 / u16    | ground texture and flags                                     |
| u8          | ground variation (low 5), cliff variation (high 3)           |
| u8          | cliff level (low 4), cliff texture (high 4; 15 none)         |

Texture and flags: v11 a byte — 4 bits texture, `0x10` ramp, `0x20`
blight, `0x40` water, `0x80` boundary; v12 two bytes — 6 bits texture,
`0x40` ramp, `0x80` blight, `0x100` water, `0x200` boundary (a point is 8
bytes). Points are 128 world units apart: (`x`, `y`) is at offset + 128 ×
(`x`, `y`).

**Points on their own** (`war3map.w3e.bin` beside `war3map.w3e.bni`, for
version control): `src/points.rs` has the table.

**Text:** BNI, one `[w3e]` section, no points.

```ini
[w3e]
version=11
tileset=L
custom_tilesets=0
ground=Ldrt,Ldro,Lgrs
cliffs=CLdi
width=97
height=97
offset_x=-6144
offset_y=-6144
```

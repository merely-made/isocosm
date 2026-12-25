# Exchange formats

What Isocosm writes to and reads from the `Isocosm` folder in a person's
documents, so another program can produce or consume the same files. The code
is `crates/isocosm-native/src/portable.rs` and its `portable/` modules for
`.isocosm`, `shared/isometer/crates/isometer-mesh/src/vox.rs` for `.vox`,
`shared/wing-formats` for `.chronicle`, and
`shared/isometer/crates/isometer-render/src/skinned/export.rs` for `.glb`.

| File | Holds | Saved | Brought in |
| --- | --- | --- | --- |
| `.isocosm` | a character, a character's things, journal entries, or a piece of ground | yes | yes |
| `.vox` | ground and buildings as MagicaVoxel models | yes | yes |
| `.chronicle` | a creature's identity and deeds | yes | yes |
| `.glb` | a character's look as a binary glTF 2.0 model | yes | no |
| `.cosm` | a whole campaign | yes | yes |

Space is the same in every file that carries cells: +x east, +y up, +z south,
right-handed, one cell a foot (304,800 micrometres) on a side.

## `.isocosm`

UTF-8 JSON, one object.

| Field | Type | Meaning |
| --- | --- | --- |
| `format` | string | always `"isocosm.asset"` |
| `version` | integer | `1`. A reader refuses any other number, naming the file newer or older. |
| `producer` | object, optional | `name` and `version` of the program that wrote the file |
| `sources` | array, optional | the content packs the file's records draw on |
| `kind` | string | `"character"`, `"items"`, `"journal"` or `"map"` |
| `asset` | object | the record for that kind, below |

Each entry of `sources` has `pack` (the pack's id), `version`, `hash` (the
pack's content hash, as pinned by the campaign), and the pack's own `license`
and `credit` lines where its manifest gives them. A character or an inventory
made with a pack under an attribution or share-alike license carries that
license and credit with it; a program that republishes the file keeps them.

Unknown fields are ignored on reading. A field marked optional is left out when
empty.

### `character`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | string | the character's identity, kept across campaigns and games; letters, digits, `:`, `-`, `_`, up to 128 |
| `name` | string | up to the table's name limit |
| `tags` | array of strings, optional | up to 32, each up to 128 bytes; a tag starting `look:` names the look the character starts from |
| `appearance` | object, optional | what was changed from that look: `layers` maps a slot (`body`, `hair`) to a layer name, or to an empty string for none, up to 16 entries with names of letters, digits, `:`, `-`, `_` up to 48 bytes; `palette` maps a colour index, written as a string, to `[r, g, b]`, up to 32 entries. A layer the receiving table's packs do not have is left out when the character is drawn. |
| `body` | object, optional | `lineage` (the name of the kind of body) and `seed` (unsigned 64-bit). The body is regrown from these where the receiving world has that lineage; otherwise the character arrives in that world's ordinary body. |
| `sheet` | object, optional | `edition` (a pack set's edition id), `sheet` (`system` and `fields`), and `creation` where the edition keeps a creation draft |
| `inventory` | object, optional | an `items` record |
| `journal` | object, optional | a `journal` record: what is written about this character |
| `bonds` | array, optional | each `kind`, `with` (another character's `id` or name), `value`, `toward` |
| `chronicle` | string, optional | a `.chronicle` file in standard base64 with padding |

A sheet field's value is one of `{"Int": n}`, `{"Text": s}`, `{"Bool": b}`,
`{"Float": x}`, `{"List": [...]}` or `{"Map": {...}}`.

A file saved by someone who does not play the character holds only `id`,
`name`, the `look:` tags, `appearance` and a chronicle with no deeds.

### `items`

`inventory` holds `items`, a map from item id to an item (`id`, `template`,
`name`, `quantity`, `tags`, `modifiers`, `appearance_layers`, `material`), and
`equipped`, a map from slot to item id. `weapon_damage` optionally maps an item
id to its damage text.

### `journal`

`entries` is an array of `kind` (`Person`, `Place`, `Group`, `Event` or
`Note`), `name`, `text`, optional `tags`, and `reach` (`Everyone`, `Gm` or
`Author`). `links` is an optional array of `from` and `to`, each a pair of
kind and name, with `words` and `reach`.

### `map`

| Field | Type | Meaning |
| --- | --- | --- |
| `size` | three integers | cells east, up and south; each 1 to 512 |
| `materials` | array of strings | material names, up to 256; a run's material number is its place in this list counted from 1 |
| `runs` | array of pairs | `[count, material]`, material `0` for empty |

The runs cover the whole box once, in order of x, then z, then y: the cell at
position `n` is `x = n mod size[0]`, `z = (n / size[0]) mod size[2]`,
`y = n / (size[0] * size[2])`. The counts add up to the box's volume. A
material name the receiving world lacks becomes the material nearest in
colour. A piece may hold at most 4,000,000 filled cells.

A region is 2,048 feet on a side, more than one map file holds. Whole regions
are saved as `.vox`; a piece of one, up to 512 feet a side, is saved as a map.

## `.vox`

MagicaVoxel version 150 with a scene graph.

- A cell at world `(x, y, z)` is the file's voxel `(x, -z - 1, y)` before the
  scene is centred, so east stays +x, up becomes the file's +z and the picture
  is not mirrored.
- A shape longer than 256 cells on a side is split into models of at most 256,
  each trimmed to what it holds and placed by an `nTRN` translation under one
  `nGRP`. The scene stands on the file's ground plane, centred on x and y.
- The palette is written as `RGBA`. Colour index 0 is empty.
- Reading takes frame 0 of each transform and the first model of each shape,
  and leaves out a node or layer marked `_hidden`. A file with no scene graph
  gives its first model. A file with no `RGBA` chunk uses MagicaVoxel's
  default palette. Rotations (`_r`) are applied.
- A colour becomes the receiving world's material nearest to it.
- Reading stops at 4,000,000 filled cells, 20,000 nodes or a depth of 32, and
  the result may be at most 512 cells on a side.

A whole region written as `.vox` holds its surface and what stands on it, for
other tools; it is larger than this game brings back in.

## `.chronicle`

The wing's shared creature record: 8 bytes `MESOCHRN`, a 16-bit little-endian
version, then the record (`species`, `parts`, `deeds`) in postcard, as
`shared/wing-formats` frames it. The VTT writes one deed that holds the
character's `id` and name, then the lines of history the person saving it may
see. `species` is a number; the VTT derives it from the lineage's name, and the
lineage's name itself travels in the `.isocosm` file's `body`.

## `.glb`

Binary glTF 2.0: one skinned mesh with `POSITION`, `NORMAL`, `COLOR_0` (linear
RGB, the look's own colours), `JOINTS_0`, `WEIGHTS_0` and `_PALETTE` (each
vertex's colour slot), one skin, and one material with `metallicFactor` 0 and
`roughnessFactor` 1. Positions are in the body's own voxel units. It carries
the character's look only: no sheet, history or identity.

## `.cosm`

A saved Cosmograph world. The tabletop's campaign is one: the ledger the table
keeps, written by `crates/isonetry/src/family.rs`, with its earlier turns in a
`.cosm.history` file beside it. It is the campaign's own save file moved as it
is, not an exchange format for other programs. Campaigns saved before
2026-12-24 end in `.family`; the app renames one, with its history, the first
time it is opened.

## What does not travel yet

- A whole region as ground that can be brought back in (only pieces up to 512
  feet a side go both ways).
- A body's exact shape into a world that lacks its lineage.
- Mesocosm and Eponym do not read or write these files. The `.chronicle`
  record is the one the three share in code.

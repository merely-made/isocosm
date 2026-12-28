use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

use isometer_mesh::bake::Palette;
use isometer_mesh::figure::{self, Sculpt};
use isometer_mesh::voxel::{Rgb, Voxels};
use isocosm_core::Look;
#[cfg(test)]
use isometer_core::Style;
use isometer_core::StyleTable;
use serde::Deserialize;

mod creator;
mod items;
#[cfg(test)]
mod tests;

pub(crate) use creator::{Bakes, LookDraft};
pub(crate) use items::ItemLook;
use items::ItemTables;

pub(crate) const PROP_CLASS: &str = "prop-";
pub(crate) const LOOK_TAG: &str = "look:";
pub(crate) const LOOKS: [&str; 8] =
    ["traveler", "hero", "knight", "scavenger", "goblin", "orc", "skeleton", "wolf"];

const CORE: &str = include_str!("../../isocosm-system/examples/packs/core/appearance.toml");

const CORE_FILES: &[(&str, &[u8])] = &[(
    "appearance/hood.vox",
    include_bytes!("../../isocosm-system/examples/packs/core/appearance/hood.vox"),
)];

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Swatch {
    pub(crate) index: u8,
    pub(crate) label: String,
    #[serde(deserialize_with = "colours::deserialize")]
    pub(crate) colours: Vec<Rgb>,
}

#[derive(Clone, Debug)]
pub(crate) struct Resolved {
    pub(crate) voxels: Voxels,
    pub(crate) palette: Palette,
    pub(crate) cuts: Vec<Sculpt>,
    pub(crate) articulated: bool,
    pub(crate) key: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct LookInput {
    pub(crate) sprite: String,
    pub(crate) appearance: Option<Look>,
    pub(crate) items: Vec<ItemLook>,
}


#[derive(Clone, Debug, Default)]
pub(crate) struct LayerSource {
    sculpt: Option<Sculpt>,
    fills: Vec<[i32; 7]>,
    points: Vec<[i32; 4]>,
    loaded: Option<Voxels>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct PaletteEntry {
    #[serde(default, deserialize_with = "colours::deserialize")]
    colours: Vec<Rgb>,
    from: Option<String>,
    #[serde(default)]
    set: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClassEntry {
    palette: String,
    #[serde(default)]
    layers: BTreeMap<String, String>,
    #[serde(default)]
    style: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayerEntry {
    sculpt: Option<Sculpt>,
    #[serde(default)]
    fills: Vec<[i32; 7]>,
    #[serde(default)]
    points: Vec<[i32; 4]>,
    file: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileFormat {
    #[allow(dead_code)]
    format: Option<u32>,
    size: Option<[i32; 3]>,
    slots: Option<Vec<String>>,
    #[serde(default)]
    palettes: BTreeMap<String, PaletteEntry>,
    #[serde(default)]
    classes: BTreeMap<String, ClassEntry>,
    #[serde(default)]
    choices: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    swatches: Vec<Swatch>,
    #[serde(default)]
    matter: BTreeMap<String, String>,
    #[serde(default)]
    item_sorts: BTreeMap<String, String>,
    #[serde(default)]
    sorts: BTreeMap<String, items::SortEntry>,
    #[serde(default)]
    materials: BTreeMap<String, String>,
    #[serde(default)]
    makes: BTreeMap<String, items::MakeEntry>,
    #[serde(default)]
    conditions: BTreeMap<String, items::ConditionEntry>,
    #[serde(default)]
    layers: BTreeMap<String, LayerEntry>,
    #[serde(default)]
    styles: StyleTable,
}

#[derive(Clone, Debug)]
pub struct Library {
    size: [i32; 3],
    slots: Vec<String>,
    palettes: BTreeMap<String, PaletteEntry>,
    classes: BTreeMap<String, ClassEntry>,
    choices: BTreeMap<String, Vec<String>>,
    swatches: Vec<Swatch>,
    items: ItemTables,
    matter: BTreeMap<String, Rgb>,
    layers: BTreeMap<String, LayerSource>,
    styles: StyleTable,
    fingerprint: u64,
}

impl Default for Library {
    fn default() -> Self {
        Self::core()
    }
}

impl Library {
    fn empty() -> Self {
        Self {
            size: [1, 1, 1],
            slots: Vec::new(),
            palettes: BTreeMap::new(),
            classes: BTreeMap::new(),
            choices: BTreeMap::new(),
            swatches: Vec::new(),
            items: ItemTables::default(),
            matter: BTreeMap::new(),
            layers: BTreeMap::new(),
            styles: StyleTable::default(),
            fingerprint: 0,
        }
    }

    pub fn core() -> Self {
        let mut library = Self::empty();
        library
            .overlay(CORE, &|path: &str| {
                CORE_FILES
                    .iter()
                    .find(|(name, _)| *name == path)
                    .map(|(_, bytes)| bytes.to_vec())
                    .ok_or_else(|| format!("the core pack has no file {path}"))
            })
            .expect("the core pack's appearance.toml parses");
        library
    }

    pub fn overlay(
        &mut self,
        text: &str,
        read: &dyn Fn(&str) -> Result<Vec<u8>, String>,
    ) -> Result<(), String> {
        let file: FileFormat = toml::from_str(text).map_err(|error| error.to_string())?;
        let mut styles = self.styles.clone();
        styles.overlay(file.styles.clone());
        styles.validate()?;
        for (name, class) in &file.classes {
            if let Some(tag) = &class.style {
                styles
                    .resolve(tag)
                    .map_err(|_| format!("class {name} names undeclared style {tag:?}"))?;
            }
        }
        let mut layers = BTreeMap::new();
        for (name, entry) in file.layers {
            let loaded = match &entry.file {
                Some(path) => Some(load_layer(path, &read(path)?)?),
                None => None,
            };
            layers.insert(
                name,
                LayerSource {
                    sculpt: entry.sculpt,
                    fills: entry.fills,
                    points: entry.points,
                    loaded,
                },
            );
        }
        if let Some(size) = file.size {
            if size.iter().any(|d| *d <= 0) {
                return Err("an appearance frame needs a positive size".into());
            }
            self.size = size;
        }
        if let Some(slots) = file.slots {
            self.slots = slots;
        }
        self.palettes.extend(file.palettes);
        self.classes.extend(file.classes);
        self.choices.extend(file.choices);
        for (key, colour) in &file.matter {
            self.matter.insert(key.clone(), parse_colour(colour)?);
        }
        self.items.extend(ItemTables {
            item_sorts: file.item_sorts,
            sorts: file.sorts,
            materials: file.materials,
            makes: file.makes,
            conditions: file.conditions,
        });
        self.layers.extend(layers);
        self.styles = styles;
        for swatch in file.swatches {
            self.swatches.retain(|held| held.index != swatch.index);
            self.swatches.push(swatch);
        }
        self.swatches.sort_by_key(|swatch| swatch.index);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (self.fingerprint, text).hash(&mut hasher);
        self.fingerprint = hasher.finish();
        Ok(())
    }

    pub(crate) fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    pub(crate) fn slots(&self) -> &[String] {
        &self.slots
    }

    pub(crate) fn classes(&self) -> impl Iterator<Item = &str> {
        self.classes.keys().map(String::as_str)
    }

    #[cfg(test)]
    pub(crate) fn style(&self, sprite: &str) -> Style {
        self.classes
            .get(sprite)
            .and_then(|class| class.style.as_deref())
            .and_then(|tag| self.styles.resolve(tag).ok())
            .unwrap_or_default()
    }

    pub(crate) fn choices(&self, slot: &str) -> &[String] {
        self.choices.get(slot).map(Vec::as_slice).unwrap_or(&[])
    }

    pub(crate) fn swatches(&self) -> &[Swatch] {
        &self.swatches
    }

    pub(crate) fn slot_layer<'a>(
        &'a self,
        sprite: &str,
        overrides: Option<&'a Look>,
        slot: &str,
    ) -> Option<&'a str> {
        overrides
            .and_then(|look| look.layers.get(slot))
            .or_else(|| self.classes.get(sprite)?.layers.get(slot))
            .map(String::as_str)
    }

    pub(crate) fn colour(&self, sprite: &str, overrides: Option<&Look>, index: u8) -> Option<Rgb> {
        if let Some(colour) = overrides.and_then(|look| look.palette.get(&index)) {
            return Some(*colour);
        }
        let class = self.classes.get(sprite)?;
        self.palette(&class.palette, 0).ok()?.get(index as usize).copied()
    }

    pub(crate) fn looks(&self) -> Vec<&str> {
        let bound = |look: &&str| self.classes.contains_key(*look);
        let more = self.classes().filter(|class| {
            !class.starts_with(PROP_CLASS) && !LOOKS.contains(class)
        });
        LOOKS.iter().copied().filter(bound).chain(more).collect()
    }

    pub(crate) fn person(&self, tags: &[String], appearance: Option<&Look>) -> LookInput {
        let named = tags.iter().filter_map(|tag| tag.strip_prefix(LOOK_TAG));
        let class = named.filter(|look| self.classes.contains_key(*look)).next();
        self.worn(class.unwrap_or(LOOKS[0]), appearance)
    }

    pub(crate) fn worn(&self, sprite: &str, appearance: Option<&Look>) -> LookInput {
        let known = |slot: &String, layer: &String| {
            self.slots.contains(slot) && (layer.is_empty() || self.layers.contains_key(layer))
        };
        let fitted = appearance.map(|held| Look {
            layers: held
                .layers
                .iter()
                .filter(|(slot, layer)| known(slot, layer))
                .map(|(slot, layer)| (slot.clone(), layer.clone()))
                .collect(),
            palette: held.palette.clone(),
        });
        LookInput {
            sprite: sprite.to_owned(),
            appearance: fitted.filter(|held| !held.is_empty()),
            items: Vec::new(),
        }
    }

    pub(crate) fn resolve(
        &self,
        sprite: &str,
        overrides: Option<&Look>,
        items: &[ItemLook],
    ) -> Result<Resolved, String> {
        let class = self
            .classes
            .get(sprite)
            .ok_or_else(|| format!("no pack binds the class `{sprite}`"))?;
        let mut names: Vec<&str> = Vec::new();
        for slot in &self.slots {
            if let Some(name) = self.slot_layer(sprite, overrides, slot) {
                if !name.is_empty() {
                    names.push(name);
                }
            }
        }
        let mut colours = self.palette(&class.palette, 0)?;
        if let Some(look) = overrides {
            for (index, colour) in &look.palette {
                set_colour(&mut colours, *index as usize, *colour);
            }
        }
        let [dx, dy, dz] = self.size;
        let layers = names.iter().map(|name| self.layer(name)).collect::<Result<Vec<_>, _>>()?;
        let cuts: Vec<_> = layers.iter().filter_map(|layer| layer.sculpt).collect();
        let mut figure = (self.size == [10, 24, 8])
            .then(|| figure::dress(&cuts, &mut colours)).flatten();
        let mut frame = Voxels::new(dx, dy, dz);
        for layer in layers {
            if figure.is_none() || layer.sculpt.is_none() {
                draw(&mut frame, layer, |x, y, z, index| Some((x, y, z, index)));
            }
        }
        let drawn = self.draw_items(&mut frame, &mut colours, items)?;
        let is_articulated = figure.is_some();
        if let Some(fine) = &mut figure {
            figure::over(fine, &frame);
        }
        let voxels = figure.unwrap_or(frame);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (self.fingerprint, &names, &drawn, &colours).hash(&mut hasher);
        Ok(Resolved {
            voxels,
            palette: Palette::new(colours),
            cuts,
            articulated: is_articulated,
            key: hasher.finish(),
        })
    }

    pub(super) fn layer(&self, name: &str) -> Result<&LayerSource, String> {
        self.layers
            .get(name)
            .ok_or_else(|| format!("no pack declares the layer `{name}`"))
    }

    fn palette(&self, name: &str, depth: usize) -> Result<Vec<Rgb>, String> {
        if depth > 16 {
            return Err(format!("the palette `{name}` derives from itself"));
        }
        let entry = self
            .palettes
            .get(name)
            .ok_or_else(|| format!("no pack declares the palette `{name}`"))?;
        let mut colours = match &entry.from {
            Some(base) => self.palette(base, depth + 1)?,
            None => Vec::new(),
        };
        for (i, colour) in entry.colours.iter().enumerate() {
            if colours.len() <= i {
                colours.resize(i + 1, [255, 0, 255]);
            }
            colours[i] = *colour;
        }
        for (index, colour) in &entry.set {
            let i: usize = index
                .parse()
                .map_err(|_| format!("palette `{name}` sets `{index}`, which is not an index"))?;
            if colours.len() <= i {
                colours.resize(i + 1, [255, 0, 255]);
            }
            colours[i] = parse_colour(colour)?;
        }
        Ok(colours)
    }
}

pub(super) fn set_colour(colours: &mut Vec<Rgb>, i: usize, colour: Rgb) {
    if colours.len() <= i {
        colours.resize(i + 1, [255, 0, 255]);
    }
    colours[i] = colour;
}

pub(super) fn draw(
    voxels: &mut Voxels,
    layer: &LayerSource,
    place: impl Fn(i32, i32, i32, u8) -> Option<(i32, i32, i32, u8)>,
) {
    let mut put = |x: i32, y: i32, z: i32, index: u8| {
        if let Some((x, y, z, index)) = place(x, y, z, index) {
            voxels.set(x, y, z, index);
        }
    };
    if let Some(loaded) = &layer.loaded {
        for (x, y, z, index) in loaded.iter() {
            put(x, y, z, index);
        }
    }
    for [x0, x1, y0, y1, z0, z1, index] in &layer.fills {
        for z in *z0..*z1 {
            for y in *y0..*y1 {
                for x in *x0..*x1 {
                    put(x, y, z, *index as u8);
                }
            }
        }
    }
    for [x, y, z, index] in &layer.points {
        put(*x, *y, *z, *index as u8);
    }
}

fn load_layer(path: &str, bytes: &[u8]) -> Result<Voxels, String> {
    if path.ends_with(".vox") {
        let (voxels, _) = isometer_mesh::bake::load_vox(bytes)
            .ok_or_else(|| format!("`{path}` is not a readable .vox"))?;
        return Ok(voxels);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| format!("`{path}` is not text"))?;
    let entry: LayerEntry = toml::from_str(text).map_err(|error| format!("{path}: {error}"))?;
    if entry.file.is_some() {
        return Err(format!("`{path}` names another file; a layer file holds its own voxels"));
    }
    let width = entry.fills.iter().map(|f| f[1]).chain(entry.points.iter().map(|p| p[0] + 1));
    let height = entry.fills.iter().map(|f| f[3]).chain(entry.points.iter().map(|p| p[1] + 1));
    let depth = entry.fills.iter().map(|f| f[5]).chain(entry.points.iter().map(|p| p[2] + 1));
    let mut voxels = Voxels::new(
        width.max().unwrap_or(1).max(1),
        height.max().unwrap_or(1).max(1),
        depth.max().unwrap_or(1).max(1),
    );
    for [x0, x1, y0, y1, z0, z1, index] in &entry.fills {
        voxels.fill(*x0, *x1, *y0, *y1, *z0, *z1, *index as u8);
    }
    for [x, y, z, index] in &entry.points {
        voxels.set(*x, *y, *z, *index as u8);
    }
    Ok(voxels)
}

pub(crate) fn parse_colour(text: &str) -> Result<Rgb, String> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    let channel = |i: usize| {
        hex.get(i..i + 2)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
            .ok_or_else(|| format!("`{text}` is not a #rrggbb colour"))
    };
    if hex.len() != 6 {
        return Err(format!("`{text}` is not a #rrggbb colour"));
    }
    Ok([channel(0)?, channel(2)?, channel(4)?])
}

pub(crate) fn colour_hex([r, g, b]: Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

mod colours {
    use super::*;
    use serde::Deserializer;

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Rgb>, D::Error> {
        let texts = Vec::<String>::deserialize(d)?;
        texts
            .iter()
            .map(|text| parse_colour(text).map_err(serde::de::Error::custom))
            .collect()
    }
}

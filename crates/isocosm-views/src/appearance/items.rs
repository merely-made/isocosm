use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ItemLook {
    pub template: String,
    pub kind: Option<String>,
    pub hand: String,
    pub material: Option<String>,
    pub grade: Option<String>,
    pub condition: Option<String>,
    pub seed: u64,
}

impl ItemLook {
    pub fn of(item: &isocosm_campaign::ItemInstance, slot: isocosm_campaign::EquipmentSlot) -> Self {
        use isocosm_campaign::EquipmentSlot;
        let hand = match slot {
            EquipmentSlot::MainHand => "main",
            EquipmentSlot::OffHand => "off",
            EquipmentSlot::Body => "body",
            _ => "other",
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        item.id.0.hash(&mut hasher);
        Self {
            template: item.template.clone(),
            kind: item.tags.first().cloned(),
            hand: hand.to_owned(),
            material: item.material.clone(),
            grade: item.make.as_ref().and_then(|make| make.grade.clone()),
            condition: item.condition.clone(),
            seed: hasher.finish(),
        }
    }

    pub(super) fn order(&self) -> u8 {
        match self.hand.as_str() {
            "body" => 0,
            "other" => 1,
            "off" => 2,
            _ => 3,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SortEntry {
    hand: String,
    shapes: Vec<String>,
    material: Option<String>,
    #[serde(default)]
    materials: Vec<String>,
    #[serde(deserialize_with = "colour::deserialize")]
    secondary: Rgb,
    #[serde(deserialize_with = "colour::deserialize")]
    accent: Rgb,
    #[serde(deserialize_with = "colour::deserialize")]
    detail: Rgb,
    #[serde(default)]
    jitter: u8,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MakeEntry {
    #[serde(default)]
    shade: i16,
    accent: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ConditionEntry {
    #[serde(default)]
    shade: i16,
    #[serde(default)]
    fade: f32,
    #[serde(default)]
    chip: f32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ItemTables {
    #[serde(default)]
    pub(super) item_sorts: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) sorts: BTreeMap<String, SortEntry>,
    #[serde(default)]
    pub(super) materials: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) makes: BTreeMap<String, MakeEntry>,
    #[serde(default)]
    pub(super) conditions: BTreeMap<String, ConditionEntry>,
}

impl ItemTables {
    pub(super) fn extend(&mut self, other: ItemTables) {
        self.item_sorts.extend(other.item_sorts);
        self.sorts.extend(other.sorts);
        self.materials.extend(other.materials);
        self.makes.extend(other.makes);
        self.conditions.extend(other.conditions);
    }

    pub(super) fn material_keys(&self) -> Vec<&str> {
        self.materials.keys().map(String::as_str).collect()
    }
}

pub(super) struct ItemDraw<'a> {
    pub(super) layer: &'a str,
    pub(super) mirror: bool,
    pub(super) base: u8,
    pub(super) colours: [Rgb; 4],
    pub(super) chip: f32,
    pub(super) seed: u64,
}

impl Library {
    pub fn resolve_item(&self, item: &ItemLook) -> Result<Resolved, String> {
        let [dx, dy, dz] = self.size;
        let mut voxels = Voxels::new(dx, dy, dz);
        let mut colours = Vec::new();
        let drawn = self.draw_items(&mut voxels, &mut colours, std::slice::from_ref(item))?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (self.fingerprint, &drawn, &colours).hash(&mut hasher);
        Ok(Resolved {
            voxels,
            palette: Palette::new(colours),
            key: hasher.finish(),
        })
    }

    pub fn item_variants(&self, item: &ItemLook, count: usize) -> Vec<ItemLook> {
        let materials = self.variant_materials(item);
        let makes: Vec<&str> = self.items.makes.keys().map(String::as_str).collect();
        let conditions: Vec<Option<&str>> = std::iter::once(None)
            .chain(self.items.conditions.keys().map(|key| Some(key.as_str())))
            .collect();
        let mut out = vec![item.clone()];
        for i in 1..count {
            let mut variant = item.clone();
            if !materials.is_empty() {
                variant.material = Some(materials[i % materials.len()].to_owned());
            }
            if !makes.is_empty() {
                variant.grade = Some(makes[i % makes.len()].to_owned());
            }
            variant.condition = conditions[i % conditions.len()].map(str::to_owned);
            variant.seed = item.seed.wrapping_add((i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            out.push(variant);
        }
        out
    }

    pub(super) fn draw_items(
        &self,
        voxels: &mut Voxels,
        colours: &mut Vec<Rgb>,
        items: &[ItemLook],
    ) -> Result<Vec<(String, bool, u8, u64)>, String> {
        if colours.len() < ITEM_PALETTE {
            colours.resize(ITEM_PALETTE, [255, 0, 255]);
        }
        let mut ordered: Vec<&ItemLook> = items.iter().collect();
        ordered.sort_by_key(|item| item.order());
        let mut drawn = Vec::new();
        let dx = self.size[0];
        for item in ordered {
            let Some(look) = self.item_draw(item)? else {
                continue;
            };
            for (i, colour) in look.colours.iter().enumerate() {
                set_colour(colours, look.base as usize + i, *colour);
            }
            let layer = self.layer(look.layer)?;
            draw(voxels, layer, |x, y, z, index| {
                if index == 0 && chipped(look.seed, x, y, z, look.chip) {
                    return None;
                }
                let x = if look.mirror { dx - 1 - x } else { x };
                Some((x, y, z, look.base + index.min(3)))
            });
            drawn.push((look.layer.to_owned(), look.mirror, look.base, look.seed));
        }
        Ok(drawn)
    }

}

pub(super) fn hand_base(hand: &str) -> u8 {
    match hand {
        "main" => 10,
        "off" => 14,
        "body" => 18,
        _ => 22,
    }
}

const ITEM_PALETTE: usize = 26;

impl Library {
    pub(super) fn variant_materials(&self, item: &ItemLook) -> Vec<&str> {
        let sort = self.item_sort(item).and_then(|name| self.items.sorts.get(name));
        match sort {
            Some(sort) if !sort.materials.is_empty() => sort.materials.iter().map(String::as_str).collect(),
            _ => self.items.material_keys(),
        }
    }

    pub fn item_sort(&self, item: &ItemLook) -> Option<&str> {
        self.items
            .item_sorts
            .get(&item.template)
            .or_else(|| self.items.item_sorts.get(&format!("kind:{}", item.kind.as_deref()?)))
            .map(String::as_str)
    }

    pub(super) fn item_draw(&self, item: &ItemLook) -> Result<Option<ItemDraw<'_>>, String> {
        let Some(sort_name) = self.item_sort(item) else {
            return Ok(None);
        };
        let sort = self
            .items
            .sorts
            .get(sort_name)
            .ok_or_else(|| format!("no pack declares the sort `{sort_name}`"))?;
        if sort.shapes.is_empty() {
            return Err(format!("the sort `{sort_name}` has no shapes"));
        }
        let layer = sort.shapes[(item.seed % sort.shapes.len() as u64) as usize].as_str();
        let material = item
            .material
            .as_deref()
            .and_then(|key| self.items.materials.get(key))
            .or_else(|| sort.material.as_deref().and_then(|key| self.items.materials.get(key)))
            .map(|text| parse_colour(text))
            .transpose()?
            .unwrap_or([255, 0, 255]);
        let make = item.grade.as_deref().and_then(|key| self.items.makes.get(key));
        let accent = match make.and_then(|make| make.accent.as_deref()) {
            Some(text) => parse_colour(text)?,
            None => sort.accent,
        };
        let jitter = sort.jitter as i16;
        let offset = |shift: u32| {
            if jitter == 0 {
                0
            } else {
                ((item.seed >> shift) % (2 * jitter as u64 + 1)) as i16 - jitter
            }
        };
        let mut primary = shade(material, make.map_or(0, |make| make.shade));
        for (channel, shift) in [(0, 8), (1, 16), (2, 24)] {
            primary[channel] = (primary[channel] as i16 + offset(shift)).clamp(0, 255) as u8;
        }
        let mut colours = [primary, sort.secondary, accent, sort.detail];
        let condition = item.condition.as_deref().and_then(|key| self.items.conditions.get(key));
        if let Some(condition) = condition {
            for colour in &mut colours {
                *colour = fade(shade(*colour, condition.shade), condition.fade);
            }
        }
        Ok(Some(ItemDraw {
            layer,
            mirror: sort.hand != item.hand && matches!(item.hand.as_str(), "main" | "off"),
            base: hand_base(&item.hand),
            colours,
            chip: condition.map_or(0.0, |condition| condition.chip),
            seed: item.seed,
        }))
    }
}

fn shade(colour: Rgb, by: i16) -> Rgb {
    colour.map(|c| (c as i16 + by).clamp(0, 255) as u8)
}

fn fade(colour: Rgb, by: f32) -> Rgb {
    let by = by.clamp(0.0, 1.0);
    let grey = (colour[0] as f32 * 0.3 + colour[1] as f32 * 0.59 + colour[2] as f32 * 0.11) as f32;
    colour.map(|c| (c as f32 + (grey - c as f32) * by).round() as u8)
}

fn chipped(seed: u64, x: i32, y: i32, z: i32, chip: f32) -> bool {
    if chip <= 0.0 {
        return false;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (seed, x, y, z).hash(&mut hasher);
    (hasher.finish() % 1000) as f32 / 1000.0 < chip
}

mod colour {
    use super::*;
    use serde::Deserializer;

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Rgb, D::Error> {
        let text = String::deserialize(d)?;
        parse_colour(&text).map_err(serde::de::Error::custom)
    }
}

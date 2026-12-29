use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResidencySettings {
    pub headroom: u32,
}

impl Default for ResidencySettings {
    fn default() -> Self {
        Self { headroom: 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rebuild {
    First,
    Requested,
    Extent,
    Headroom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResidencyStats {
    pub horizon: crate::HorizonStats,
    pub resident: usize,
    pub capacity: usize,
    pub loaded: usize,
    pub evicted: usize,
    pub refreshed: usize,
    pub overflow: usize,
    pub rebuilt: Option<Rebuild>,
    pub extent: [u32; 3],
    pub reserved: [i16; 2],
}

#[derive(Clone, Copy, Debug)]
struct Reserve {
    layers: [i16; 2],
    sized: [u32; 3],
    held: [u32; 3],
}

#[derive(Debug)]
pub struct Residency {
    settings: ResidencySettings,
    limits: AtlasLimits,
    resident: BTreeSet<[i16; 3]>,
    projection: u64,
    reserve: Option<Reserve>,
    rebuild: bool,
    stats: ResidencyStats,
    overflow: usize,
    changes: u64,
}

impl Residency {
    pub fn new(settings: ResidencySettings, limits: AtlasLimits) -> Self {
        Self {
            settings,
            limits,
            resident: BTreeSet::new(),
            projection: 0,
            reserve: None,
            rebuild: false,
            stats: ResidencyStats::default(),
            overflow: 0,
            changes: 0,
        }
    }

    pub fn settings(&self) -> ResidencySettings {
        self.settings
    }

    pub fn set_settings(&mut self, settings: ResidencySettings) {
        if settings != self.settings {
            self.settings = settings;
            self.rebuild = true;
        }
    }

    pub fn limits(&self) -> AtlasLimits {
        self.limits
    }

    pub fn set_limits(&mut self, limits: AtlasLimits) {
        if self.limits != limits {
            self.limits = limits;
            self.rebuild = true;
        }
    }

    pub fn capacity(&self) -> usize {
        self.limits.max_bricks()
    }

    pub fn resident(&self) -> &BTreeSet<[i16; 3]> {
        &self.resident
    }

    pub fn stats(&self) -> ResidencyStats {
        self.stats
    }

    pub fn overflow(&self) -> usize {
        self.overflow
    }

    pub fn changes(&self) -> u64 {
        self.changes
    }

    pub fn rebuild(&mut self) {
        self.rebuild = true;
    }

    fn next_projection(&mut self) -> BrickProjectionRevision {
        self.projection += 1;
        BrickProjectionRevision(self.projection)
    }

    fn build(
        &mut self,
        source: &dyn BrickSource,
        framed: &FramedBricks,
        why: Rebuild,
    ) -> Result<BrickMap, String> {
        let headroom = i16::try_from(self.settings.headroom).unwrap_or(i16::MAX);
        let reserve = framed.layers().map(|[low, top]| {
            let layers = [low, top.saturating_add(headroom)];
            let sized = framed.extent(layers);
            let spanned = span_of(&framed.keys);
            let held = [0, 1, 2].map(|axis| sized[axis].max(spanned[axis]));
            Reserve {
                layers,
                sized,
                held,
            }
        });
        let extent = reserve.map_or([1; 3], |reserve| reserve.held);
        let start = self.next_projection();
        let mut map = BrickMap::with_limits(start, self.capacity(), extent, self.limits)
            .map_err(|error| format!("paged brick map: {error}"))?;
        let bytes = fill(source, &framed.keys);
        let revision = self.next_projection();
        map.retarget_with(revision, framed.keys.iter().copied(), |key| {
            brick_in(&framed.keys, &bytes, key)
        })
        .map_err(|error| format!("paged brick map: {error}"))?;
        classify_coverage(&mut map,source);
        let resident: BTreeSet<_> = framed.keys.iter().copied().collect();
        self.stats = ResidencyStats {
            horizon: Default::default(),
            resident: resident.len(),
            capacity: self.capacity(),
            loaded: resident.len(),
            evicted: self.resident.difference(&resident).count(),
            refreshed: 0,
            overflow: framed.overflow,
            rebuilt: Some(why),
            extent,
            reserved: reserve.map_or([0; 2], |reserve| reserve.layers),
        };
        self.resident = resident;
        self.overflow = framed.overflow;
        self.reserve = reserve;
        self.rebuild = false;
        self.changes += 1;
        Ok(map)
    }

    fn update(
        &mut self,
        map: &mut BrickMap,
        source: &dyn BrickSource,
        framed: &FramedBricks,
        dirty: &[[i16; 3]],
    ) -> Result<TerrainRefresh, String> {
        let why = if self.rebuild {
            Some(Rebuild::Requested)
        } else {
            self.outgrown(framed)
        };
        if let Some(why) = why {
            *map = self.build(source, framed, why)?;
            return Ok(TerrainRefresh::Full);
        }

        let (extent, reserved) = self
            .reserve
            .map_or(([1; 3], [0; 2]), |reserve| (reserve.held, reserve.layers));
        let mut stats = ResidencyStats {
            capacity: self.capacity(),
            overflow: framed.overflow,
            extent,
            reserved,
            ..ResidencyStats::default()
        };
        let mut slots = Vec::new();
        let mut incoming = Vec::new();
        if !framed.keys.iter().eq(self.resident.iter()) {
            incoming = framed
                .keys
                .iter()
                .copied()
                .filter(|key| !self.resident.contains(key))
                .collect();
            let bytes = fill(source, &incoming);
            let revision = self.next_projection();
            let delta = map
                .retarget_with(revision, framed.keys.iter().copied(), |key| {
                    brick_in(&incoming, &bytes, key)
                })
                .map_err(|error| format!("paged brick map: {error}"))?;
            classify_coverage(map,source);
            stats.loaded = delta.loaded_slots.len();
            stats.evicted = delta.evicted;
            slots.extend(delta.loaded_slots);
            self.resident = framed.keys.iter().copied().collect();
        }
        let stale: Vec<[i16; 3]> = dirty
            .iter()
            .copied()
            .filter(|key| self.resident.contains(key) && incoming.binary_search(key).is_err())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if !stale.is_empty() {
            let bytes = fill(source, &stale);
            let refreshed = map
                .refresh_with(stale.iter().copied(), |key| brick_in(&stale, &bytes, key))
                .map_err(|error| format!("paged brick map: {error}"))?;
            stats.refreshed = refreshed.len();
            slots.extend(refreshed);
        }
        self.overflow = framed.overflow;
        if incoming.is_empty() && stale.is_empty() && stats.evicted == 0 {
            return Ok(TerrainRefresh::Current);
        }
        stats.resident = self.resident.len();
        self.stats = stats;
        self.changes += 1;
        slots.sort_unstable();
        slots.dedup();
        Ok(TerrainRefresh::Slots(slots))
    }

    fn outgrown(&self, framed: &FramedBricks) -> Option<Rebuild> {
        let layers = framed.layers()?;
        let Some(reserve) = self.reserve else {
            return Some(Rebuild::Headroom);
        };
        if layers[0] < reserve.layers[0] || layers[1] > reserve.layers[1] {
            return Some(Rebuild::Headroom);
        }
        let spanned = span_of(&framed.keys);
        let camera_moved = framed.extent(reserve.layers) != reserve.sized;
        (camera_moved || (0..3).any(|axis| spanned[axis] > reserve.held[axis]))
            .then_some(Rebuild::Extent)
    }
}

pub(super) fn span_of(keys: &[[i16; 3]]) -> [u32; 3] {
    let Some(first) = keys.first() else {
        return [1; 3];
    };
    let (mut low, mut high) = (*first, *first);
    for key in keys {
        for axis in 0..3 {
            low[axis] = low[axis].min(key[axis]);
            high[axis] = high[axis].max(key[axis]);
        }
    }
    [0, 1, 2].map(|axis| (i32::from(high[axis]) - i32::from(low[axis]) + 1) as u32)
}

fn classify_coverage(map:&mut BrickMap,source:&dyn BrickSource) {
    let Some([low,high])=source.bounds() else{return};
    map.set_coverage(|[x,y,z]| {
        (low[0]..=high[0]).contains(&x) && (low[2]..=high[2]).contains(&z)
            && source.layers([x,z]).contains(&y)
    });
}

fn fill(source: &dyn BrickSource, keys: &[[i16; 3]]) -> Vec<u8> {
    let mut bytes = vec![0; keys.len() * BRICK_BYTES];
    for (key, out) in keys.iter().zip(bytes.as_chunks_mut::<BRICK_BYTES>().0) {
        source.fill(*key, out);
    }
    bytes
}

fn brick_in<'a>(keys: &[[i16; 3]], bytes: &'a [u8], key: [i16; 3]) -> Option<&'a [u8]> {
    let index = keys.binary_search(&key).ok()?;
    bytes.get(index * BRICK_BYTES..(index + 1) * BRICK_BYTES)
}

pub struct PagedTerrain<'a> {
    residency: &'a RefCell<Residency>,
    source: &'a dyn BrickSource,
    framed: &'a FramedBricks,
    revision: u64,
}

impl<'a> PagedTerrain<'a> {
    pub fn new(
        residency: &'a RefCell<Residency>,
        source: &'a dyn BrickSource,
        framed: &'a FramedBricks,
        revision: u64,
    ) -> Self {
        Self {
            residency,
            source,
            framed,
            revision,
        }
    }
}

impl TerrainSource for PagedTerrain<'_> {
    fn cell_size(&self) -> f32 { self.source.cell_size() }
    fn revision(&self) -> u64 {
        self.revision
    }

    fn brick_map(&self) -> Result<BrickMap, String> {
        self.residency
            .borrow_mut()
            .build(self.source, self.framed, Rebuild::First)
    }

    fn refresh(&self, map: &mut BrickMap, dirty: &[[i16; 3]]) -> Result<TerrainRefresh, String> {
        self.residency
            .borrow_mut()
            .update(map, self.source, self.framed, dirty)
    }
}

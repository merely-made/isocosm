use super::*;

#[derive(Clone, Debug, Serialize)]
pub struct FootLoad {
    pub foot: PartId,
    pub contact_cells: u64,
    pub upper_section: u128,
    pub lower_section: u128,
    pub limb_capacity_mg: u128,
    pub pad_capacity_mg: u128,
    pub leg_capacity_mg: u128,
}
#[derive(Clone, Debug, Serialize)]
pub struct Load {
    pub mass_mg: u128,
    pub unplaced_mg: u128,
    pub tissue_mg: u128,
    pub current_parts_capacity_mg: u128,
    pub bearing_capacity_mg: u128,
    pub age: Tick,
    pub centre: [i64; 3],
    pub rest_volume_centre: [i64; 3],
    pub contact_cells: u64,
    pub feet: Vec<FootLoad>,
    pub supported: bool,
    pub strength_admitted: bool,
}

pub(super) fn supported_pad_cells(volume: &Volume, pad: &narrow::Pad) -> u64 {
    let [lo, hi] = pad.cells();
    let mut contact_cells = 0;
    for x in lo[0]..hi[0] {
        for z in lo[2]..hi[2] {
            if pad.columns(x, z) && contacts::supported(volume, [x, lo[1] - 1, z]) {
                contact_cells += 1;
            }
        }
    }
    contact_cells
}

fn link_capacity_mg(entity: &Entity, id: PartId, rules: &crate::rules::Rules) -> u128 {
    let h = entity.extent(id);
    let area = crate::anatomy::measure(h, crate::rules::Measure::CrossSection);
    let b = rules.body();
    let raw = b.mass_for_voxels(area * u128::from(b.limb_bearing_voxels_per_area()));
    let Some(part) = entity.parts.get(&id) else {
        return raw;
    };
    if part.cells.is_empty() && part.lost.is_empty() {
        return raw;
    }
    let cap = u128::from(crate::anatomy::capacity(h).max(1));
    let active = u128::from(part.cells.get("function:contract").copied().unwrap_or(0))
        .saturating_add(u128::from(
            part.cells.get("function:support").copied().unwrap_or(0),
        ))
        .min(cap);
    raw * active / cap
}

pub(super) fn leg_strengths(
    entity: &Entity,
    doc: &BodyDocument,
    rules: &crate::rules::Rules,
) -> BTreeMap<PartId, super::LegStrength> {
    let b = rules.body();
    let pad_cell_mg = b.mass_for_voxels(u128::from(b.pad_bearing_voxels_per_cell()));
    let mut out = BTreeMap::new();
    for leg in isometer_core::legs::chains(doc) {
        let upper_cap = link_capacity_mg(entity, leg.upper, rules);
        let lower_cap = link_capacity_mg(entity, leg.lower, rules);
        let foot_h = entity.extent(leg.foot);
        let foot_cap = u128::from(crate::anatomy::capacity(foot_h).max(1));
        let foot_live = entity
            .parts
            .get(&leg.foot)
            .map_or(foot_cap, |p| u128::from(crate::anatomy::living_cells(foot_h, p)).min(foot_cap));
        out.insert(
            leg.foot,
            super::LegStrength {
                limb_capacity_mg: upper_cap.min(lower_cap),
                pad_cell_mg,
                foot_live_num: foot_live,
                foot_live_den: foot_cap,
            },
        );
    }
    out
}

pub fn stride_load(
    sim: &Simulation,
    actor: Id,
    volume: &Volume,
    from: &Pose,
    to: &Pose,
    stride: &isometer_core::legs::Stride,
    phase: i64,
) -> Result<Load> {
    let member = motion_member(sim, actor)?;
    let doc = member.body.as_ref().ok_or("load geometry absent")?;
    let rules = &sim.genesis().rules;
    let balance = Balance::of_bearing(member, rules)?;
    let unplaced_mg = crate::meaning::mass(&member.accounts, rules);
    let own = crate::anatomy::own(rules, &member.lineage);
    let tissue_mg = member
        .living()
        .map(|(_, p)| {
            own.tissue
                .as_ref()
                .and_then(|key| p.matter.get(key))
                .copied()
                .unwrap_or(0) as u128
        })
        .sum();
    let current_parts_capacity_mg = member
        .living()
        .map(|(id, _)| u128::from(crate::anatomy::ceiling(member.extent(id), rules.body())))
        .sum();
    let frame = stride_sample(from, to, stride, phase)?;
    let local = stride_feet(&frame, from.yaw)?;
    let rotation = Rotation::at(from.yaw, frame.turn);
    let c = balance.at(doc, &local, rotation)?;
    let centre = [0, 1, 2].map(|k| frame.root[k] + c[k]);
    let c = support::centre_rotated(doc, rotation)?;
    let rest_volume_centre = [0, 1, 2].map(|k| frame.root[k] + c[k]);
    let pads = narrow::pad_shapes(doc, frame.root, rotation, &local)?;
    let hull = support::bearing_pads(volume, &pads, &frame.bearing)?;
    let strengths = leg_strengths(member, doc, rules);
    let mut feet = Vec::new();
    for leg in isometer_core::legs::chains(doc)
        .iter()
        .filter(|leg| frame.bearing.contains(&leg.foot))
    {
        let pad = pads.get(&leg.foot).ok_or("load pad absent")?;
        let contact_cells = supported_pad_cells(volume, pad);
        let section =
            |id| crate::anatomy::measure(member.extent(id), crate::rules::Measure::CrossSection);
        let strength = strengths[&leg.foot];
        let pad_capacity_mg = strength.pad_capacity_mg(contact_cells);
        let leg_capacity_mg = strength.leg_capacity_mg(contact_cells);
        feet.push(FootLoad {
            foot: leg.foot,
            contact_cells,
            upper_section: section(leg.upper),
            lower_section: section(leg.lower),
            limb_capacity_mg: strength.limb_capacity_mg,
            pad_capacity_mg,
            leg_capacity_mg,
        });
    }
    let bearing_capacity_mg: u128 = feet.iter().map(|f| f.leg_capacity_mg).sum();
    let supported = isometer_core::legs::support::contains(&hull, [centre[0], centre[2]]);
    Ok(Load {
        mass_mg: balance.mass,
        unplaced_mg,
        tissue_mg,
        current_parts_capacity_mg,
        bearing_capacity_mg,
        age: sim.biological_tick().saturating_sub(member.born),
        centre,
        rest_volume_centre,
        contact_cells: feet.iter().map(|f| f.contact_cells).sum(),
        feet,
        supported,
        strength_admitted: supported && bearing_capacity_mg >= balance.mass,
    })
}

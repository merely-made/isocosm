use super::preimage;
use super::*;
use state_witness::{Witness, hash_value, label};

fn put<T: Serialize + ?Sized>(w: &mut Witness, label: impl Into<String>, value: &T) {
    w.insert(label, value)
        .expect("labels are unique and NUL-free, and the sim schema encodes");
}

impl Simulation {
    pub fn witness(&self) -> Witness {
        let (seed, revision, world, s) = self.witnessed();
        let mut w = Witness::new();
        put(&mut w, "seed", &seed);
        put(&mut w, "revision", revision);
        put(&mut w, "world", world);
        put(&mut w, "tick", &s.tick);
        put(&mut w, "next_action", &s.next_action);
        if let Some(clock) = s.daily_clock {
            put(&mut w, "daily_clock", &(clock, &s.settled, &s.through));
        }
        if !s.movement.immediate() { put(&mut w, "movement", &s.movement); }
        put(
            &mut w,
            "population",
            &preimage::Population::from(&s.population),
        );
        if let Some(grid) = self.genesis.regional_grid() {
            put(&mut w, "site_recipe", &(
                self.genesis.version, &grid.shape, grid.width, grid.height, grid.side,
                grid.elevation, grid.relief, grid.sea,
                self.genesis.founding.as_ref().and_then(|f| f.preset),
            ));
        }
        put(&mut w, "sites", &s.sites);
        put(&mut w, "lineages", &s.lineages);
        put(&mut w, "locations", &s.locations);
        put(&mut w, "polities", &s.polities);
        put(&mut w, "relations", &s.relations);
        put(&mut w, "notes", &s.notes);
        put(&mut w, "roots", &s.roots);
        put(&mut w, "released", &s.released);
        put(&mut w, "record", &s.record);
        put(&mut w, "events", &preimage::event::Events(&s.events));
        put(&mut w, "reach", &s.reach);
        if !s.edits.is_empty() {
            put(&mut w, "edits", &s.edits);
        }
        if !s.nudges.is_empty() {
            put(&mut w, "nudges", &s.nudges);
        }
        if !s.laws.is_empty() {
            put(&mut w, "laws", &s.laws);
        }
        if !s.agreements.is_empty() {
            put(&mut w, "agreements", &s.agreements);
        }
        if !s.asserted.is_empty() {
            put(&mut w, "asserted", &preimage::Records::from(&s.asserted));
        }
        if !s.attention.is_empty() { put(&mut w, "attention", &s.attention); }
        if !s.spreads.is_empty() { put(&mut w, "spreads", &s.spreads); }
        if !s.projects.is_empty() { put(&mut w, "projects", &s.projects); }
        if !s.institutions.is_empty() { put(&mut w, "institutions", &s.institutions); }
        if !s.spatial_poses.is_empty() { put(&mut w, "spatial_poses", &s.spatial_poses); }
        if s.turn != 0 { put(&mut w, "turn", &s.turn); }
        if !s.stores.is_empty() { put(&mut w, "stores", &s.stores); }
        if !s.hunks.is_empty() { put(&mut w, "hunks", &s.hunks); }
        if !s.books.is_empty() { put(&mut w, "books", &s.books); }
        if !s.conjured.is_empty() { put(&mut w, "conjured", &s.conjured); }
        if !s.parts.is_empty() { put(&mut w, "parts", &s.parts); }
        if !s.sections.is_empty() { put(&mut w, "sections", &s.sections); }
        if !s.emitters.is_empty() { put(&mut w, "emitters", &s.emitters); }
        if !s.pushes.is_empty() { put(&mut w, "pushes", &s.pushes); }
        if !s.cells.is_empty() { put(&mut w, "cells", &s.cells); }
        if !s.haze.is_empty() { put(&mut w, "haze", &s.haze); }
        w
    }
    pub fn entity_witness(&self) -> Witness {
        let (seed, revision, world, s) = self.witnessed();
        let mut w = Witness::new();
        put(&mut w, "seed", &seed);
        put(&mut w, "revision", revision);
        put(&mut w, "world", world);
        put(&mut w, "tick", &s.tick);
        put(&mut w, "next_action", &s.next_action);
        if let Some(clock) = s.daily_clock {
            put(&mut w, "daily_clock", &(clock, &s.settled, &s.through));
        }
        if !s.movement.immediate() { put(&mut w, "movement", &s.movement); }
        put(&mut w, "next_id", &s.population.next_id);
        for (&first, cohort) in &s.population.groups {
            if let Some(offspring) = &cohort.offspring {
                put(&mut w, label("offspring", [first]), offspring);
            }
            if let Some(vitals) = &cohort.vitals {
                let digest = hash_value(vitals).expect("sim schema encodes");
                for id in first..first + cohort.count {
                    put(&mut w, label("vitals", [id]), &digest);
                }
            }
            let digest =
                hash_value(&preimage::Entity::from(cohort.entity.as_ref())).expect("sim schema encodes");
            for id in first..first + cohort.count {
                put(&mut w, label("entity", [id]), &digest);
            }
        }
        for (id, site) in &s.sites {
            put(&mut w, label("site", [id]), site);
        }
        for (key, lineage) in &s.lineages {
            put(&mut w, label("lineage", [key]), lineage);
        }
        for (id, location) in &s.locations {
            put(&mut w, label("location", [id]), location);
        }
        for (id, polity) in &s.polities {
            put(&mut w, label("polity", [id]), polity);
        }
        for r in &s.relations {
            let parts = [r.subject.to_string(), r.kind.clone(), r.object.to_string()];
            put(&mut w, label("relation", parts), r);
        }
        for (index, note) in s.notes.iter().enumerate() {
            put(&mut w, label("note", [index]), note);
        }
        for (index, edit) in s.edits.iter().enumerate() {
            put(&mut w, label("edit", [index]), edit);
        }
        for (index, nudge) in s.nudges.iter().enumerate() {
            put(&mut w, label("nudge", [index]), nudge);
        }
        for (key, law) in &s.laws {
            put(&mut w, label("law", [key]), law);
        }
        for (id, agreement) in &s.agreements {
            put(&mut w, label("agreement", [id]), agreement);
        }
        for (key, map) in &s.asserted.maps {
            put(&mut w, label("map", [key]), map);
        }
        for (key, applied) in &s.asserted.storylets {
            put(
                &mut w,
                label("storylet", [key]),
                &preimage::Applied::from(applied),
            );
        }
        for (key, applied) in &s.asserted.packs {
            put(
                &mut w,
                label("pack", [key]),
                &preimage::Applied::from(applied),
            );
        }
        for id in &s.roots {
            put(&mut w, label("root", [id]), &());
        }
        for (id, until) in &s.released {
            put(&mut w, label("released", [id]), until);
        }
        for axis in s.record.axes() {
            put(&mut w, label("mark", [axis]), &s.record.standing(axis));
        }
        for (key, event) in &s.events {
            put(&mut w, label("event", [key]), &preimage::event::Event::from(event));
        }
        for (event, sites) in &s.reach.arrivals {
            for (site, arrival) in sites {
                put(
                    &mut w,
                    label("arrival", [event.to_string(), site.to_string()]),
                    arrival,
                );
            }
        }
        if !s.attention.is_empty() { put(&mut w, "attention", &s.attention); }
        if !s.spreads.is_empty() { put(&mut w, "spreads", &s.spreads); }
        if !s.projects.is_empty() { put(&mut w, "projects", &s.projects); }
        if !s.institutions.is_empty() { put(&mut w, "institutions", &s.institutions); }
        for (id, pose) in &s.spatial_poses { put(&mut w, label("spatial_pose", [id]), pose); }
        if s.turn != 0 { put(&mut w, "turn", &s.turn); }
        for (id, store) in &s.stores { put(&mut w, label("store", [id]), store); }
        for (id, table) in &s.hunks { put(&mut w, label("hunks", [id]), table); }
        for (id, books) in &s.books { put(&mut w, label("books", [id]), books); }
        if !s.conjured.is_empty() { put(&mut w, "conjured", &s.conjured); }
        for (id, parts) in &s.parts { put(&mut w, label("parts", [id]), parts); }
        for (id, sections) in &s.sections { put(&mut w, label("sections", [id]), sections); }
        if !s.emitters.is_empty() { put(&mut w, "emitters", &s.emitters); }
        if !s.pushes.is_empty() { put(&mut w, "pushes", &s.pushes); }
        for (id, cells) in &s.cells.sites { put(&mut w, label("cells", [id]), cells); }
        if !s.cells.is_empty() { put(&mut w, "cells_stepped", &s.cells.stepped); }
        for (id, haze) in &s.haze { put(&mut w, label("haze", [id]), haze); }
        w
    }
}

// SPDX-License-Identifier: MPL-2.0
use super::*;

impl Panel {
    pub(super) fn select_site(&mut self, id: u64) {
        self.site = id;
        self.entry.select(id);
        self.site_number = field(id);
        self.specimen_id = None;
        self.part_id = None;
    }

    pub(super) fn go_to_site(&mut self) -> Result<(), String> {
        let text = self.site_number.text().trim();
        let id = match text.parse::<u64>() {
            Ok(site) => site,
            Err(_) => {
                let address = text.parse().map_err(|_| "Enter a site number or three words.")?;
                self.session.sim.genesis().site_at(&address).ok_or("This address is not in this world.")?
            }
        };
        self.session.sim.site(id)?;
        self.select_site(id);
        Ok(())
    }

    pub(super) fn read_extent(&self, draft: &mut Founding) -> Result<(), String> {
        if let Some(cosmograph::map::Layout::Grid(grid)) = &mut draft.map {
            let dimension = |label, input: &TextInput| {
                input
                    .text()
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| format!("{label} must be a whole number."))
            };
            grid.width = dimension("Sites across", &self.columns)?;
            grid.height = dimension("Sites deep", &self.rows)?;
            let max = cosmograph::map::GRID_SIDE;
            if !(2..=max).contains(&grid.width) || !(2..=max).contains(&grid.height) {
                return Err(format!("Each side needs between 2 and {max} sites."));
            }
            if grid.shape == "shape:sphere"
                && (grid.width % 3 != 0 || grid.height != 2 * (grid.width / 3))
            {
                return Err("A planet unfolds into three faces across and two deep. Use 3×2, 6×4 or another whole multiple.".into());
            }
            draft.sites = grid.width * grid.height;
        }
        Ok(())
    }

    pub(super) fn show_extent(&mut self) {
        if let Some(cosmograph::map::Layout::Grid(grid)) = &self.draft.map {
            self.columns = field(grid.width.into());
            self.rows = field(grid.height.into());
        }
    }

    pub(super) fn change_outline(&mut self) {
        let Some(cosmograph::map::Layout::Grid(grid)) = &mut self.draft.map else {
            return;
        };
        if grid.shape == "shape:sphere" {
            grid.shape = "shape:plane".into();
        } else {
            let side = (grid.width / 3).clamp(1, cosmograph::map::GRID_SIDE / 3);
            grid.width = 3 * side;
            grid.height = 2 * side;
            grid.shape = "shape:sphere".into();
        }
        self.draft.sites = grid.width * grid.height;
        self.show_extent();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_founder_can_set_the_full_span_and_reopen_the_same_world() {
        let mut recipe = Founding {
            seed: 1413,
            sites: 6,
            population: 48,
            lineages: 3,
            cohort_size: 4,
            ecology: true,
            played: Some(cosmograph::directing::Played {
                lineage: 1,
                region_sites: 2,
            }),
            ..Default::default()
        };
        let mut grid = cosmograph::map::Grid::drawn_region(recipe.seed, 3, 2).unwrap();
        grid.shape = "shape:plane".into();
        grid.side = cosmograph::map::SITE_SIDE;
        recipe.map = Some(cosmograph::map::Layout::Grid(grid));
        let mut panel = Panel::new(recipe).unwrap();
        panel.rows = field(16384);
        panel.columns = field(16384);
        panel.project().unwrap();
        let g = panel.session.sim.genesis();
        let grid = g.grid().unwrap();
        assert_eq!(grid.side * u64::from(grid.width), 1 << 30);
        assert_eq!(grid.side * u64::from(grid.height), 1 << 30);
        let before = panel.session.sim.witness();
        let address = panel.session.sim.genesis().address(268435454).unwrap();
        panel.site_number = TextInput::new(address.to_string());
        panel.go_to_site().unwrap();
        assert_eq!(panel.site, 268435454);
        panel.site_number = TextInput::new("unknown three words".to_string());
        assert!(panel.go_to_site().is_err());
        assert_eq!(panel.site, 268435454);
        panel.site_number = field(268435455);
        panel.go_to_site().unwrap();
        assert_eq!(panel.site, 268435455);
        assert_eq!(panel.session.sim.witness(), before);
        let bytes = serde_json::to_vec(&panel.session.save()).unwrap();
        let watch = mesocosm_runtime::Runtime::enter_founding_at(&bytes, 4, None, Some(panel.site))
            .unwrap();
        assert_eq!(watch.founding_site(), Some(panel.site));
        assert_eq!(
            watch.view().sites,
            std::collections::BTreeSet::from([panel.site])
        );
        assert!(
            mesocosm_runtime::Runtime::enter_founding_at(&bytes, 4, None, Some(268435456)).is_err()
        );
        panel.site_number = field(268435456);
        assert!(panel.go_to_site().is_err());
        assert_eq!(panel.site, 268435455);
        let mut other = Panel::new(panel.recipe().unwrap()).unwrap();
        assert_eq!(other.session.sim.witness(), panel.session.sim.witness());
        other.rows = field(16385);
        assert!(other.project().is_err());
        assert_eq!(other.session.sim.witness(), panel.session.sim.witness());
    }
}

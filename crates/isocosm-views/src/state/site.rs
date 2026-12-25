use std::collections::BTreeMap;
use std::rc::Rc;

use isocosm_native::native::standing::SiteBoard;

use super::UiState;
use crate::scene::SiteCells;

pub type Sites = BTreeMap<String, Rc<SiteCells>>;

impl UiState {
    pub fn site_ground(&self) -> Option<&Rc<SiteCells>> {
        let cells = self.sites.get(self.active_map.as_ref()?)?;
        let [columns, rows] = cells.size().map(|n| n as u32);
        ((columns, rows) == (self.map.ground.width(), self.map.ground.height())).then_some(cells)
    }

    pub fn site_cells(&self) -> Option<Rc<SiteCells>> {
        self.site_ground().filter(|_| !self.flat_ground).cloned()
    }

    pub fn set_sites(&mut self, boards: &[(String, Rc<SiteBoard>)]) {
        let table = self.native.table.as_ref();
        let next = boards.iter().filter_map(|(map, board)| {
            let laid = &table?.boards.iter().find(|held| held.map == *map)?.lifted.as_ref()?.laid;
            let held = self.sites.get(map).filter(|cells| cells.is_of(board, laid)).cloned();
            Some((map.clone(), held.or_else(|| SiteCells::of(board.clone(), laid.clone()).map(Rc::new))?))
        }).collect();
        self.sites = next;
    }

    pub(super) fn read_sites(&mut self) {
        let Some((world, table)) = self.native.world.as_ref().zip(self.native.table.as_ref()) else {
            self.sites.clear();
            return;
        };
        let lifted: Vec<_> = table.boards.iter().filter_map(|board| Some((&board.map, board.lifted.as_ref()?))).collect();
        let current = lifted.len() == self.sites.len() && lifted.iter().all(|(map, lifted)|
            self.sites.get(*map).is_some_and(|cells| cells.stands_at(lifted.site, &lifted.terrain)));
        if current { return; }
        let read = world.load(cosmograph::Execution::Grouped).map(|campaign| lifted.iter()
            .filter_map(|(map, lifted)| Some(((*map).clone(), lifted.board(campaign.table_session()).ok()?)))
            .collect::<Vec<_>>());
        match read {
            Ok(boards) => self.set_sites(&boards),
            Err(why) => self.status = format!("The site's ground could not be read: {why}"),
        }
    }
}

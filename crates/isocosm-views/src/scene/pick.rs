use std::cell::RefCell;
use std::rc::Rc;

use super::board::{BoardPick, BoardProducer};

#[derive(Clone)]
pub struct ScenePick(Rc<RefCell<BoardProducer>>);

impl ScenePick {
    pub fn new(producer: Rc<RefCell<BoardProducer>>) -> Self {
        Self(producer)
    }

    pub fn at(&self, pane: (f32, f32), viewport: (f32, f32)) -> Option<BoardPick> {
        let ndc = pane_ndc(pane, viewport)?;
        self.0.try_borrow().ok()?.source().pick(ndc)
    }
}

impl std::fmt::Debug for ScenePick {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ScenePick")
    }
}

pub fn pane_ndc(pane: (f32, f32), viewport: (f32, f32)) -> Option<[f32; 2]> {
    if !(viewport.0 > 0.0 && viewport.1 > 0.0) {
        return None;
    }
    if pane.0 < 0.0 || pane.1 < 0.0 || pane.0 > viewport.0 || pane.1 > viewport.1 {
        return None;
    }
    Some([
        2.0 * pane.0 / viewport.0 - 1.0,
        1.0 - 2.0 * pane.1 / viewport.1,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panes_corners_are_the_clip_cubes_corners() {
        let pane = (640.0, 480.0);
        assert_eq!(pane_ndc((0.0, 0.0), pane), Some([-1.0, 1.0]));
        assert_eq!(pane_ndc((640.0, 480.0), pane), Some([1.0, -1.0]));
        let [x, y] = pane_ndc((320.0, 240.0), pane).expect("the centre is on the pane");
        assert!(x.abs() < 1e-6 && y.abs() < 1e-6, "the centre is the origin");
    }

    #[test]
    fn a_point_off_the_pane_names_no_pixel() {
        let pane = (640.0, 480.0);
        assert_eq!(pane_ndc((-12.0, 100.0), pane), None);
        assert_eq!(pane_ndc((100.0, 481.0), pane), None);
        assert_eq!(pane_ndc((10.0, 10.0), (0.0, 0.0)), None);
    }
}

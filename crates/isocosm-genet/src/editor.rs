// SPDX-License-Identifier: MPL-2.0
//! Project the founding editor into the same Cambium window as the table.
use crate::Ctx;
use isocosm_views::world_editor::{ATLAS, DIAGRAM};

#[derive(Default)]
pub(crate) struct Presentation {
    drawn: Option<cambium::GraphCanvasSwatch<usize, bool>>,
    last_map: Option<(usize,u64,Option<String>)>,
}

impl Presentation {
    pub(crate) fn present(&mut self, ctx:&mut Ctx<'_>) -> bool {
        let ui=ctx.runner.state();
        let diagram=ui.editor_diagram();
        let atlas=ui.editor_atlas();
        let stamp=atlas.map(|s|(std::ptr::from_ref(s.sim.genesis()) as usize,s.sim.state().tick,
            s.entries.last().map(|e|e.id.clone())));
        let map_changed=stamp!=self.last_map;
        if map_changed {
            if let Some(session)=atlas {
                let leaf=mesocosm_views::minimap::disclosed_map(&session.sim,None,&[],None);
                ctx.leaves.insert(ATLAS, Box::new(leaf));
            } else {
                ctx.leaves.remove(&ATLAS);
            }
            self.last_map=stamp;
        }
        let changed=self.drawn!=diagram;
        if changed {
            if let Some(scene)=&diagram {
                ctx.leaves.insert(DIAGRAM,Box::new(scene.paint_leaf(|tissue| {
                    let [r,g,b]=if *tissue {[0.18,0.46,0.28]} else {[0.55,0.37,0.20]};
                    cambium::ColorF{r,g,b,a:1.}
                })));
            } else {
                ctx.leaves.remove(&DIAGRAM);
            }
            self.drawn=diagram;
        }
        if ui.editor_running() {
            ctx.runner.update(|ui| ui.advance_editor());
            return true;
        }
        changed||map_changed
    }
}

use isocosm_views::world_editor::{self, WorldRequest};

impl crate::App {
    pub(crate) fn pump_editor(&mut self,ctx:&mut Ctx<'_>){
        let ui=ctx.runner.state();
        if ui.start.is_none() && ui.editing_world() &&
            !self.family_table.as_ref().is_some_and(|t|t.may_edit_world().unwrap_or(false)) {
            ctx.runner.update(|ui|{
                ui.close_editor();
                ui.world_request=None;
                ui.status="The world editor closed because this seat can no longer author the table.".into();
            });
            return
        }
        if ui.world_request.is_none(){return}
        let mut request=None;
        ctx.runner.update(|ui| request=ui.world_request.take());
        let Some(request)=request else{return};
        let result=match request{
            WorldRequest::New if ctx.runner.state().start.is_some()=>{
                let seed=self.generation_tape.draw();
                ctx.runner.update(|ui|ui.new_world(seed));
                return
            }
            WorldRequest::Open=>{
                let held=self.family_table.as_ref().ok_or_else(||"This seat has no world-authoring session.".to_owned())
                    .and_then(|t|t.editor_projection());
                ctx.runner.update(|ui|if let Err(why)=held.and_then(|s|ui.edit_projection(s)){ui.status=why;});
                return
            }
            WorldRequest::Save(session) if ctx.runner.state().editing_world()=>{
                let base=crate::boot::campaign_folder().join("Foundings");
                world_editor::export(&session,&base).map(|dir|format!("Saved the projection in {}",dir.display()))
            }
            request @ (WorldRequest::Watch(..)|WorldRequest::Play(..)) if ctx.runner.state().editing_world()=>{
                self.enter_projection(ctx,request)
            }
            _=>Err("This editor is no longer open.".to_owned())
        };
        ctx.runner.update(|ui|ui.editor_message(result.unwrap_or_else(|why|why)));
    }
}

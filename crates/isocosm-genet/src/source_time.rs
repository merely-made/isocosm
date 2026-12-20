use super::*;

impl App {
    pub(crate) fn ensure_history_origin(&mut self, snapshot: &GameSnapshot) {
        if self.history_origin.is_none() && self.history.is_empty() {
            self.history_origin = Some(snapshot.clone());
            self.source_history_len = None;
            self.source_history_attached = false;
        }
    }

    pub(crate) fn refresh_source_history(&mut self, ctx: &mut Ctx<'_>) {
        let next_len = self.history_origin.as_ref().map(|_| self.history.len());
        if self.source_history_attached && next_len == self.source_history_len {
            return;
        }
        let source = self
            .history_origin
            .clone()
            .map(|origin| isonetry::GameSourceHistory::new(origin, self.history.clone()));
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.set_overmap_source_history(source));
        }
        self.source_history_len = next_len;
        self.source_history_attached = true;
    }
}

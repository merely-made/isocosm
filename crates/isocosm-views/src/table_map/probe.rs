use super::*;

impl UiState {
    pub fn map_reading(&self) -> Vec<(&'static str, String)> {
        let yes = |held: bool| if held { "yes" } else { "no" }.to_owned();
        let screen = match (&self.start, &self.table_map.shown) {
            (Some(_), _) => "start",
            (None, Some(_)) => "map",
            (None, None) if self.vtt_projections.is_empty() => "board",
            (None, None) => "waiting",
        };
        let mut read = vec![
            ("screen", screen.to_owned()),
            ("status", self.status.clone()),
            ("side", format!("{:?}", self.table_map.side)),
            ("following", yes(self.table_map.follow)),
        ];
        let Some(shown) = &self.table_map.shown else {
            return read;
        };
        let chosen = self.table_map.selected.and_then(|body| shown.person(body));
        read.extend([
            ("revision", shown.cut.1.to_string()),
            ("people", shown.map.people.len().to_string()),
            ("designed", shown.map.people.iter().filter(|p| p.appearance.is_some()).count().to_string()),
            ("objects", shown.objects.len().to_string()),
            ("blocks", self.table_map.chunks.values().map(|c| c.cells().count()).sum::<usize>().to_string()),
            ("inside", shown.lid.map_or_else(|| "no".into(), |lid| lid.to_string())),
            ("cells-per-foot", shown.feet().to_string()),
            ("gm", yes(shown.map.gm)),
            ("builds", yes(shown.map.build)),
            ("turn", shown.map.turn.map_or_else(|| "none".into(), |body| body.to_string())),
            ("chosen", chosen.map_or_else(|| "none".into(), |person| person.name.clone())),
            ("chosen-at", chosen.and_then(|person| person.at).map_or_else(|| "none".into(), |at| format!("{at:?}"))),
        ]);
        read
    }

    pub fn map_point(&self, [dx, dz]: [i64; 2]) -> Option<(f32, f32)> {
        let shown = self.table_map.shown.as_ref()?;
        let feet = shown.feet();
        let (x, z) = (shown.map.focus[0] + dx * feet, shown.map.focus[1] + dz * feet);
        let [x, y, z] = shown.local([x, shown.top(x, z)?, z]).map(|v| v as f32 + 0.5);
        self.map_pixel([x, y + 0.5, z])
    }
}

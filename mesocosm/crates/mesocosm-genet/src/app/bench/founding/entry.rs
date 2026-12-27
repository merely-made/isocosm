use super::*;

impl Bench {
    pub(super) fn store_projection(&mut self, version: Version, entry: Entry) -> Result<(), String> {
        let folder = self
            .world_directory
            .as_ref()
            .ok_or("No home directory for saved worlds")?;
        let panel = self
            .founding
            .as_mut()
            .ok_or("Open the founding editor first")?;
        let session = match version {
            Version::Original => panel.original.as_ref().ok_or("No original projection")?,
            Version::Edited => &panel.session,
        };
        if entry == Entry::Watch && !session.sim.state().sites.contains_key(&panel.site) {
            return Err(format!("Site {} does not exist in this world.", panel.site));
        }
        let play = if entry == Entry::Play {
            Some(crate::app::startup::play_projection(session, crate::app::HostConfig::default().ticks_per_second)?)
        } else { None };
        let dir = Panel::save(session, folder)?;
        panel.notice = format!("Saved {}", dir.display());
        if entry != Entry::Save {
            let mut child = std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
            if let Some(runtime) = play {
                let trace = dir.join("world.json");
                crate::played::write_world_trace(&trace, &runtime)?;
                child.arg("--watch").arg(trace);
            } else {
                child.arg("--enter-world").arg(dir.join("entry.json")).arg("--watch-site").arg(panel.site.to_string());
            }
            child
                .arg("--trace")
                .arg(dir.join("world.json"))
                .arg("--capture")
                .arg(dir.join("scene.png"))
                .arg("--receipt")
                .arg(dir.join("receipt.json"))
                .spawn()
                .map_err(|e| format!("Saved {}. Could not enter: {e}", dir.display()))?;
        }
        Ok(())
    }
}

use super::*;
use cosmograph_host::founding::Purpose;

impl Runtime {
    pub fn play_projection(interim: Interim, ticks_per_second: u32) -> Result<Self, String> {
        let mut founded = Founded::from_genesis(interim.session.sim.genesis().clone());
        founded.mode = interim.mode;
        founded.pace = interim.pace;
        Self::play_interim(interim, founded, ticks_per_second)
    }

    pub fn play_interim(mut interim: Interim, founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        let mut game = crate::spatial::Game::default();
        if !game.found_generated(&mut interim.session)? {
            return Err("Play needs physical stands for the inhabitants.".into());
        }
        interim.on_collapse = founded.on_collapse;
        let mut runtime = Self::over(interim, founded, ticks_per_second);
        runtime.with_product(|product, world| {
            product.spatial = game;
            product.retain_origin(world);
        });
        Ok(runtime)
    }

    pub fn bench(founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        Self::found_in_core(founded, ticks_per_second, Purpose::Bench, false)
    }

    pub fn bench_placed(mut founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        cosmograph::spatial::embodiment::declare(&mut founded.genesis)?;
        Self::found_in_core(founded, ticks_per_second, Purpose::Bench, true)
    }

    pub fn new(founded: Founded, ticks_per_second: u32) -> Result<Self, String> {
        ecology::fresh_offer(&founded)?;
        Self::found_in_core(founded, ticks_per_second, Purpose::Head, false)
    }

    fn found_in_core(
        founded: Founded,
        ticks_per_second: u32,
        purpose: Purpose,
        placed: bool,
    ) -> Result<Self, String> {
        let world = cosmograph_host::founding::found(
            founded.genesis.clone(),
            Execution::Grouped,
            purpose,
            None,
        )?;
        let (mut session, sections) = world.into_parts()?;
        let mut game = crate::spatial::Game::default();
        if placed && !game.found_generated(&mut session)? {
            return Err("placed play needs generator-declared physical templates".into());
        }
        let mut advance = |session: &mut Session| game.advance_clock(session).map(|_| ());
        let mut interim = if placed {
            Interim::begin_using(
                session,
                founded.start,
                founded.mode,
                founded.pace,
                &mut advance,
            )?
        } else {
            Interim::found_session(session, founded.start, founded.mode, founded.pace)?
        };
        interim.on_collapse = founded.on_collapse;
        let mut runtime = Self::over(interim, founded, ticks_per_second);
        for (mode, bytes) in sections {
            runtime.world().put_section(&mode, bytes)?;
        }
        runtime.with_product(|product, world| {
            if placed {
                product.spatial = game;
                product.sync_loop(world);
            } else {
                product.place_members(world);
            }
            product.retain_origin(world);
        });
        Ok(runtime)
    }
}

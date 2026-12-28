pub mod campaign;

use cosmograph::ecology::{Admission, AdmittedJointRun, JointWitness};
use cosmograph::simulation::Genesis;
use cosmograph::{Execution, Session};

use crate::world::World;
use crate::save::{WorldSave, FORMAT_VERSION};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Head,
    Bench,
}

#[derive(Clone, Copy)]
pub struct Offered<'a> {
    pub witness: &'a JointWitness,
    pub admission: &'a Admission,
}

pub fn found(genesis: Genesis, execution: Execution, purpose: Purpose, offered: Option<Offered<'_>>)
    -> Result<World, String> {
    validate(&genesis, purpose, offered)?;
    Ok(World::new(Session::new(genesis, execution)?))
}

pub fn from_admitted(execution: Execution, offered: Offered<'_>) -> Result<World, String> {
    validate_offered(&offered.witness.native.genesis, offered)?;
    if execution != offered.witness.execution {
        return Err("the offered execution differs from its admitted witness".into());
    }
    World::resume(WorldSave { format: FORMAT_VERSION, native: offered.witness.native.clone(),
        sections: Default::default() }, execution)
}

pub fn from_admitted_run(execution: Execution, run: AdmittedJointRun)
    -> Result<(World, JointWitness, Admission), String> {
    let (witness, admission, session) = run.into_parts();
    if execution != witness.execution {
        return Err("the offered execution differs from its admitted witness".into());
    }
    Ok((World::new(session), witness, admission))
}

fn validate(genesis: &Genesis, purpose: Purpose, offered: Option<Offered<'_>>) -> Result<(), String> {
    if genesis.founding.is_some() && purpose == Purpose::Head {
        let offered = offered
            .ok_or("a head founds a generated world only with its admitted joint witness (875, 885)")?;
        validate_offered(genesis, offered)?;
    }
    Ok(())
}

fn validate_offered(genesis: &Genesis, offered: Offered<'_>) -> Result<(), String> {
    if cosmograph::digest(genesis) != offered.admission.genesis_digest() {
        return Err("the admitted joint witness names another generated genesis".into());
    }
    offered.admission.validate(offered.witness)
}

// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A seat's table edit (hunks plan H16), admitted by the host against the
//! seat's edit rights and re-admitted by every peer from the same input.

use super::*;
use crate::native_table::{NativeTable,TableSender,table_digest};
use cosmograph::Execution;
use cosmograph_overlay::{EntityHandle,OrdinaryAccess,ParticipantHandle,Seat};
use isocosm_native::native::EditInput;
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeEditResolved {
    pub expected_table:Option<String>,pub publication:NativePublication,pub table:NativeTable,
    pub input:EditInput,pub participant:u64,
    /// Whether an initiative ran when the host admitted it: a player's own
    /// hand holds only out of one. Every peer reads the same turn list.
    pub initiative:bool,
}

fn access(campaign:&isocosm_native::founding::Campaign,table:&NativeTable,participant:u64)
    ->Result<OrdinaryAccess,String> {
    let seat=if participant==table.host_participant {Seat::Dm}
        else if table.peers.iter().any(|peer|peer.participant==participant) {Seat::Player}
        else {return Err("edit caller has no actual prior authenticated table binding".into());};
    Ok(OrdinaryAccess {participant:ParticipantHandle(participant),seat,
        subject:campaign.table_session().sim.plays(participant).map(EntityHandle)})
}

pub(crate) fn apply_native_edit(state:&mut GameSnapshot,result:&NativeEditResolved)->Result<(),GameError> {
    let fail=|why:&str|GameError::Native(why.into());
    let old=state.native_table.as_ref().ok_or_else(||fail("edit result has no admitted native table"))?;
    if table_digest(Some(old))!=result.expected_table || old.host_participant!=result.table.host_participant
        || old.peers!=result.table.peers || old.boards!=result.table.boards || old.version!=result.table.version
        || !result.publication.boards.is_empty() || !result.publication.inventories.is_empty()
        || result.publication.activate.is_some() {
        return Err(fail("edit result changes endpoint, board or unrelated content bindings"));
    }
    if result.initiative!=!state.turns.is_empty() {
        return Err(fail("edit result names another initiative than the table's turn list"));
    }
    let world=state.native.as_ref().ok_or_else(||fail("edit result has no native world"))?;
    let before=world.load(Execution::Grouped).map_err(GameError::Native)?;
    old.validate_history(before.table_session()).map_err(GameError::Native)?;
    let access=access(&before,old,result.participant).map_err(GameError::Native)?;
    let (admitted,game,_)=before.with_table_edit(old.game.clone(),access,&result.input,result.initiative)
        .map_err(GameError::Native)?;
    let expected=NativePublication::update(world,&admitted).map_err(GameError::Native)?;
    if game!=result.table.game || expected!=result.publication {
        return Err(fail("edit result differs from the whole exact re-admitted native and product pair"));
    }
    result.table.validate_history(admitted.table_session()).map_err(GameError::Native)?;
    let mut next=state.clone();
    super::native::apply_publication(&mut next,&result.publication)?;
    next.native_table=Some(result.table.clone());
    *state=next;
    Ok(())
}

impl HostSession {
    /// Admits a seat's table edit on the host and commits its resolution.
    ///
    /// # Errors
    ///
    /// No native world or admitted table, an unbound sender, no covering
    /// edit right, or the sim's refusal.
    pub fn native_edit(&mut self,sender:TableSender,input:&EditInput)->Result<Vec<Outbound>,String> {
        let world=self.state.native.as_ref().ok_or("table edit needs a native world")?;
        let table=self.state.native_table.as_ref().ok_or("table edit needs an admitted native table")?;
        let campaign=world.load(Execution::Grouped)?;
        table.validate_history(campaign.table_session())?;
        let participant=table.participant(sender)?;
        let access=access(&campaign,table,participant)?;
        let initiative=!self.state.turns.is_empty();
        let (admitted,game,_)=campaign.with_table_edit(table.game.clone(),access,input,initiative)?;
        let mut next=table.clone();next.game=game;
        let result=NativeEditResolved {expected_table:table_digest(Some(table)),
            publication:NativePublication::update(world,&admitted)?,table:next,input:input.clone(),
            participant,initiative};
        self.try_commit(GameEvent::NativeEditResolved(result))
    }
}

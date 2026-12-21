use super::*;
use crate::combat::{precision, resolve, ResolvedStrike, StrikeOutcome};

pub(super) fn action(session:&mut Session, mode:&ModeState, actions:&mut ActionState,
    actor:&PoseBinding, action:&Action, visible:&View) -> Result<String,String> {
    let profile = actions.profiles.iter().find(|p|p.subject == actor.subject)
        .ok_or("Eponym combat has no authored subject profile")?.clone();
    let policy = profile.combat.as_ref().ok_or("Eponym combat policy is not supplied")?;
    let record = anatomy(session,mode,&profile)?;
    let index = match actions.charges.iter().position(|c|c.subject == actor.subject) {
        Some(index)=>index,
        None=> {
            actions.charges.push(ChargeState {subject:actor.subject,network:policy.network.clone(),action:None});
            actions.charges.len()-1
        },
    };
    let charge = &mut actions.charges[index];
    charge.validate(policy)?;
    match action {
        Action::Prepare{direction} => charge.prepare(record,*direction,Tick(session.sim.state().tick)),
        Action::JoinLimb{part} => charge.join(record,policy,*part),
        Action::Charge{tick} => charge.charge(record,policy,*tick),
        Action::Gate{node,open} => charge.gate(*node,*open),
        Action::ReleaseAgainst{target,tick,wounds} => {
            let target = binding(mode,*target)?;
            if target.site != actor.site || !visible.shows(target.entity) {
                return Err("Eponym strike target is outside the actual native site cut".into());
            }
            let target_profile = actions.profiles.iter().find(|p|p.subject == target.subject)
                .ok_or("Eponym strike target has no authored anatomy label")?;
            let target_record = anatomy(session,mode,target_profile)?;
            let volume = crate::contract::mode::memo::volume(&session.sim, actor.site, &actor.window)?;
            let target_pose = target.in_frame(session,&volume)?;
            let strikes = charge.release(record,policy,*tick)?;
            if strikes.is_empty() {
                if !wounds.is_empty() { return Err("uncharged Eponym release cannot carry wound payments".into()); }
                return Ok("uncharged release".into());
            }
            let result = if policy.rules.revision == crate::COMBAT_RULES_REVISION {
                precision::resolve(actor.subject,profile.revision,record.document,actor.current(session)?,
                    target.subject,target_record.document,target_pose,&volume.ground(),&strikes,policy.rules)
            } else {
                resolve(actor.subject,profile.revision,record.document,actor.current(session)?.cell().map_err(debug)?,
                    target.subject,target_record.document,target_pose.cell().map_err(debug)?,
                    &volume.ground(),&strikes,policy.rules)
            }.map_err(debug)?;
            let receipts = injury(session,target.entity, Injury::Volley(&result.strikes, policy.rules.sever_threshold), wounds)?;
            Ok(format!("volley {:?}; harm {}\n{}",result.strikes,result.harm,receipts.join("\n")))
        },
        _=>Err("not a borrowed Eponym combat operation".into()),
    }
}

pub(super) enum Injury<'a> {
    Volley(&'a [ResolvedStrike], u16),
    Fall(u16),
}

fn wounds(body: &cosmograph::schema::Entity, injury: Injury<'_>) -> Result<Vec<(Option<PartId>,u32)>,String> {
    if !body.alive { return Err("Eponym wound target is dead".into()); }
    let mut remaining = std::collections::BTreeMap::new();
    let mut total = 0u64;
    for (id,part) in body.living() {
        let cells = cosmograph::anatomy::living_cells(body.extent(id),part);
        total = total.checked_add(u64::from(cells)).ok_or("Eponym living cell count overflow")?;
        remaining.insert(id,cells);
    }
    let loss = |harm:u16| (u128::from(total)*u128::from(harm)).div_ceil(100).min(u128::from(u32::MAX)) as u32;
    let (strikes,threshold) = match injury {
        Injury::Fall(harm) => return Ok((harm > 0).then(|| (None,loss(harm))).into_iter().collect()),
        Injury::Volley(strikes,threshold) => (strikes,threshold),
    };
    let mut wounds = Vec::new();
    for strike in strikes {
        let StrikeOutcome::Hit {part,harm,..} = strike.outcome else {continue};
        let Some(&left) = remaining.get(&part) else {return Err("Eponym strike names a stale part".into());};
        let mut ancestor = body.parent_of(part);
        let mut detached = false;
        while let Some(parent) = ancestor {
            if remaining.get(&parent) == Some(&0) { detached=true; break; }
            ancestor = body.parent_of(parent);
        }
        if detached || left == 0 || harm == 0 {continue;}
        let cells = if harm >= threshold && body.parent_of(part).is_some() {
            left
        } else {
            loss(harm).min(left)
        };
        remaining.insert(part,left-cells);
        wounds.push((Some(part),cells));
    }
    Ok(wounds)
}

pub(super) fn injury(session:&mut Session, entity:Id, injury:Injury<'_>,
    payments:&[Vec<DebitSelection>]) -> Result<Vec<String>,String> {
    let body = session.sim.state().population.get(entity).ok_or("Eponym wound target is absent")?;
    let wounds = wounds(body,injury)?;
    if payments.len() != wounds.len() {return Err("Eponym wound payments must name every resolved native wound".into());}
    if wounds.is_empty() {return Ok(Vec::new());}
    let checkpoint = (wounds.len()>1).then(|| (session.sim.clone(),session.entries.len()));
    let mut receipts = Vec::with_capacity(wounds.len());
    for ((part,cells),selections) in wounds.into_iter().zip(payments) {
        let command = Command::Wound {entity,part,cells};
        match session.command(Command::Owned {command:Box::new(command),selections:selections.clone()}) {
            Ok(receipt) => receipts.push(receipt),
            Err(reason) => {
                if let Some((before,len)) = checkpoint {
                    session.sim=before;
                    session.entries.truncate(len);
                }
                return Err(reason);
            }
        }
    }
    Ok(receipts)
}

#[cfg(test)]
mod tests;

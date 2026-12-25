#[path = "sheets/dnd.rs"]
mod dnd;
#[path = "sheets/veil.rs"]
pub(crate) mod veil;

use super::{Act, Built, Cx, VttEndpoint};
use crate::edition_controls::Edit;
use crate::ruleset::{self, Action, State, character_name, fight, forms::{self, Form}, sight::Sight};
use chirograph::{AdvertisedAction, IntentEffect};
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::Seat;
use isocosm_core::table_sheet::{FIGHT_VALUE, SHEET_VALUE, SheetView};
use isocosm_system::active_effects::{self as effects, Records};

pub(super) type Offers = (Vec<AdvertisedAction>, Vec<Act>);

pub(super) fn offer(offers: &mut Offers, id: &str, label: &str, why: &str, act: Action) {
    offers.0.push(action(id, label, why, NULL, IntentEffect::DomainTruth));
    offers.1.push(Act::Ruleset(act));
}

pub(super) fn form(offers: &mut Offers, id: &str, label: &str, why: &str, schema: &str, form: Form) {
    offers.0.push(action(id, label, why, schema, IntentEffect::DomainTruth));
    offers.1.push(Act::Edition(Edit::Form(form)));
}

pub(super) fn sheet_value(view: &SheetView) -> Result<chirograph::CardValueV1, String> {
    Ok(value(SHEET_VALUE, serde_json::to_string(view).map_err(|e| e.to_string())?))
}

fn push(built: &mut Built, id: String, title: &str, values: Vec<chirograph::CardValueV1>, offers: Offers) {
    built.push(Item { id, card: card(title, values, &["experimental"]), actions: offers.0 }, offers.1);
}

pub(crate) fn build(endpoint: &VttEndpoint, cx: &Cx) -> Result<Built, String> {
    let access = cx.cut.access;
    endpoint.world.read_sections(|session,sections| {
        let state=State::read(sections)?.unwrap_or_else(||State::new(session.sim.genesis().seed));
        let map=state.current_map(session)?;
        let pathfinder=super::sheets_pf2e::plays(sections)?;
        let set = ruleset::pack_set(sections)?;
        let ars = (set.edition == isocosm_system::ars::SYSTEM)
            .then(|| ruleset::ars::catalog(&set)).transpose()?;
        let game=crate::native::GameBindings::decode(sections.get(crate::endpoint::MODE).map_or(&[],Vec::as_slice))?;
        let propose=game.shared_players().is_some();
        let sight=Sight::new(session,&game,access);
        let mut built=Built::new();
        let native=session.sim.state();
        let mut bodies:std::collections::BTreeSet<u64>=state.sheets.keys().map(|id|u64::from(id.0)).collect();
        bodies.extend(native.population.groups.iter().filter(|(_,g)|cosmograph::directing::is_participant(&g.entity))
            .flat_map(|(id,_)|session.sim.played(*id)));
        bodies.extend(native.population.groups.iter().filter(|(_,g)|g.entity.authored.is_some() && g.entity.alive).map(|(id,_)|*id));
        let handoffs=crate::native::handoff::Handoffs::read(session)?;
        let plays=|id:u64|session.sim.plays_body(access.participant.0,id);
        let mine=|id:u64|plays(id) || handoffs.copy(id).is_some_and(|copy|!copy.settled && plays(copy.of));
        bodies.retain(|id|(cx.cut.visible.shows(*id) || mine(*id)) && !handoffs.retired(*id));
        let mut visible=bodies.clone();
        visible.retain(|id| sight.sees(*id));
        for id in bodies {
            if access.seat!=Seat::Dm && !mine(id) {continue;}
            let tid=ruleset::token(id)?;
            let title=character_name(session,id);
            let can_control=ruleset::controls(session,access,id);
            let dm=access.seat==Seat::Dm;
            if let Some(catalog) = &ars {
                let alive=native.population.get(id).is_some_and(|b|b.alive);
                let seat=super::sheets_ars::Seat{control:can_control,gm:dm,alive,propose,tick:native.tick,
                    others:visible.iter().copied().filter(|other|*other!=id).collect(),
                    own:visible.iter().copied().filter(|other|*other!=id&&ruleset::controls(session,access,*other)).collect()};
                super::sheets_ars::body(&mut built,catalog,&state,&map,session,id,tid,&title,&seat)?;
                if can_control && let Some(sheet)=map.sheet(tid) {
                    let weapon=sheet.int(fight::ARS_WEAPON_INITIATIVE).unwrap_or(0);
                    let burden=sheet.int(fight::ARS_BURDEN).unwrap_or(0);
                    let mut offers=Offers::default();
                    form(&mut offers,forms::GEAR,"Set fighting gear","Weapon initiative and armour burden count toward initiative.",
                        &forms::gear_schema(weapon,burden),Form::Gear(id));
                    push(&mut built,format!("gear:{id}"),&format!("{title}: in a fight"),
                        vec![value("Weapon initiative",weapon),value("Armour burden",burden)],offers);
                }
                continue;
            }
            if pathfinder {
                let alive=native.population.get(id).is_some_and(|b|b.alive);
                let targets:Vec<u64>=visible.iter().copied().filter(|t|*t!=id && map.sheet(ruleset::token(*t).unwrap()).is_some_and(|s|s.int("dead").unwrap_or(0)==0)
                    && native.population.get(id).and_then(|b|b.resident_site()).is_some_and(|site|native.population.get(*t).and_then(|b|b.resident_site())==Some(site))
                    ).collect();
                let mut strides=if can_control {super::sheets_pf2e::strides(&state,session,sections,id,tid,dm)} else {Vec::new()};
                strides.retain(|(_,at,_)|sight.clear_ground(id,*at));
                let targets=targets.into_iter().map(|t|(t,character_name(session,t))).collect();
                let seat=super::sheets_pf2e::Seat{control:can_control,gm:dm,alive,measured:state.cells_per_square.is_some(),targets,strides};
                super::sheets_pf2e::body(&mut built,&state,&map,id,tid,&title,&seat)?;
                continue;
            }
            dnd::body(&mut built,&dnd::Body{state:&state,map:&map,session,sections,access,id,token:tid,name:&title,visible:&visible})?;
        }
        if let Some(records)=Records::read(&map)? {
            for effect in records.effects.values() {
                let caster=u64::from(effect.caster.0);
                if access.seat!=Seat::Dm && !mine(caster) {continue;}
                let running=effect.running(records.tick);
                let mut offers=Offers::default();
                if running && ruleset::controls(session,access,caster) {
                    offer(&mut offers,"vtt.effect-dismiss","End concentration","",Action::Dismiss{actor:caster,effect:effect.id});
                }
                let target=match &effect.target {effects::Target::Item(item)=>state.inventories.values().find_map(|inv|inv.items.get(item)).map_or_else(||"Weapon no longer present".into(),|item|item.name.clone()),
                    effects::Target::Creature(id)=>sight.name(u64::from(id.0))};
                let ended=effect.ended.as_ref().map(|(_,why)|match why {
                    effects::End::Expired=>"Duration elapsed".into(),effects::End::Dismissed=>"Caster ended concentration".into(),
                    effects::End::Concentration=>"Concentration lost".into(),effects::End::Incapacitated=>"Caster incapacitated".into(),
                    effects::End::Dispelled{ruling}=>format!("Dispelled: {ruling}"),effects::End::Replaced{ruling}=>format!("Replaced: {ruling}")}).unwrap_or_else(||"Still running".into());
                push(&mut built,format!("effect:{}",effect.id),"Magic Weapon",vec![value("Caster",character_name(session,caster)),value("Target",target),
                    value("State",if effect.applies(records.tick) {"active"} else if running {"suppressed"} else {"ended"}),
                    value("Seconds remaining",if running {effect.expires.saturating_sub(records.tick).saturating_mul(records.tick_microseconds)/1_000_000} else {0}),
                    value("End cause",ended)],offers);
                if running && access.seat==Seat::Dm && state.encounter.is_none() {
                    if game.shared_players().is_some() {
                        built.push(Item {id:format!("effect-time:{}",effect.id),card:card("Effect and table time",vec![],&["time"]),
                            actions:vec![action("vtt.effect-propose-expiry","Propose downtime until this effect ends","Propose elapsed time through the table's ordinary consent path.",NULL,IntentEffect::DomainTruth)]},
                            vec![Act::Send(cosmograph_overlay::vtt::VttIntent::Time(cosmograph_overlay::vtt::TimeIntent::Downtime{ticks:effect.expires-records.tick}))]);
                    }
                }
            }
        }
        let shows=|id:u64|access.seat==Seat::Dm || visible.contains(&id);
        if pathfinder {
            super::sheets_pf2e::table(&mut built,&state,&map,session,access.seat==Seat::Dm,ruleset::elapsed_clock(session, Some(&state))?,propose, &visible)?;
        } else if let Some(view)=fight::view(&set.edition,&state,&map,session,|_| true) {
            let view=veil::fight(view,shows);
            let mut values=vec![value("Round",view.round)];
            values.extend(view.order.iter().map(|turn|value(
                if view.turn==Some(turn.body) {format!("Now: {}",turn.name)} else {turn.name.clone()},
                if shows(turn.body) {format!("initiative {}, {}",turn.score,turn.left)} else {veil::OUT_OF_SIGHT.into()})));
            values.push(value(FIGHT_VALUE,serde_json::to_string(&view).map_err(|e|e.to_string())?));
            let mut offers=Offers::default();
            if let Some(body)=view.turn && (access.seat==Seat::Dm || ruleset::controls(session,access,body)) {
                offer(&mut offers,"vtt.end-turn","End turn","Pass to the next in initiative order.",Action::EndTurn(body));
            }
            if access.seat==Seat::Dm {
                offer(&mut offers,"vtt.encounter-end","End the fight","",Action::EndEncounter);
            }
            push(&mut built,"fight-table".into(),"Fight",values,offers);
        }
        if access.seat==Seat::Dm {
            let sites=super::encounter_roster::available(&state,session)?;
            super::encounter_roster::append(&mut built,cx,session,&sites,state.encounter.is_some());
        }
        if let Some(catalog) = &ars {
            super::sheets_ars::covenant(&mut built, &catalog.records, &state, session, &game, &set, access.seat == Seat::Dm);
        }
        let mut offers=Offers::default();
        form(&mut offers,forms::ROLL,"Roll dice","The result is shown to the whole table.",&forms::dice_schema(),Form::Roll);
        push(&mut built,"dice".into(),"Dice",vec![],offers);
        let own=session.sim.played(access.participant.0);
        for (index,entry) in state.log.iter().enumerate().rev()
            .filter_map(|(index,entry)|veil::told(entry,&own,&sight,session,access.seat==Seat::Dm).map(|entry|(index,entry))).take(8) {
            let mut values=vec![value("Result",&entry.note)];
            values.extend(entry.rolls.iter().map(|roll|value(&roll.by,format!("{} = {}; dice {:?}",roll.expr,roll.total,roll.dice))));
            push(&mut built,format!("ruleset-log:{}",state.folded+index as u64),"Table result",values,Offers::default());
        }
        crate::portable::offer_waiting(&mut built,sections,access)?;
        Ok(built)
    })?
}

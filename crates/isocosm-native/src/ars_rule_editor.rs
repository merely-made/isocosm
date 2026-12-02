//! Campaign rule choices are window-local until the GM saves them together.
use super::{Act, Built, VttEndpoint, game};
use crate::founding::{PackSet, RuleSelection};
use crate::{native, ruleset};
use chirograph::IntentEffect;
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::Seat;
use isocosm_system::ars::{
    self,
    policy::{Options, RuleKind, target_label},
};

#[derive(Clone, Debug)]
pub(crate) enum Edit {
    Open,
    Cancel,
    Toggle { id: String, on: bool },
    Prefer { target: String, id: Option<String> },
    Save,
}

pub(super) struct Draft {
    baseline: PackSet,
    pending: RuleSelection,
    options: std::sync::Arc<Options>,
}

pub(super) fn edit(endpoint: &mut VttEndpoint, edit: Edit) -> Result<(), String> {
    let access = endpoint.window.projection()?.access;
    if access.seat != Seat::Dm {
        return Err("changing campaign rules requires the GM seat".into());
    }
    let current = endpoint.world.read_sections(|session, sections| {
        native::current_access(session, access)?;
        native::seats::require_held(&game(sections), access)?;
        ruleset::pack_set(sections)
    })??;
    if current.edition != ars::SYSTEM {
        return Err("this campaign has no Ars rule settings".into());
    }
    match edit {
        Edit::Open => {
            endpoint.rules_draft = Some(Draft {
                pending: current.rules.clone(),
                options: current.rule_options()?,
                baseline: current,
            });
            return Ok(());
        },
        Edit::Cancel => {
            endpoint.rules_draft = None;
            return Ok(());
        },
        _ => {},
    }
    let draft = endpoint
        .rules_draft
        .as_mut()
        .ok_or("open the campaign rule editor first")?;
    if current != draft.baseline {
        return Err("campaign rules changed in another window. Reopen the editor.".into());
    }
    match edit {
        Edit::Toggle { id, on } => {
            if !draft.options.rules.contains_key(&id) {
                return Err("the selected books do not offer this rule".into());
            }
            if on {
                draft.pending.enabled.insert(id);
            } else {
                draft.pending.enabled.remove(&id);
            }
            draft.pending.retain_available(&draft.options)
        },
        Edit::Prefer { target, id } => {
            draft
                .pending
                .choose_resolution(&draft.options, &target, id.as_deref())
        },
        Edit::Save => {
            endpoint
                .world
                .product_sections(endpoint.window.cut()?, |session, sections| {
                    native::current_access(session, access)?;
                    native::seats::require_held(&game(sections), access)?;
                    if ruleset::pack_set(sections)? != draft.baseline {
                        return Err(
                            "campaign rules changed in another window. Reopen the editor.".into(),
                        );
                    }
                    let mut next = sections.clone();
                    if draft.pending != draft.baseline.rules {
                        next.insert(
                            ruleset::ARS_RULES.into(),
                            serde_json::to_vec(&draft.pending).map_err(|e| e.to_string())?,
                        );
                        ruleset::pack_set(&next)?;
                        ruleset::State::read(&next)?;
                    }
                    Ok(((), next))
                })?;
            endpoint.rules_draft = None;
            Ok(())
        },
        Edit::Open | Edit::Cancel => unreachable!(),
    }
}

fn control(id: &str, label: &str, edit: Edit) -> (chirograph::AdvertisedAction, Act) {
    let effect = if matches!(edit, Edit::Save) {
        IntentEffect::DomainTruth
    } else {
        IntentEffect::Curation
    };
    let help = match edit {
        Edit::Save => "Apply the pending choices to this campaign.",
        _ => "",
    };
    (action(id, label, help, NULL, effect), Act::EditRules(edit))
}

pub(super) fn append(endpoint: &VttEndpoint, built: &mut Built) -> Result<(), String> {
    let current = endpoint
        .world
        .read_sections(|_, sections| ruleset::pack_set(sections))??;
    if current.edition != ars::SYSTEM {
        return Ok(());
    }
    let draft = endpoint.rules_draft.as_ref();
    let mut details = vec![value(
        "Enabled in this campaign",
        current.rules.enabled.len(),
    )];
    let mut controls = Vec::new();
    match draft {
        Some(draft) if draft.baseline == current => {
            if draft.pending != current.rules {
                details.push(value("Enabled in this edit", draft.pending.enabled.len()));
            }
            if draft.options.rules.is_empty() {
                details.push(value(
                    "Books",
                    "The selected books offer no optional rules.",
                ));
            }
            controls.push(control("vtt.ars-rules-save", "Save rules", Edit::Save));
            controls.push(control("vtt.ars-rules-cancel", "Cancel edit", Edit::Cancel));
        },
        _ => {
            if draft.is_some() {
                details.push(value(
                    "Edit",
                    "Another GM saved changes. Reopen to use the current choices.",
                ));
            }
            controls.push(control("vtt.ars-rules-open", "Configure rules", Edit::Open));
        },
    }
    let (actions, acts) = controls.into_iter().unzip();
    built.push(
        Item {
            id: "ars-rules".into(),
            card: card("Campaign rules", details, &[]),
            actions,
        },
        acts,
    );
    let Some(draft) = draft.filter(|draft| draft.baseline == current) else {
        return Ok(());
    };
    for (id, rule) in &draft.options.rules {
        let enabled = draft.pending.enabled.contains(id);
        let (pack_id, _) = id
            .split_once(':')
            .ok_or("expected a source-qualified rule")?;
        let book = isocosm_campaign::bundled_pack(pack_id)?;
        let mut details = vec![
            value("Book", &book.manifest().name),
            value("Source", &rule.source),
            value(
                "Applies",
                match rule.kind {
                    RuleKind::Manual => "GM adjudicates at the table",
                    RuleKind::Amendment => "Rules engine",
                },
            ),
            value("Selection", if enabled { "Enabled" } else { "Disabled" }),
        ];
        if let Some(amount) = rule.value {
            details.push(value(target_label(&rule.target), amount));
        }
        let (action, act) = control(
            if enabled {
                "vtt.ars-rule-disable"
            } else {
                "vtt.ars-rule-enable"
            },
            if enabled {
                "Disable rule"
            } else {
                "Enable rule"
            },
            Edit::Toggle {
                id: id.clone(),
                on: !enabled,
            },
        );
        built.push(
            Item {
                id: format!("ars-rule:{id}"),
                card: card(&rule.name, details, &[]),
                actions: vec![action],
            },
            vec![act],
        );
    }
    for (target, ids) in draft.options.conflicts(&draft.pending.enabled)? {
        let reconciliations: Vec<_> = draft
            .options
            .matching_reconciliations(&target, &ids)
            .collect();
        let effective = draft.pending.resolutions.get(&target).or_else(|| {
            if let [(id, _)] = reconciliations.as_slice() {
                Some(*id)
            } else {
                None
            }
        });
        let mut details = vec![value(
            "Choice",
            effective
                .and_then(|id| {
                    draft
                        .options
                        .rules
                        .get(id)
                        .map(|rule| rule.name.as_str())
                        .or_else(|| {
                            draft
                                .options
                                .reconciliations
                                .get(id)
                                .map(|r| r.name.as_str())
                        })
                })
                .unwrap_or("Choose a resolution"),
        )];
        let mut controls = Vec::new();
        let candidates = ids
            .iter()
            .map(|id| {
                let rule = &draft.options.rules[id];
                (
                    id,
                    &rule.name,
                    &rule.source,
                    rule.value.expect("typed amendment"),
                )
            })
            .chain(
                reconciliations
                    .iter()
                    .map(|(id, r)| (*id, &r.name, &r.source, r.value)),
            );
        for (index, (id, name, source, amount)) in candidates.enumerate() {
            details.push(value(name, format!("{amount} ({source})")));
            controls.push(control(
                &format!("vtt.ars-rules-prefer-{index}"),
                &format!("Use {name} ({amount})"),
                Edit::Prefer {
                    target: target.clone(),
                    id: Some(id.clone()),
                },
            ));
        }
        if draft.pending.resolutions.contains_key(&target) {
            let label = if reconciliations.len() == 1 {
                "Use the selected pack’s reconciliation"
            } else {
                "Clear resolution"
            };
            controls.push(control(
                "vtt.ars-rules-clear",
                label,
                Edit::Prefer {
                    target: target.clone(),
                    id: None,
                },
            ));
        }
        let (actions, acts) = controls.into_iter().unzip();
        built.push(
            Item {
                id: format!("ars-conflict:{target}"),
                card: card(format!("Resolve {}", target_label(&target)), details, &[]),
                actions,
            },
            acts,
        );
    }
    Ok(())
}

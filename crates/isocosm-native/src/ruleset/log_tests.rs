use super::initiative::{Effect, Trigger};
use super::*;

fn entry(action: Action, note: String) -> Log {
    Log {
        by: 1,
        tick: 0,
        action,
        note,
        rolls: Vec::new(),
    }
}

fn scheduled() -> Action {
    Action::ScheduleEvent(Trigger {
        cause: "the bridge gives way".into(),
        round: 2,
        after: 1,
        effect: Effect::OffGuard {
            target: 1,
            on: true,
        },
        deadline: None,
    })
}

#[test]
fn a_heavy_log_folds_long_before_its_count_limit_and_keeps_what_is_relied_on() {
    let mut state = State::new(3);
    state.log.push(entry(scheduled(), "scheduled".into()));
    for number in 0..700 {
        state.log.push(entry(
            Action::Roll { dice: "d6".into() },
            format!("{number} {}", "a".repeat(2000)),
        ));
    }
    state.fold_log();
    assert!(serde_json::to_vec(&state.log).unwrap().len() < LOG_BYTE_LIMIT);
    assert!(state.log.len() < 700 && state.log.len() > 100);
    assert_eq!(state.entries_made(), 701);
    assert_eq!(state.log[0].note, "scheduled");
    assert!(state.log.last().unwrap().note.starts_with("699 "));

    let folded = state.folded;
    state.fold_log();
    assert_eq!(state.folded, folded);
}

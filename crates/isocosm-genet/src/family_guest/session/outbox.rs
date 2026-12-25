use super::super::kept::{Table, Waiting};
use super::*;

pub(super) enum Delivery {
    NotSent(String),
    Answered(IntentResult),
    Lost(String),
}

pub(super) trait Outbox {
    fn table(&mut self) -> &mut Table;
    fn deliver(&mut self, waiting: &Waiting) -> Delivery;
    fn catch_up(&mut self, send: &dyn Fn(Event)) -> Result<(), String>;
}

impl Outbox for Session<'_> {
    fn table(&mut self) -> &mut Table {
        self.table
    }

    fn deliver(&mut self, waiting: &Waiting) -> Delivery {
        let intent = match self.table.intent_for(waiting) {
            Ok(intent) => intent,
            Err(reason) => return Delivery::NotSent(reason),
        };
        match self.link.request(CarrierRequestBody::Intent(intent)) {
            Ok(CarrierResponseBody::Intent(result)) => Delivery::Answered(result),
            Ok(_) => Delivery::Lost("the owner answered another request".into()),
            Err(error) => Delivery::Lost(error),
        }
    }

    fn catch_up(&mut self, send: &dyn Fn(Event)) -> Result<(), String> {
        self.refresh(send)
    }
}

pub(super) fn send_waiting(outbox: &mut impl Outbox, send: &dyn Fn(Event)) -> Result<(), String> {
    outbox.table().settle_sending();
    while let Some(waiting) = outbox.table().next_to_send() {
        let said = match outbox.deliver(&waiting) {
            Delivery::NotSent(reason) => outbox.table().could_not_send(&waiting, &reason),
            Delivery::Lost(error) => {
                send(Event::Status(outbox.table().may_have_arrived(&waiting)));
                return Err(error);
            },
            Delivery::Answered(result) => {
                let stale = matches!(result, IntentResult::Stale { .. });
                if stale && outbox.table().queue_again_after_stale(&waiting) {
                    outbox.catch_up(send)?;
                    continue;
                }
                let said = outbox.table().answered(&waiting, result);
                send(Event::Status(said));
                send(Event::Projections(outbox.table().views(true)));
                outbox.catch_up(send)?;
                continue;
            },
        };
        send(Event::Status(said));
        send(Event::Projections(outbox.table().views(true)));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        table: Table,
        answers: Vec<IntentResult>,
        link_holds: bool,
    }

    impl Outbox for Fake {
        fn table(&mut self) -> &mut Table {
            &mut self.table
        }

        fn deliver(&mut self, _: &Waiting) -> Delivery {
            Delivery::Answered(self.answers.remove(0))
        }

        fn catch_up(&mut self, _: &dyn Fn(Event)) -> Result<(), String> {
            match self.link_holds {
                true => Ok(()),
                false => Err("the link dropped".into()),
            }
        }
    }

    fn kept(path: &std::path::Path) -> Table {
        let waiting = serde_json::json!({
            "offers": [], "snapshots": {}, "cards": [], "answers": [], "next": 1,
            "waiting": [{
                "number": 1, "projection": "vtt:map", "source": "s", "name": "Walk (Wren)",
                "action": "walk", "payload": []
            }],
        });
        std::fs::write(path, serde_json::to_vec(&waiting).unwrap()).unwrap();
        Table::open(path.to_path_buf())
    }

    fn scratch() -> PathBuf {
        std::env::temp_dir().join(format!("isocosm-outbox-{}.json", uuid::Uuid::new_v4()))
    }

    fn said(table: &Table) -> Vec<String> {
        let views = table.views(true).unwrap();
        views
            .iter()
            .flat_map(|view| &view.cards)
            .map(|card| format!("{}: {}", card.title, card.values[0].value))
            .collect()
    }

    fn stale() -> IntentResult {
        IntentResult::stale(chirograph::SceneEpoch(1), chirograph::Revision(2))
    }

    #[test]
    fn an_answer_is_kept_even_if_the_link_drops_while_catching_up() {
        let path = scratch();
        let mut fake = Fake {
            table: kept(&path),
            answers: vec![IntentResult::Accepted],
            link_holds: false,
        };
        assert!(send_waiting(&mut fake, &|_| {}).is_err());
        let after = said(&Table::open(path.clone()));
        assert_eq!(after, ["Sent while you were away: Accepted: Walk (Wren)"]);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn an_action_cut_off_while_being_sent_is_said_to_perhaps_have_arrived() {
        let path = scratch();
        let mut table = kept(&path);
        table.next_to_send().unwrap();
        assert_eq!(said(&table), ["Walk (Wren): Being sent"]);
        drop(table);
        let after = said(&Table::open(path.clone()));
        assert_eq!(after.len(), 1);
        assert!(after[0].contains("dropped while sending Walk (Wren)"), "{after:?}");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_stale_answer_queues_the_action_again_once() {
        let path = scratch();
        let mut fake = Fake {
            table: kept(&path),
            answers: vec![stale()],
            link_holds: false,
        };
        assert!(send_waiting(&mut fake, &|_| {}).is_err());
        assert_eq!(said(&Table::open(path.clone())), ["Walk (Wren): Waiting to be sent"]);
        fake.table = Table::open(path.clone());
        fake.answers = vec![stale()];
        fake.link_holds = true;
        send_waiting(&mut fake, &|_| {}).unwrap();
        let after = said(&fake.table);
        assert_eq!(after.len(), 1);
        assert!(after[0].contains("kept changing"), "{after:?}");
        std::fs::remove_file(path).unwrap();
    }
}

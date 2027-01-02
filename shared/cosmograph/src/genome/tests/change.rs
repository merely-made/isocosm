use super::{super::choice::Urges, *};

fn made(genome: &Genome, mark: impl Fn(&mut Vitals)) -> Vitals {
    let mut v = Vitals::default();
    mark(&mut v);
    v.feel(Event::Fed);
    live_for(&mut v, genome, &Around::default(), 1);
    v
}

fn laying(control: Option<Control>, copies: u16, amount: u8) -> Genome {
    let gene = Gene::Produce { what: Chem::Shared(7), when: When::On(Event::Fed), into: Into::Body, amount, costs: true, daily: false };
    let row = |copy| Row { from: "trait:a".into(), at: 0, copy, stage: Stage::Always, control, steady: 0, gene };
    Genome::new(Vec::new(), (0..copies).map(row).collect())
}

#[test]
fn each_copy_asks_for_its_own_and_the_outlet_limits_them() {
    let g = Genetics::default();
    let grown = |copies, amount| {
        let v = made(&laying(None, copies, amount), |_| {});
        (level(&v, "growth"), v.clone().owed)
    };
    assert_eq!(grown(1, 30), (30, 30));
    assert_eq!(grown(2, 30), (60, 60));
    assert_eq!(grown(3, 120), (g.outlet, u32::from(g.outlet)), "what the outlet cannot pass is not paid for");
}

#[test]
fn one_row_holds_or_lifts_another() {
    let grown = |control, hurt| level(&made(&laying(Some(control), 1, 60), |v| v.levels[4] = hurt), "growth");
    let (held, lifted) = (Control::Held(Chem::Shared(4)), Control::Lifted(Chem::Shared(4)));
    assert_eq!((grown(held, 0), grown(held, 255)), (60, 0));
    assert!((1..60).contains(&grown(held, 128)));
    assert_eq!((grown(lifted, 0), grown(lifted, 128)), (0, 60));
    assert!(grown(lifted, 255) > 100);
    let flesh = Gene::Produce { what: Chem::World(0), when: When::Always, into: Into::Flesh, amount: 9, costs: true, daily: false };
    let mut wrong = laying(Some(held), 1, 60);
    wrong.rows[0].gene = flesh;
    assert!(wrong.validate(&Genetics::default()).is_err(), "nothing holds back what growth laid down");
}

#[test]
fn copied_senses_sway_a_choice_no_further_than_one_can() {
    let g = Genetics::default();
    let eager = |copies| {
        let gene = Gene::Wire { from: Cue::Level(Chem::Shared(4)), to: Urge::Eat, weight: 6 };
        let row = |copy| Row { from: "trait:a".into(), at: 0, copy, stage: Stage::Always, control: None, steady: 0, gene };
        let own = Genome::new(Vec::new(), (0..copies).map(row).collect());
        let mut v = Vitals::default();
        v.levels[4] = 100;
        Urges::of(own.program(&g), &v, 1, g.pull).eat
    };
    assert_eq!((eager(1), eager(2)), (600, 1200));
    assert_eq!((eager(3), eager(40)), (1600, 1600));
}

#[test]
fn steady_rows_change_less_and_length_costs_at_birth() {
    let g = Genetics::default();
    let mut own = (*genome("a", &["need:hunger", "need:wound", "process:body:rest"])).clone();
    own.rows.iter_mut().for_each(|r| r.steady = if r.from == "need:wound" { 3 } else { -3 });
    let (mut steady, mut restless, mut rates) = (0, 0, std::collections::BTreeSet::new());
    for seed in 0..600 {
        let Some(next) = mutated(&own, &g, seed) else { continue };
        let of = |all: &Genome, key: &str| all.rows.iter().filter(|r| r.from == key).cloned().collect::<Vec<_>>();
        steady += usize::from(of(&next, "need:wound") != of(&own, "need:wound"));
        restless += usize::from(of(&next, "need:hunger") != of(&own, "need:hunger"));
        rates.insert(next.rate(&g));
    }
    assert!(steady * 4 < restless, "{steady} changes in eight steady rows, {restless} in one restless row");
    assert!(rates.len() > 3, "how often a line changes can itself change");
    let (short, long) = (Genome::new(Vec::new(), own.rows[..2].to_vec()), own);
    let owes = |line: &Genome| Vitals::default().newborn(&g, line, None).owed;
    assert_eq!((owes(&short), owes(&long)), (2 * g.copying, long.rows.len() as u32 * g.copying));
}

use super::*;

const LIFE: [&str; 4] = ["need:hunger", "need:wound", "process:ecology:birth", "process:body:rest"];

fn with<'a>(extra: &[&'a str]) -> Vec<&'a str> {
    LIFE.into_iter().chain(extra.iter().copied()).collect()
}

fn eat(v: &mut Vitals, g: &Genetics, prey: &Genome, line: &str) {
    let program = prey.program(g);
    v.feel(Event::Eating);
    v.taste(odour(program.smell, line));
    program.flesh.iter().for_each(|d| v.swallow(g, d.id, d.level));
}

#[test]
fn poisoned_flesh_hurts_its_eater_and_its_smell_is_remembered() {
    let g = Genetics::default();
    let (eater, toxic, plain) = (genome("eater", &LIFE), genome("toxic", &["trait:alkaloid"]), genome("plain", &LIFE));
    let (mut a, mut b) = (Vitals::default(), Vitals::default());
    let mut worst = (0, 0);
    for _ in 0..8 {
        eat(&mut a, &g, &toxic, "toxic");
        eat(&mut b, &g, &plain, "plain");
        for _ in 0..30 {
            live_for(&mut a, &eater, &Around::default(), 1);
            live_for(&mut b, &eater, &Around::default(), 1);
            worst = (worst.0.max(level(&a, "hurt")), worst.1.max(level(&b, "hurt")));
        }
    }
    assert!(worst.0 > 25 && worst.1 == 0, "hurt reached {worst:?}");
    let (bad, good) = (odour(toxic.program(&g).smell, "toxic"), odour(plain.program(&g).smell, "plain"));
    assert!(a.worth(bad) < 0, "the poison is remembered as {}", a.worth(bad));
    assert!(a.refuses(&g, bad, 200) > a.refuses(&g, good, 200));
    assert!(a.refuses(&g, bad, 200) > a.refuses(&g, bad, 0), "a starving body is less choosy");
}

#[test]
fn a_likeness_is_shunned_with_what_it_resembles() {
    let g = Genetics::default();
    let mut v = Vitals::default();
    v.taste(0b1111_0000);
    for _ in 0..6 {
        v.credit(&g, -8);
    }
    let (same, near, far) = (v.worth(0b1111_0000), v.worth(0b0111_1000), v.worth(0b1_0000_0000));
    assert!(same < near && near < 0 && far == 0, "{same} {near} {far}");
}

#[test]
fn a_divided_mind_keeps_every_memory_and_a_newborn_a_third() {
    let g = Genetics::default();
    let mut v = Vitals::default();
    v.taste(0b1111_0000);
    (0..6).for_each(|_| v.credit(&g, -8));
    v.levels[4] = 90;
    let (whole, alone, young) = (v.divided(true), v.divided(false), v.newborn(&g, &genome("a", &LIFE), None));
    assert_eq!(whole.memories, v.memories);
    assert_eq!((whole.levels, alone.levels), (v.levels, v.levels), "a piece is the same flesh");
    assert_eq!(whole.recent, v.recent, "an unfinished lesson goes with both");
    assert!(alone.memories.is_empty() && alone.recent.is_empty());
    assert_eq!(i32::from(young.memories[0].worth), i32::from(v.memories[0].worth) / 3);
    assert_eq!(young.levels, Vitals::default().levels);
}

#[test]
fn a_line_is_proof_against_its_own_poison() {
    let g = Genetics::default();
    let toxic = genome("toxic", &with(&["trait:alkaloid"]));
    let mut v = Vitals::default();
    for _ in 0..6 {
        eat(&mut v, &g, &toxic, "toxic");
        live_for(&mut v, &toxic, &Around::default(), 20);
        assert_eq!(level(&v, "hurt"), 0);
    }
}

#[test]
fn a_steady_day_matches_the_same_steps_taken_singly() {
    let g = Genetics::default();
    let own = genome("a", &with(&["trait:allelochemical", "trait:alkaloid"]));
    let program = own.program(&g);
    let lit: Vec<bool> = (0..144).map(|i| (36..108).contains(&i)).collect();
    let mut whole = Vitals::default();
    let day = Day {
        g: &g, program, lit: &lit, first: 1, held: 10, fed: 0, rooted: true, count: 5, meals: &[], hits: 0, bite: &[],
    };
    let lived = live(&mut whole, &day, &mut Around::default());
    let mut single = Vitals::default();
    let (mut around, mut ground) = (Around::default(), 0);
    for (i, lit) in lit.iter().enumerate() {
        around.lights(*lit);
        around.dawn = i == 143;
        let mut out = Outcome::default();
        step(&mut single, &Body { program, fuel: fuel(&g, 10), rooted: true, count: 5 }, &g, &around, &mut out);
        ground += out.emitted.ground.iter().map(|(_, n)| n).sum::<u64>();
    }
    let due = single.due(&g);
    assert_eq!(whole, single);
    assert_eq!(lived.due, due);
    assert_eq!(lived.emitted.ground.iter().map(|(_, n)| n).sum::<u64>(), ground);
    assert_eq!(lived.steps, 144);
}

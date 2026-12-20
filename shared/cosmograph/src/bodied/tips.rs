use super::*;

const STEM: u8 = 6;
const LENGTHEN: u8 = 2;
const EVERY: u8 = 2;
const TAPER: u8 = 2;
const TOTAL: u16 = 72;

pub fn tips(rules: &Rules) -> Result<Development> {
    let (stem, frond) = (kind("block"), kind("broad"));
    for k in [&stem, &frond] {
        if !rules.kinds.contains_key(k) {
            return Err(format!("no {k} kind to grow a plant from"));
        }
    }
    let seed = Tagma { socket: FLANK, ..bearing(STEM, "block", "broad", 1, FLANK) };
    let grammar = Grammar {
        seed: vec![seed],
        rules: vec![
            Rule::Repeat { tagma: 0, by: LENGTHEN },
            Rule::Branch {
                tagma: 0,
                every: EVERY,
                depth: 2,
                taper: TAPER,
                anchor: Anchor::Tip,
                facing: LIT,
            },
            Rule::Allocate { total: TOTAL },
        ],
    };
    let recipe = Recipe {
        tagmata: unfold(&grammar)?,
        variance: 0,
        absence: [0, 1],
        riff: [0, 1],
        vary: [0, 1],
    };
    Ok(Development {
        lexicon: BTreeSet::from([stem, frond]),
        recipe,
        policy: Policy::default(),
        domain: 0,
        clutch: 1,
        anamorphic: false,
        tracts: vec![],
        systems: Default::default(),
        comfort: 0,
        grammar: Some(grammar),
    })
}

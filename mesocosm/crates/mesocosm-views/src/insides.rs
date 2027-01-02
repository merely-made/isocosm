use cambium::{AnyView, DetailRow, DetailSection, GenetCtx, GenetElement, detail_panel, el, text};
use cosmograph::{genome::{Reading, reading}, schema::Id, simulation::Simulation, trophic::{self, Trophic}};

#[cfg(test)]
mod tests;
mod words;

pub use words::{act_words, memory_words, row_source, working_words};

pub type InsidesChild = Box<dyn AnyView<Insides, (), GenetCtx, GenetElement>>;

const BAR: u32 = 96;
const MOST_LIKE: usize = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Insides {
    pub whose: String,
    pub levels: Vec<(String, u8)>,
    pub doses: Vec<(String, String)>,
    pub doing: String,
    pub memories: Vec<(String, String)>,
    pub working: Vec<(String, String)>,
    pub title: String,
}

fn amounts(doses: &[(String, u8)]) -> String {
    doses.iter().map(|(name, level)| format!("{name} {level}")).collect::<Vec<_>>().join(", ")
}

pub fn insides_of(sim: &Simulation, id: Id) -> Option<Insides> {
    let body = sim.state().population.get(id).filter(|e| e.alive)?;
    let read: Reading = reading(sim, id)?;
    let genetics = sim.genesis().rules.genome.as_ref()?;
    let line = |key: &str| {
        let member = sim.state().population.groups.values().map(|c| &*c.entity).find(|e| e.alive && e.lineage == key);
        let word = match member.and_then(trophic::of) {
            Some(Trophic::Producer) => "producer",
            Some(Trophic::Consumer) => "consumer",
            Some(Trophic::Decomposer) => "decomposer",
            None => "line",
        };
        format!("{word} {}", crate::short_key(key))
    };
    let mut working: Vec<(String, Vec<(String, usize)>)> = Vec::new();
    for at in &read.working {
        let row = &read.genome.rows[at.row];
        let (source, says) = (row_source(&row.from), working_words(genetics, &read.genome, &row.gene, at.strength));
        let held = match working.iter().position(|(name, _)| *name == source) {
            Some(i) => &mut working[i].1,
            None => {
                working.push((source, Vec::new()));
                &mut working.last_mut()?.1
            },
        };
        match held.iter_mut().find(|(words, _)| *words == says) {
            Some((_, times)) => *times += 1,
            None => held.push((says, 1)),
        }
    }
    let times = |(words, n): (String, usize)| if n > 1 { format!("{words} ×{n}") } else { words };
    let doses = [("in its blood", &read.carried), ("in its gut", &read.gut)];
    Some(Insides {
        whose: format!("body {id}, {}{}", line(&body.lineage), if read.changed { ", born with changes" } else { "" }),
        doses: doses.into_iter().filter(|(_, d)| !d.is_empty()).map(|(name, d)| (name.to_owned(), amounts(d))).collect(),
        doing: read.acts.iter().map(|act| act_words(*act)).collect::<Vec<_>>().join(", "),
        memories: read.memories.iter().map(|m| {
            let named: Vec<String> = m.like.iter().take(MOST_LIKE).map(|key| line(key)).collect();
            let more = m.like.len().saturating_sub(MOST_LIKE);
            let who = match (named.is_empty(), more) {
                (true, _) => "something unlike any line here".into(),
                (_, 0) => named.join(" or "),
                _ => format!("{} or {more} more", named.join(", ")),
            };
            (who, memory_words(m.worth))
        }).collect(),
        title: format!("rows at work, {} of {}", read.working.len(), read.genome.rows.len()),
        working: working.into_iter().map(|(from, all)| (from, all.into_iter().map(times).collect::<Vec<_>>().join("; "))).collect(),
        levels: read.levels,
    })
}

fn level(name: &str, n: u8) -> InsidesChild {
    let part = |class: &'static str, words: String| -> InsidesChild {
        Box::new(el::<_, Insides, ()>("div", text(words)).attr("class", class))
    };
    let fill = el::<_, Insides, ()>("div", ())
        .attr("class", "level-fill")
        .attr("style", format!("width: {}px", u32::from(n) * BAR / 255));
    Box::new(
        el::<_, Insides, ()>("div", vec![
            part("level-name", name.to_owned()),
            Box::new(el::<_, Insides, ()>("div", Box::new(fill) as InsidesChild).attr("class", "level-bar")) as InsidesChild,
            part("level-number", n.to_string()),
        ])
        .attr("class", "level"),
    )
}

pub fn insides_root(insides: &Insides) -> InsidesChild {
    let rows = |all: &[(String, String)]| all.iter().map(|(k, v)| DetailRow::new(k.clone(), v.clone())).collect::<Vec<_>>();
    let panel = |sections: &[DetailSection]| -> InsidesChild { Box::new(detail_panel::<Insides, ()>(sections)) };
    let mut children = vec![panel(&[DetailSection::new("insides", vec![DetailRow::new("whose", insides.whose.clone())])])];
    children.extend(insides.levels.iter().map(|(name, n)| level(name, *n)));
    let mut state = rows(&insides.doses);
    if !insides.doing.is_empty() {
        state.push(DetailRow::new("doing", insides.doing.clone()));
    }
    let mut memories = rows(&insides.memories);
    if memories.is_empty() {
        memories.push(DetailRow::new("food", "nothing yet"));
    }
    let mut sections = Vec::new();
    if !state.is_empty() {
        sections.push(DetailSection::new("now", state));
    }
    sections.push(DetailSection::new("remembers by smell", memories));
    sections.push(DetailSection::new(insides.title.clone(), rows(&insides.working)));
    children.push(panel(&sections));
    Box::new(el::<_, Insides, ()>("div", children).attr("class", "insides"))
}

pub fn insides_css() -> &'static str {
    r#"
.insides {
    width: 276px;
    padding: 10px 12px;
    background-color: #10141aee;
    color: #dfe6dd;
    font-family: sans-serif;
    font-size: 12px;
}
.level { display: flex; align-items: center; height: 15px; }
.level-name { width: 72px; color: #8fa08c; }
.level-bar { width: 96px; height: 6px; background-color: #263026; }
.level-fill { height: 6px; background-color: #6ab0c4; }
.level-number { margin-left: 8px; color: #eaf2e6; }
"#
}

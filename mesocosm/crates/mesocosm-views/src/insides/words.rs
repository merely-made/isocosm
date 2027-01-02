use cosmograph::genome::{Act, At, Cause, Chem, Cue, Event, Gene, Genetics, Genome, Into as Goes, Urge, When};

const SLIGHT: i32 = 5;

pub fn row_source(from: &str) -> String {
    from.rsplit(':').next().unwrap_or(from).replace('-', " ")
}

pub fn act_words(act: Act) -> &'static str {
    match act {
        Act::Wound => "losing tissue to harm",
        Act::Shun => "learning to shun its last meals",
        Act::Seek => "learning to seek its last meals",
        Act::Mark => "marking what harmed it",
        Act::Breed => "ready to breed",
        Act::Stock => "laying down growth",
        Act::Mend => "free to mend",
        Act::Sleep => "going dormant",
        Act::Shut => "shutting its leaves",
        Act::Still => "keeping still",
        Act::Dash => "ready to dash",
        Act::Shed => "shedding a part",
        Act::Turn => "changing its form of life",
        Act::Tend => "tending",
        Act::Feed => "set on feeding",
    }
}

fn event_words(event: Event) -> &'static str {
    match event {
        Event::Fed => "once fed",
        Event::Eating => "while eating",
        Event::Biting => "on biting",
        Event::Touched => "when touched",
        Event::Wounded => "when wounded",
        Event::Bitten => "when bitten",
        Event::Released => "after breeding",
        Event::Relieved => "on relief",
        Event::Housed => "inside a host",
        Event::Light => "in light",
        Event::Dark => "in the dark",
        Event::Cold => "in the cold",
        Event::Dry => "in drought",
        Event::Ripe => "once ripe",
    }
}

fn urge_words(urge: Urge) -> &'static str {
    match urge {
        Urge::Eat => "eating",
        Urge::Rest => "resting",
        Urge::Flee => "fleeing",
        Urge::Approach => "going closer",
        Urge::Hide => "hiding",
        Urge::Strike => "striking",
        Urge::Wait => "waiting",
        Urge::Tend => "tending",
    }
}

pub fn memory_words(worth: i32) -> String {
    match worth {
        0 => "barely".into(),
        n if n.abs() < SLIGHT => format!("slightly {} ({n:+}%)", if n < 0 { "bad" } else { "good" }),
        n => format!("{} ({n:+}%)", if n < 0 { "bad" } else { "good" }),
    }
}

pub fn working_words(g: &Genetics, genome: &Genome, gene: &Gene, strength: i32) -> String {
    let name = |chem: Chem| match chem {
        Chem::Any(_) => format!("any {}", genome.called(g, chem)),
        _ => genome.called(g, chem),
    };
    match *gene {
        Gene::Produce { what, when, into, daily, .. } => {
            let what = name(what);
            let does = match into {
                Goes::Body => format!("makes {what}"),
                Goes::Gut => format!("puts {what} in its gut"),
                Goes::Flesh => format!("holds {what} in its flesh"),
                Goes::Skin => format!("holds {what} on its skin"),
                Goes::Bite => format!("holds {what} in its bite"),
                Goes::Air => format!("gives {what} to the air"),
                Goes::Ground => format!("gives {what} to the ground"),
                Goes::Host => format!("gives {what} to its host"),
            };
            let often = if daily { " each day" } else { "" };
            let when = match when {
                When::Always => String::new(),
                When::On(event) => format!(" {}", event_words(event)),
                When::Taste(c) => format!(" on tasting {}", name(c)),
                When::Smell(c) => format!(" on smelling {}", name(c)),
            };
            format!("{does}{often}{when}")
        },
        Gene::React { take, give, at, .. } => {
            let used = take.into_iter().flatten().map(name).collect::<Vec<_>>().join(" and ");
            let place = match at {
                At::Body => "",
                At::Gut => " in its gut",
                At::Bitten => " when bitten",
            };
            match give {
                Some(c) => format!("turns {used} into {}{place}", name(c)),
                None => format!("breaks down {used}{place}"),
            }
        },
        Gene::Respond { cause, act } => {
            let why = match cause {
                Cause::Over(c, n) => format!("{} over {n}", name(c)),
                Cause::Under(c, n) => format!("{} under {n}", name(c)),
                Cause::On(event) => event_words(event).into(),
            };
            format!("{}, {why}", act_words(act))
        },
        Gene::Wire { from, to, .. } => {
            let why = match from {
                Cue::Level(c) => name(c),
                Cue::Lack(c) => format!("lack of {}", name(c)),
                Cue::Smell(c) => format!("the smell of {}", name(c)),
                Cue::Near => "movement nearby".into(),
            };
            format!("{why} {} {}", if strength < 0 { "keeps it from" } else { "draws it to" }, urge_words(to))
        },
    }
}

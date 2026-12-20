#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Spawn(String),
    Gen(String),
    Choose {
        seed: String,
        domain: String,
        prompt: String,
    },
    Find(String),
    Roll(String),
    Time(u64),
    Help,
    Unknown(String),
}

pub fn parse(input: &str) -> Command {
    let line = input
        .trim()
        .strip_prefix('>')
        .unwrap_or(input.trim())
        .trim();
    if line.is_empty() {
        return Command::Help;
    }
    let (verb, rest) = match line.split_once(char::is_whitespace) {
        Some((v, r)) => (v, r.trim()),
        None => (line, ""),
    };
    match verb.to_ascii_lowercase().as_str() {
        "spawn" | "s" => Command::Spawn(rest.to_owned()),
        "gen" | "generate" | "g" => Command::Gen(rest.to_owned()),
        "choose" | "oracle" => {
            let mut parts = rest.splitn(3, char::is_whitespace);
            let seed = parts.next().unwrap_or_default().trim();
            let domain = parts.next().unwrap_or_default().trim();
            let prompt = parts.next().unwrap_or_default().trim();
            if seed.is_empty() || domain.is_empty() || prompt.is_empty() {
                Command::Unknown("choose (needs seed, domain, and prompt)".to_owned())
            } else {
                Command::Choose {
                    seed: seed.to_owned(),
                    domain: domain.to_owned(),
                    prompt: prompt.to_owned(),
                }
            }
        }
        "find" | "search" => Command::Find(rest.to_owned()),
        "roll" | "r" => Command::Roll(rest.to_owned()),
        "time" | "wait" | "t" => rest.parse::<u64>().map(Command::Time).unwrap_or_else(|_| {
            Command::Unknown(if rest.is_empty() {
                "time (needs a number)".to_owned()
            } else {
                format!("time {rest}")
            })
        }),
        "help" | "?" => Command::Help,
        other => Command::Unknown(other.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbs_parse_with_their_argument() {
        assert_eq!(parse("spawn goblin"), Command::Spawn("goblin".to_owned()));
        assert_eq!(parse("gen npc"), Command::Gen("npc".to_owned()));
        assert_eq!(
            parse("choose session-4 isocosm.generator/v1 next scene"),
            Command::Choose {
                seed: "session-4".to_owned(),
                domain: "isocosm.generator/v1".to_owned(),
                prompt: "next scene".to_owned(),
            }
        );
        assert_eq!(
            parse("find rusty sword"),
            Command::Find("rusty sword".to_owned())
        );
        assert_eq!(parse("roll 2d6+3"), Command::Roll("2d6+3".to_owned()));
        assert_eq!(parse("time 5"), Command::Time(5));
    }

    #[test]
    fn a_leading_angle_and_case_and_padding_are_tolerated() {
        assert_eq!(parse(">SPAWN Goblin"), Command::Spawn("Goblin".to_owned()));
        assert_eq!(parse("   >  gen   npc  "), Command::Gen("npc".to_owned()));
        assert_eq!(
            parse("find LongSword"),
            Command::Find("LongSword".to_owned())
        );
    }

    #[test]
    fn short_aliases_work() {
        assert_eq!(parse("s goblin"), Command::Spawn("goblin".to_owned()));
        assert_eq!(parse("g npc"), Command::Gen("npc".to_owned()));
        assert_eq!(parse("r 1d20"), Command::Roll("1d20".to_owned()));
        assert_eq!(parse("t 3"), Command::Time(3));
    }

    #[test]
    fn empty_is_help_and_unknown_verbs_are_named() {
        assert_eq!(parse(""), Command::Help);
        assert_eq!(parse(">"), Command::Help);
        assert_eq!(parse("help"), Command::Help);
        assert_eq!(
            parse("teleport everyone"),
            Command::Unknown("teleport".to_owned())
        );
    }

    #[test]
    fn a_non_numeric_time_is_a_mistake_not_zero() {
        assert_eq!(parse("time soon"), Command::Unknown("time soon".to_owned()));
        assert_eq!(
            parse("time"),
            Command::Unknown("time (needs a number)".to_owned())
        );
        assert_eq!(
            parse("choose seed domain"),
            Command::Unknown("choose (needs seed, domain, and prompt)".to_owned())
        );
    }

    #[test]
    fn a_verb_with_no_argument_carries_an_empty_string() {
        assert_eq!(parse("spawn"), Command::Spawn(String::new()));
        assert_eq!(parse("find"), Command::Find(String::new()));
    }
}

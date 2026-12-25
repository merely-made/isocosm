use cosmograph::Session;
use isocosm_core::MapDocument;

fn authored(session: &Session, id: u64) -> Option<String> {
    let body = session.sim.state().population.get(id)?;
    let name = body.authored.as_ref()?.name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

pub fn character_name(session: &Session, id: u64) -> String {
    authored(session, id).unwrap_or_else(|| "Unnamed character".into())
}

pub fn named(text: &str, session: &Session) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("haracter ") {
        let after = &rest[at + "haracter ".len()..];
        let digits = after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len());
        let name = after[..digits].parse().ok().and_then(|id| authored(session, id));
        let starts = rest[..at].ends_with(['C', 'c']);
        match name {
            Some(name) if starts => {
                out.push_str(&rest[..at - 1]);
                out.push_str(&name);
                rest = &after[digits..];
            },
            _ => {
                out.push_str(&rest[..at + "haracter ".len()]);
                rest = after;
            },
        }
    }
    out.push_str(rest);
    out
}

pub(super) fn roller(by: &str, session: &Session) -> String {
    let (first, rest) = by.split_once(' ').unwrap_or((by, ""));
    match first.parse().ok().and_then(|id| authored(session, id)) {
        Some(name) if rest.is_empty() => name,
        Some(name) => format!("{name} {rest}"),
        None => by.to_owned(),
    }
}

pub(super) fn name_sheets(map: &mut MapDocument, session: &Session) {
    for (id, sheet) in &mut map.sheets {
        if let Some(name) = authored(session, u64::from(id.0)) {
            sheet.set_text("name", name);
        }
    }
}

//! Explicit, local commands. No shell command execution or network fallback.
use super::{Found, Target, score};
use crate::panels::PanelId;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Panel(PanelId),
    CopyNumber(String),
}

const PANELS: &[PanelId] = &[
    PanelId::Notes, PanelId::Calendar, PanelId::Clipboard, PanelId::Widgets,
    PanelId::TaskMgr, PanelId::Controls, PanelId::Music, PanelId::Ai,
    PanelId::Shelf, PanelId::Tools, PanelId::ScreenTime, PanelId::Notifications,
    PanelId::Wallpapers,
];

/// Two finite operands, one operator, no evaluation of arbitrary code.
/// Spaces are required: calc 125 * 36.
fn calculate(s: &str) -> Option<String> {
    let mut parts = s.split_whitespace();
    let a: f64 = parts.next()?.parse().ok()?;
    let op = parts.next()?;
    let b: f64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !a.is_finite() || !b.is_finite() { return None; }
    let n = match op {
        "+" => a + b, "-" => a - b, "*" => a * b,
        "/" if b != 0.0 => a / b, _ => return None,
    };
    n.is_finite().then(|| n.to_string())
}

pub fn find(query: &str) -> Vec<Found> {
    let q = query.trim();
    if let Some(expr) = q.strip_prefix("calc ") {
        return calculate(expr).map(|n| vec![Found {
            name: n.clone(), detail: "Enter: copy result".into(),
            target: Target::Command(Command::CopyNumber(n)),
        }]).unwrap_or_default();
    }
    let mut found: Vec<(u32, Found)> = PANELS.iter().filter_map(|&id| {
        let name = id.title();
        let alias = id.config_name();
        let s = if q.is_empty() { 0 } else {
            score(alias, q).into_iter().chain(score(name, q)).min()?
        };
        Some((s, Found { name: name.into(), detail: format!("> {alias}"),
            target: Target::Command(Command::Panel(id)) }))
    }).collect();
    found.sort_by_key(|(s, _)| *s);
    found.into_iter().map(|(_, f)| f).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_commands_rank_and_never_search_web() {
        assert_eq!(find("notes")[0].target, Target::Command(Command::Panel(PanelId::Notes)));
        assert_eq!(find("").len(), PANELS.len());
        assert!(find("unknown-xyz").is_empty());
    }
    #[test]
    fn calculator_is_bounded_to_two_operands() {
        assert_eq!(calculate("125 * 36").as_deref(), Some("4500"));
        assert_eq!(calculate("-2 + 3").as_deref(), Some("1"));
        for s in ["1 / 0", "NaN + 2", "1 + 2 + 3", "cmd.exe", "1e308 * 1e308"] {
            assert!(calculate(s).is_none());
        }
    }
    #[test]
    fn prefix_routes_to_commands_only() {
        assert!(super::super::rank(&[], &[], "> unknown-xyz").is_empty());
        assert!(super::super::rank(&[], &[], "> ").iter().all(|f| matches!(f.target, Target::Command(_))));
    }
}

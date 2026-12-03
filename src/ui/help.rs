//! The key reference overlay.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Padding, Paragraph};

use super::{centered, overlay_block};
use crate::theme;

const KEYS: &[(&str, &str)] = &[
    ("j / k / ↑ ↓", "move in the focused pane"),
    ("J / K", "next / previous recipe"),
    ("h / l / ← →", "collapse / expand a module"),
    ("Enter, Space", "run recipe, toggle module, follow alias"),
    ("r", "run the selected recipe"),
    ("s", "submit to Slurm (sbatch)"),
    ("←→ ^u", "in the form: move the caret, clear a field"),
    ("^o", "in a form: pick a path in the directory explorer"),
    ("^p", "in the form: one row per parameter for args"),
    (
        "F6 / F7",
        "in the form: recall settings, wait on queued jobs",
    ),
    ("F8", "in a chain link's form: same settings for the rest"),
    ("F9", "in the form: presets, and infer them from Slurm"),
    (
        "space / a / n / f",
        "in the chain chooser: toggle, all, none, form",
    ),
    ("S", "browse Slurm jobs, their usage and logs"),
    ("v / f", "in that view: hide the log, filter by state"),
    ("s / x / X", "in that view: rerun, kill, or kill and rerun"),
    ("H", "past submissions, to reuse settings"),
    ("a", "fill in arguments, then run"),
    ("V", "override variables, pick a path"),
    ("n", "dry run (just --dry-run)"),
    ("/", "fuzzy search recipes and docs"),
    ("Tab / Shift-Tab", "cycle pane focus"),
    ("g / G", "top / bottom"),
    ("Ctrl-d / Ctrl-u", "half page down / up"),
    ("PgDn / PgUp", "page down / up"),
    ("e / c", "expand all / collapse all modules"),
    ("p", "show or hide private recipes"),
    ("m", "fold the [group(...)] layer in or out"),
    ("v", "toggle doc/code split direction"),
    ("w", "wrap long source lines"),
    ("f", "zoom the focused pane"),
    ("y", "copy recipe source (OSC 52)"),
    ("i", "edit the recipe in place (^s save, Esc cancel)"),
    ("o", "open the justfile in $EDITOR"),
    ("R", "reload the justfile"),
    ("?", "this help"),
    ("q / Esc", "clear search, then quit"),
    ("Ctrl-c", "quit immediately"),
];

pub fn draw(frame: &mut Frame, area: Rect) {
    let lines: Vec<Line> = KEYS
        .iter()
        .map(|(key, label)| {
            Line::from(vec![
                Span::styled(
                    format!("{key:>16}  "),
                    Style::default()
                        .fg(theme::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(*label, theme::value()),
            ])
        })
        .collect();

    let popup = centered(area, 60, KEYS.len() as u16 + 2);
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines).block(
            overlay_block(" Keys ", " any key closes ", theme::ACCENT)
                .padding(Padding::horizontal(1)),
        ),
        popup,
    );
}

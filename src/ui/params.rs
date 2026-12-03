//! The run-with-arguments form: one row per recipe parameter. The row
//! renderer is shared with the Slurm submit form.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};

use super::{centered, overlay_block, pad, truncate};
use crate::app::App;
use crate::params::{ParamForm, quote};
use crate::theme;

const WIDTH: u16 = 78;

/// Columns a value gets before it scrolls under the caret.
const VALUE: usize = 22;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let Some(form) = app.params.as_ref() else {
        return;
    };
    let into_form = app.params_into_form.then_some(app.form.as_ref()).flatten();
    let target = match into_form {
        Some(submit) => submit.namepath.clone(),
        None => app.run_target().unwrap_or_default(),
    };

    let width = WIDTH.min(area.width.saturating_sub(2));
    let inner = width.saturating_sub(4) as usize;

    // More parameters than fit: show a window of them that keeps the
    // cursor in it, and say how many are above and below.
    let tail = 2 + usize::from(form.args().is_err());
    let room = (area.height as usize).saturating_sub(tail + 4).max(3);
    let first = match form.len() > room {
        true => (form.cursor + 1)
            .saturating_sub(room - 1)
            .min(form.len() - room),
        false => 0,
    };
    let shown = form.len().min(room);
    let mut lines: Vec<Line> = (first..first + shown)
        .map(|index| row(form, index, index == form.cursor, inner, None))
        .collect();
    let blank = match (first, form.len() - first - shown) {
        (0, 0) => Line::default(),
        (above, below) => Line::from(Span::styled(
            format!("   {above} above · {below} below"),
            theme::label(),
        )),
    };
    lines.push(blank);
    lines.push(preview(&target, form, inner));
    if let Err(message) = form.args() {
        lines.push(problem(&message));
    }

    let (title, footer) = match (into_form.is_some(), app.params_dry) {
        (true, _) => (
            format!(" Arguments of {target} for Slurm "),
            " ↑↓ field · ←→ caret · ^u clear · ^o pick path · ⏎ into args · esc back ",
        ),
        (false, true) => (
            format!(" Dry run {target} "),
            " ↑↓ field · ←→ caret · ^u clear · ^o pick path · ⏎ run · esc cancel ",
        ),
        (false, false) => (
            format!(" Run {target} "),
            " ↑↓ field · ←→ caret · ^u clear · ^o pick path · ⏎ run · esc cancel ",
        ),
    };
    let popup = centered(area, width, lines.len() as u16 + 2);
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines).block(overlay_block(&title, footer, theme::MODULE)),
        popup,
    );
}

/// One parameter: sigil and name, the typed value, and what an empty
/// value means. `origin` is shown on the selected row when given.
pub fn row(
    form: &ParamForm,
    index: usize,
    selected: bool,
    width: usize,
    origin: Option<&str>,
) -> Line<'static> {
    let param = &form.params[index];
    let value = &form.values[index];
    let name_width = form
        .params
        .iter()
        .map(|p| p.name.chars().count() + p.sigil().chars().count())
        .max()
        .unwrap_or(0)
        .clamp(9, 18);
    let mut spans = vec![
        Span::styled(
            if selected { " ▸ " } else { "   " },
            Style::default().fg(theme::ACCENT),
        ),
        Span::styled(
            format!(
                "{:<name_width$} ",
                format!("{}{}", param.sigil(), param.name)
            ),
            Style::default().fg(theme::VARIABLE),
        ),
    ];
    // The free row has no hints to make room for, so it takes the line.
    let column = match form.free {
        true => width.saturating_sub(name_width + 5).max(VALUE),
        false => VALUE,
    };
    let caret = selected.then_some(form.caret);
    spans.extend(super::caret_spans(value, caret, column));
    spans.push(Span::raw(" "));

    if selected && let Some(origin) = origin {
        spans.push(Span::styled(
            format!("{origin}  "),
            Style::default().fg(theme::MATCH),
        ));
    }

    let used: usize = spans.iter().map(|s| s.content.chars().count()).sum();
    spans.push(Span::styled(
        truncate(&param.hint(), width.saturating_sub(used)),
        theme::label(),
    ));
    pad(&mut spans, width);

    let line = Line::from(spans);
    match selected {
        true => line.style(Style::default().bg(theme::SELECTION_BG)),
        false => line,
    }
}

/// `$ just target arg…`, as it will be run.
fn preview(target: &str, form: &ParamForm, width: usize) -> Line<'static> {
    let mut command = format!("just {target}");
    for arg in form.args_lenient() {
        command.push(' ');
        command.push_str(&quote(&arg));
    }
    Line::from(vec![
        Span::styled("   $ ", theme::label()),
        Span::styled(
            truncate(&command, width.saturating_sub(5)),
            Style::default().fg(theme::FG),
        ),
    ])
}

/// A validation message, in the same style as the submit form's warnings.
pub fn problem(message: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("   ! {message}"),
        Style::default()
            .fg(theme::INTERP)
            .add_modifier(Modifier::BOLD),
    ))
}

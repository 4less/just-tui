//! A recipe's parameters as a form: one row per parameter, and the
//! argument list the filled-in rows turn into. Shared by the run-with-
//! arguments overlay and the Slurm submit form.

use std::path::{Component, Path, PathBuf};

use crate::input::{KeyCode, KeyEvent, KeyModifiers};
use crate::model::{Parameter, Recipe};
use crate::textedit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    Single,
    /// `*name`: zero or more values.
    Star,
    /// `+name`: one or more values.
    Plus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub kind: ParamKind,
    /// The default as plain text, when it is a string literal. Expression
    /// defaults cannot be reproduced here, so they stay `None`.
    pub default: Option<String>,
    /// The default as written in the justfile, for display.
    pub default_text: Option<String>,
    /// The body strips a `NAME=` prefix off the value
    /// (`trim_start_match(NAME, "NAME=")`), so it is passed as `NAME=value`:
    /// readable on the command line, and found again by name when the
    /// parameters are reordered.
    pub labelled: bool,
    /// A default that is a variable of the recipe's module, by name: its
    /// value is looked up once the form knows the module.
    pub variable: Option<String>,
}

impl Param {
    fn from(parameter: &Parameter) -> Self {
        let kind = match parameter.kind.as_str() {
            "star" => ParamKind::Star,
            "plus" => ParamKind::Plus,
            _ => ParamKind::Single,
        };
        Self {
            name: parameter.name.clone(),
            kind,
            default: parameter
                .default
                .as_ref()
                .and_then(|d| d.as_str().map(str::to_owned)),
            default_text: parameter.default_text(),
            labelled: false,
            variable: match parameter.default.as_ref() {
                Some(serde_json::Value::Array(parts))
                    if parts.len() == 2 && parts[0] == "variable" =>
                {
                    parts[1].as_str().map(str::to_owned)
                }
                _ => None,
            },
        }
    }

    /// `NAME=`, the prefix a labelled value is passed with.
    fn label(&self) -> String {
        format!("{}=", self.name)
    }

    pub fn sigil(&self) -> &'static str {
        match self.kind {
            ParamKind::Single => "",
            ParamKind::Star => "*",
            ParamKind::Plus => "+",
        }
    }

    pub fn is_variadic(&self) -> bool {
        self.kind != ParamKind::Single
    }

    /// What an empty row means, shown beside it.
    pub fn hint(&self) -> String {
        let mut parts = Vec::new();
        match &self.default_text {
            Some(default) => parts.push(format!("default {default}")),
            None if self.kind == ParamKind::Star => parts.push("optional".to_owned()),
            None => parts.push("required".to_owned()),
        }
        match self.kind {
            ParamKind::Single => {}
            ParamKind::Star => parts.push("zero or more, space-separated".to_owned()),
            ParamKind::Plus => parts.push("one or more, space-separated".to_owned()),
        }
        parts.join(" · ")
    }
}

/// The values typed for one recipe's parameters, and which row the cursor
/// is on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParamForm {
    pub params: Vec<Param>,
    pub values: Vec<String>,
    pub cursor: usize,
    /// Where the caret sits in the current row, in characters.
    pub caret: usize,
    /// The single free row of [`Self::free_text`], not declared parameters.
    pub free: bool,
}

impl ParamForm {
    pub fn from_recipe(recipe: &Recipe) -> Self {
        let body = serde_json::to_string(&recipe.body).unwrap_or_default();
        let params: Vec<Param> = recipe
            .parameters
            .iter()
            .map(|parameter| {
                let mut param = Param::from(parameter);
                let strip = serde_json::json!([
                    "call",
                    "trim_start_match",
                    ["variable", param.name],
                    param.label()
                ]);
                param.labelled =
                    param.kind == ParamKind::Single && body.contains(&strip.to_string());
                param
            })
            .collect();
        Self {
            values: vec![String::new(); params.len()],
            params,
            cursor: 0,
            caret: 0,
            free: false,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.params.is_empty()
    }

    pub fn len(&self) -> usize {
        self.params.len()
    }

    /// Fill the rows from a positional argument list, the way `just` would
    /// assign them: one per parameter, the rest into a trailing variadic.
    pub fn prefill(&mut self, args: &[String]) {
        for value in &mut self.values {
            value.clear();
        }
        // `NAME=value` goes to the labelled row of that name, wherever it
        // stood; everything else fills the remaining rows in order.
        let mut filled = vec![false; self.params.len()];
        let mut rest = Vec::new();
        for arg in args {
            let row = self
                .params
                .iter()
                .position(|param| param.labelled && arg.starts_with(&param.label()));
            match row {
                Some(row) if !filled[row] => {
                    self.values[row] = arg[self.params[row].label().len()..].to_owned();
                    filled[row] = true;
                }
                _ => rest.push(arg),
            }
        }
        let mut rest = rest.into_iter();
        for (index, param) in self.params.iter().enumerate() {
            if filled[index] {
                continue;
            }
            if param.is_variadic() {
                self.values[index] = rest.map(|s| quote(s)).collect::<Vec<_>>().join(" ");
                break;
            }
            if let Some(arg) = rest.next() {
                self.values[index] = arg.clone();
            }
        }
        self.caret_end();
    }

    /// [`Self::prefill`] from a shell-style line such as a config's `args`.
    pub fn prefill_line(&mut self, line: &str) {
        self.prefill(&split_words(line));
    }

    /// Where the explorer opens for the current row: on the file its value
    /// names (the last word, in a variadic row), in that file's directory;
    /// else the nearest directory above it that exists; else `base`.
    pub fn path_start(&self, base: &Path) -> (PathBuf, Option<PathBuf>) {
        let value = self.values.get(self.cursor).map_or("", |v| v.trim());
        let word = match self.params.get(self.cursor).is_some_and(Param::is_variadic) {
            true => split_words(value).pop().unwrap_or_default(),
            false => value.to_owned(),
        };
        if word.is_empty() {
            return (base.to_path_buf(), None);
        }
        let path = lexical(&base.join(word));
        if crate::world::is_dir(&path) {
            return (path, None);
        }
        if crate::world::exists(&path)
            && let Some(dir) = path.parent()
        {
            return (dir.to_path_buf(), Some(path));
        }
        let mut current = path.parent();
        while let Some(dir) = current {
            if crate::world::is_dir(dir) {
                return (dir.to_path_buf(), None);
            }
            current = dir.parent();
        }
        (base.to_path_buf(), None)
    }

    /// Put a picked path into `row`, relative to `base` when it lies under
    /// it. It replaces a single value, and is added as one more word to a
    /// variadic row.
    pub fn set_path(&mut self, row: usize, path: &Path, base: &Path) {
        let path = lexical(path);
        let shown = match path.strip_prefix(lexical(base)) {
            Ok(rel) if rel.as_os_str().is_empty() => ".".to_owned(),
            Ok(rel) => rel.display().to_string(),
            Err(_) => path.display().to_string(),
        };
        let variadic = self.params.get(row).is_some_and(Param::is_variadic);
        if let Some(value) = self.values.get_mut(row) {
            *value = match variadic {
                true if !value.trim().is_empty() => {
                    format!("{} {}", value.trim_end(), quote(&shown))
                }
                true => quote(&shown),
                false => shown,
            };
            self.cursor = row;
            self.caret_end();
        }
    }

    /// Move between rows; the caret lands at the end of the new one.
    pub fn move_cursor(&mut self, delta: isize) {
        let count = self.params.len() as isize;
        if count > 0 {
            self.cursor = (self.cursor as isize + delta).rem_euclid(count) as usize;
        }
        self.caret_end();
    }

    fn caret_end(&mut self) {
        self.caret = self
            .values
            .get(self.cursor)
            .map_or(0, |v| textedit::width(v));
    }

    /// An editing key for the current row: see [`textedit::handle`].
    pub fn edit(&mut self, key: KeyEvent) -> bool {
        match self.values.get_mut(self.cursor) {
            Some(value) => textedit::handle(value, &mut self.caret, key),
            None => false,
        }
    }

    pub fn push_char(&mut self, c: char) {
        self.edit(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }

    pub fn pop_char(&mut self) {
        self.edit(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    }

    pub fn clear(&mut self) {
        self.edit(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    }

    /// The positional arguments to pass after the recipe name. Empty rows
    /// fall back to their default; a required one left empty is an error.
    pub fn args(&self) -> Result<Vec<String>, String> {
        self.collect(true)
    }

    /// Like [`Self::args`], but skips what cannot be resolved instead of
    /// failing, for previews while the form is still being filled in.
    pub fn args_lenient(&self) -> Vec<String> {
        self.collect(false).unwrap_or_default()
    }

    /// The arguments as one shell line, for `sbatch --wrap`.
    pub fn shell_line(&self) -> String {
        self.args_lenient()
            .iter()
            .map(|a| quote(a))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn collect(&self, strict: bool) -> Result<Vec<String>, String> {
        let last_filled = self.values.iter().rposition(|v| !v.trim().is_empty());
        let mut out = Vec::new();

        for (index, (param, value)) in self.params.iter().zip(&self.values).enumerate() {
            let value = value.trim();
            if param.is_variadic() {
                let words = split_words(value);
                if words.is_empty() && param.kind == ParamKind::Plus && param.default.is_none() {
                    if strict {
                        return Err(format!("{} needs at least one value", param.name));
                    }
                    continue;
                }
                out.extend(words);
                continue;
            }
            if !value.is_empty() {
                out.push(match param.labelled {
                    true => format!("{}{value}", param.label()),
                    false => value.to_owned(),
                });
                continue;
            }
            // Empty: just applies the default itself, unless a later row is
            // filled, in which case this position has to be occupied.
            let needed = last_filled.is_some_and(|last| index < last);
            match (&param.default, &param.default_text) {
                (Some(default), _) if needed => out.push(match param.labelled {
                    true => format!("{}{default}", param.label()),
                    false => default.clone(),
                }),
                (Some(_), _) => {}
                (None, Some(_)) if needed && strict => {
                    return Err(format!(
                        "{} must be given: its default is an expression",
                        param.name
                    ));
                }
                (None, Some(_)) => {}
                (None, None) if strict => return Err(format!("{} is required", param.name)),
                (None, None) => {}
            }
        }
        Ok(out)
    }
}

/// Split a line into words the way a POSIX shell would: whitespace
/// separates, single and double quotes group, backslash escapes.
pub fn split_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                for c in chars.by_ref() {
                    if c == '\'' {
                        break;
                    }
                    word.push(c);
                }
            }
            '"' => {
                in_word = true;
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some(escaped @ ('"' | '\\' | '$' | '`')) => word.push(escaped),
                            Some(other) => {
                                word.push('\\');
                                word.push(other);
                            }
                            None => word.push('\\'),
                        },
                        other => word.push(other),
                    }
                }
            }
            '\\' => {
                in_word = true;
                if let Some(next) = chars.next() {
                    word.push(next);
                }
            }
            c if c.is_whitespace() => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            other => {
                in_word = true;
                word.push(other);
            }
        }
    }
    if in_word {
        words.push(word);
    }
    words
}

/// Quote a word so a shell reads it back as one argument.
/// `path` with `.` and `..` worked out by hand, without asking the disk, so
/// two spellings of one place compare equal.
pub fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir
                if matches!(out.components().next_back(), Some(Component::Normal(_))) =>
            {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

pub fn quote(word: &str) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || "_-+=:,./@%".contains(c);
    if !word.is_empty() && word.chars().all(safe) {
        return word.to_owned();
    }
    format!("'{}'", word.replace('\'', "'\\''"))
}

pub const RUN_ARGS_NAME: &str = ".just-tui-run-args";

/// What each recipe's rows held the last time it was run with arguments, so
/// the form opens the way it was left. Kept beside the root justfile, like
/// the Slurm state file, as one JSON object of recipe → row values.
#[derive(Debug, Default)]
pub struct RunArgs {
    path: std::path::PathBuf,
    values: std::collections::BTreeMap<String, Kept>,
}

/// One recipe's rows. Older files kept the values alone, in order; they
/// are now kept with the parameter names, so a reordered signature still
/// gets each value in its own row.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
enum Kept {
    Named {
        names: Vec<String>,
        rows: Vec<String>,
    },
    Rows(Vec<String>),
}

impl RunArgs {
    pub fn load(base: &std::path::Path) -> Self {
        let path = base.join(RUN_ARGS_NAME);
        let values = crate::world::read(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self { path, values }
    }

    /// The rows as they were left, and the parameters they were for when
    /// that is known, or nothing for a recipe never run here.
    pub fn get(&self, key: &str) -> Option<(Option<&[String]>, &[String])> {
        self.values.get(key).map(|kept| match kept {
            Kept::Named { names, rows } => (Some(names.as_slice()), rows.as_slice()),
            Kept::Rows(rows) => (None, rows.as_slice()),
        })
    }

    pub fn remember(
        &mut self,
        key: &str,
        names: &[String],
        rows: &[String],
    ) -> std::io::Result<()> {
        self.values.insert(
            key.to_owned(),
            Kept::Named {
                names: names.to_vec(),
                rows: rows.to_vec(),
            },
        );
        let text = serde_json::to_string_pretty(&self.values).unwrap_or_default();
        crate::world::write(&self.path, &text)
    }
}

impl ParamForm {
    /// Give defaults that name a variable that variable's value, as
    /// `lookup` finds it, so the hint shows it and the form can pass it on
    /// when a later row is filled.
    pub fn resolve_variables(&mut self, lookup: impl Fn(&str) -> Option<String>) {
        for param in &mut self.params {
            let Some(name) = param.variable.as_deref() else {
                continue;
            };
            if let Some(value) = lookup(name) {
                param.default_text = Some(format!("{name} = {}", quote(&value)));
                param.default = Some(value);
            }
        }
    }

    /// The parameters' names, in order.
    pub fn names(&self) -> Vec<String> {
        self.params.iter().map(|param| param.name.clone()).collect()
    }

    /// Fill the rows with values kept from an earlier run: by name when
    /// the names were kept, else by position, and then only when the
    /// number of parameters has not changed since.
    pub fn restore(&mut self, names: Option<&[String]>, values: &[String]) {
        match names {
            Some(names) => {
                for (name, value) in names.iter().zip(values) {
                    if let Some(row) = self.params.iter().position(|p| &p.name == name) {
                        self.values[row] = value.clone();
                    }
                }
            }
            None if values.len() == self.values.len() => self.values = values.to_vec(),
            None => {}
        }
        self.caret_end();
    }

    /// One free row for a recipe that declares no parameters, so `a` can
    /// still pass whatever just should see after the recipe name.
    pub fn free_text() -> Self {
        Self {
            params: vec![Param {
                name: "args".to_owned(),
                kind: ParamKind::Star,
                default: None,
                default_text: None,
                labelled: false,
                variable: None,
            }],
            values: vec![String::new()],
            cursor: 0,
            caret: 0,
            free: true,
        }
    }
}

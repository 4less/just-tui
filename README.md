# just-tui

A terminal file explorer for [`just`](https://github.com/casey/just) recipes. Modules are
directories, recipes are files, and the right-hand split shows each recipe's documentation
above its real source.

```
 just  ~/git/4less/just-tui/justfile                             16 recipes  1 module  2 global  ? help
╭ Explorer (15) ────────────────╮╭ Documentation ──────────────────────────────────────────────────────╮
│▾ just-tui/                    ││ log n="15"                                                          │
││ ▸ demo/                      ││                                                                     │
││ • build  Build the debug bi… ││ Show a compact log of the last commits                              │
││ • check  Format, lint, and … ││                                                                     │
││ • clean  Remove build artef… ││ Parameters                                                          │
││ • default ★  Show every rec… ││   n  default "15"                                                   │
││ • fmt  Rewrite the source w… ││                                                                     │
││ • install  Install the bina… ││ Invoke                                                              │
││ • release  Build the optimi… │╰─────────────────────────────────────────────────────────────────────╯
││ • run  Launch the explorer … │╭ git.just:3 ─────────────────────────────────────────────────────────╮
││ • test  Run the test suite   ││  3 │ # Show a compact log of the last commits                       │
│⌂ ▸ docker/                    ││  4 │ log n="15":                                                    │
│⌂ ▾ git/                       ││  5 │     git log --oneline --graph --decorate -n {{n}}              │
││ • log ★  Show a compact log… ││                                                                     │
││ • st  Show what changed, st… ││                                                                     │
│                               ││                                                                     │
│                               ││                                                                     │
│                               ││                                                                     │
│                               ││                                                                     │
│                               ││                                                                     │
│                               ││                                                                     │
│                               ││                                                                     │
╰───────────────────────────────╯╰─────────────────────────────────────────────────────────────────────╯
 ↑↓ move →← open/close ⏎ run s slurm a args n dry-run / search ⇥ pane ? help
```

**Documentation:** <https://4less.github.io/just-tui/> · **Try it in your browser:**
<https://4less.github.io/just-tui/demo/>

## Install

```sh
cargo install just-tui      # the latest release, from crates.io
cargo install --path .      # or from a checkout, with whatever is on it
```

Requires `just` on `PATH` — just-tui reads `just --dump --dump-format json` and the
justfiles that dump points at.

## Use

```sh
just-tui                 # browse the justfile found from the current directory
just-tui ../other        # browse another project
just-tui -f build.just
just-tui --list          # plain listing, no TUI
just-tui --no-global     # project recipes only, without just's global justfile
```

### Arguments

`Enter` on a recipe with parameters opens a form in the middle of the screen, one row per
parameter, with each default shown beside its row. Leave a row empty to keep its default;
`Enter` runs, `Esc` cancels. What you typed is remembered per recipe in `.just-tui-run-args`,
so the form opens the way you left it. `a` opens the form for any recipe — one without
parameters gets a single free row for whatever should follow its name. Each row has a
caret: `←` `→` move it (`Ctrl-←` `Ctrl-→` by word, `Home` `End` to the ends), typing goes in
where it is, `Backspace` and `Del` delete around it, `Ctrl-w` takes a word and `Ctrl-u` the
row. A long value scrolls to keep the caret in view. Typing a variable's value (`V`, then
`e`) works the same way.

A default that names a variable shows its value (`default vcf = data/host_vcf`), and fills in
for a row left empty before a filled one. Rows are remembered by parameter name, so
reordering a recipe's parameters keeps each value in its row. A parameter whose body strips
its own name (`trim_start_match(VCF, "VCF=")`) is passed as `VCF=value`, which the Slurm
form's `args` keeps too and reads back by name.

`Ctrl-o` on a row picks a path in the directory explorer instead of typing it. The explorer
starts on the file the row names, read from the directory the recipe runs in (its module's
directory, or its `working-directory`), and the chosen path is written relative to that
directory — or in full, if it lies outside. In the free row, and in a `*`/`+` parameter, each
pick is added as one more word.

### Variables

`V` lists the variables of the module the selection is in. `Enter` on one opens a
full-screen directory explorer at the path it currently names — the nearest directory that
exists, relative values taken from where the module's recipes run. Walk with `⏎`/`→` and
`←`, press `space` to choose what is highlighted or `c` for the directory you are in; `.`
shows hidden entries, `~` goes home. In the list, `e` types a value instead and `d` drops an
override.

The justfile is never touched. A chosen value is an override that just-tui remembers per
project in `.just-tui-overrides` and passes to `just` on every run and submission, exactly as
you would type it: `just --set sub::out /scratch/run1 sub::align`. The documentation pane
shows which variables are overridden.

If you use [qwe](https://github.com/olafurw/qwe) for directory bookmarks, the explorer shows
them in a column of their own (`⇥` switches to it), read from `~/.qwe.data`.

## Global recipes

just-tui's global recipes are just's own: whatever `just --global-justfile` (`just -g`) sees,
usually `~/.config/just/justfile`. just-tui asks `just` for it, shows it as one more root
marked `⌂` below the project, and runs a recipe from it as `just --global-justfile <recipe>`
from the directory you started in — exactly what typing `just -g <recipe>` there would do.
Anything you can see under `⌂` you can also run from a shell, and the other way round.

Libraries are modules of that justfile. Mark their recipes `[no-cd]`, or `just` runs them in
`~/.config/just` rather than in the repository you are standing in:

```just
# ~/.config/just/justfile
mod git                       # ~/.config/just/git.just

# ~/.config/just/git.just
[no-cd]
log:
    git log --oneline -20
```

```
│▾ just-tui/                    ← the project, open by default
││ • build  Build the debug binary
│⌂ ▾ global/                    ← ~/.config/just/justfile
││ ▾ git/                       ← mod git
││ │ • log  Show a compact log   ← just -g git::log
```

`just-tui --list` prints them as `~ git::log`, the path `just -g` takes. Searching matches the
root's name too, so `/global` narrows to the global recipes. The global root starts collapsed,
and just-tui still opens if there is no justfile here at all — you get the global root alone.

**What just-tui remembers about them lives in `~/.just-tui`**, not in the directory you ran
them from: the last Slurm settings, the last run arguments, the submission history, and the
job logs. A global recipe run in twenty directories leaves no files behind in any of them,
and opens with the same remembered settings in each. Hand-written
`.just-tui-cluster-config` files still apply as usual, so a project's `account` or
`partition` reaches a global recipe run inside it.

## Keys

| Key | Action |
| --- | --- |
| `j` `k` `↑` `↓` | move in the focused pane |
| `J` `K` | next / previous recipe, skipping modules |
| `h` `l` `←` `→` | collapse / expand a module |
| `Enter` `Space` | run a recipe (asking for its arguments first, if it has any), toggle a module, follow an alias |
| `r` | run the selected recipe |
| `a` | fill in its arguments, then run — the form remembers them |
| `V` | override the module's variables, picking paths in a directory explorer |
| `n` | dry run (`just --dry-run`) |
| `/` | fuzzy search names, literal search in docs |
| `Tab` `Shift-Tab` | cycle pane focus |
| `g` `G` `PgUp` `PgDn` `Ctrl-u` `Ctrl-d` | scroll |
| `e` `c` | expand / collapse every module |
| `p` | show or hide private recipes |
| `m` | fold the `[group(…)]` layer in or out |
| `v` | doc above code, or beside it |
| `w` | wrap long source lines |
| `f` | zoom the focused pane |
| `s` | submit the recipe to Slurm |
| `S` | browse Slurm jobs and read their logs |
| `H` | past submissions, to load old settings back |
| `y` | copy the recipe source (OSC 52, works over ssh) |
| `i` | edit the recipe right in the source pane: `Ctrl-s` saves, `Esc` cancels |
| `o` | open the justfile at that line in `$EDITOR` (nano when it is not set) |
| `R` | reload |
| `?` | help |
| `q` | clear the search, then quit |

Running a recipe leaves the TUI, streams the output to the normal terminal, and returns on
any key — so interactive recipes keep working.

## Submitting to Slurm

`s` opens a submit form for the selected recipe. It submits the *recipe*, not a generated
script:

```
sbatch --chdir=<justfile dir> --job-name=… --output=… <your flags> --wrap "just demo::greet"
```

### Job names

The name is built from the recipe **and its arguments**, so two runs of one recipe stay
apart in `squeue` and in `logs/`:

| recipe | args | job name | log file |
| --- | --- | --- | --- |
| `build` | | `build` | `logs/build-%j.out` |
| `demo::greet` | `name=ada` | `demo-greet-name-ada` | `logs/demo/greet-name-ada-%j.out` |

The `name` field at the top of the form overrides that. Leave it empty and the name is
generated; type one and it is used verbatim (tidied into `a-safe-file-name`), for the job
and for its log.

Nothing is inferred from the justfile. Fields start empty unless a config file or a previous
run filled them in.

**Partitions, accounts and QoS are auto-detected.** On opening the form, just-tui reads
`scontrol show partition`, `sinfo` and `sacctmgr`, so `←`/`→` on those fields cycles through
what the cluster actually offers, with each partition's limits shown beside it
(`24 cpu/node · 89.8G /node · max 02:00:00`). Requests that exceed the selected partition are
flagged before you submit. Detection is skipped silently on a machine without Slurm — the
fields stay free text.

### One recipe over many inputs

`each` expands a recipe into one Slurm array task per input:

```ini
[level3::run::s01_msa]
each = data/level3/*.fna     # a glob…
args = {}                    # …and where each match lands

[level3::run::s02_refilter]
each = @arms.txt             # …or one line of arguments per row…

[level3::run::s03_peel]
each = tgt, cong, focal      # …or an inline list
```

`{}` works like `xargs -I{}`. Without it the value is appended, which is how `just` takes a
positional parameter. With `@file`, blank lines and `#` comments are skipped, so a run list
can be kept under version control and commented. A value containing a comma is an inline
list: the pieces are trimmed, taken literally and in the order written, so they need not
name files that exist.

On submit the expansion is written to a **manifest** beside the logs — one line of arguments
per task — and a single array is submitted that reads it:

```
logs/level3/run/s01_msa-245df667.args     ← the manifest
  data/level3/focal_target.fna              task 0
  data/level3/nonfocal_cong.fna             task 1
  …

sbatch --array=0-36 --wrap 'just level3::run::s01_msa $(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" logs/…/s01_msa-245df667.args)'
```

The form says what it will do before you commit to it — `expands 37 jobs · first:
data/level3/focal_target.fna` — and names the manifest it would write.

The manifest is named after **its own contents**, so resubmitting an unchanged expansion
writes the same file, and a changed one gets a new name rather than overwriting a manifest
an array is still reading its way through. Task order is sorted, so a task number means the
same thing every time.

Each task writes `logs/…/<recipe>-%A_%a.out`, and the job browser lists tasks separately and
shows each one's own line of the manifest, so `23474919_7` reads
`level3::run::s01_msa data/level3/nonfocal_cong.fna` rather than the template. Set `array`
to `%4` alongside `each` to cap how many run at once; a range typed there is ignored, since
the expansion sets it.

#### `each` and `array`

Both make a job array, from opposite ends:

| | `array` | `each` |
| --- | --- | --- |
| you write | the range: `0-31%4` | the inputs: `data/*.fna` |
| the range comes from | you | the number of matches |
| the recipe | reads `$SLURM_ARRAY_TASK_ID` itself | takes ordinary arguments |
| a manifest is written | no | yes |

Use `array` alone when the recipe already knows how to index itself. Use `each` when it just
takes arguments. Set both and `each` wins the range, keeping only a `%n` throttle from
`array` — the form says so on the field, and warns if a range typed there is being dropped.

Two things to know: every task gets the **same** `--mem`, `--cpus` and `--time`, so this
suits work that is uniform across inputs; and rerunning a few failed tasks means resubmitting
the array with `--array=3,7,19` rather than pressing `s`.

### Dependencies as a chain of jobs

`just align` runs `align`'s dependencies first, in one process. Submitted as one job they
all share one allocation: a 4 GB fetch and a 256 GB alignment get the biggest request. So
`s` on a recipe with dependencies opens a **chooser** instead of the form, and submits one
job per recipe, ordered by Slurm:

```
╭ Submit align and what it runs with ────────────────────────────────────╮
│   [x]  1  fetch hg38    config       qib-compute · cpu 4 · mem 8G      │
│   [x]  2  sub::tree     last run     cpu 32 · mem 128G · time 96:00:00 │
│   [x]  3  sub::index    no settings  will ask                          │
│          ↳ after 2                                                     │
│ ▸ [x]  4  align         last run     cpu 64 · mem 64G                  │
│          ↳ after 1, 3                                                  │
│                                                                        │
│   4 of 4 jobs · 1 needs settings   unchecked = already done, not waited for │
╰ space toggle · a all · n none · f open form · ⏎ continue · esc ───────╯
```

The justfile is the only source: prior dependencies (`align: fetch index`) and subsequent
ones (`align: fetch && report`) are both in the chain, a recipe reached twice is one row, and
`(fetch "hg38")` puts `hg38` in that job's `args`. Rows are in submission order; the `↳ after`
line names which rows a job waits on.

A recipe named **`all`**, at the top or in any module, is the one exception to "only declared
edges": its prior dependencies run **in sequence**, each waiting on the one before it, as
`just all` runs them. A module cannot depend on a sibling module, so `all: setup::all qc::all`
in the root justfile is the only place to say that `qc` comes after `setup`; with the rule,
`qc::all` waits on `setup::all` while the recipes inside each module keep their own edges.
Unchecking a step of an `all` works as for any row: the next step simply stops waiting, it
does not wait on the step before instead.

**Unchecking** a row means "already done, do not run it": the jobs that waited on it simply
lose that wait. The chooser remembers what was unchecked, per recipe, in
`.just-tui-cluster-state` (`skip = …`), so the next `s` opens the way it was left. A
dependency new since then starts checked.

**Continuing** walks the checked rows that have **no settings** — nothing for partition,
cpus, mem or time from any config or previous run — and opens the ordinary form for each,
titled `step 3 of 4 · sub::index · waits on tree`, with `done:` and `next:` in the footer.
`Enter` accepts a row's values, `Esc` goes back to the chooser, and `F2`/`F3`/`F4` save
defaults as they always did, so a recipe filled in once is not asked about again. `f` opens
the form for any row, configured or not. Rows that already have settings are reviewed in the
chooser itself.

**Submitting** shows every `sbatch` line in order and takes a `y`:

```
sbatch … --wrap "just --no-deps fetch hg38"                                    → 23474901
sbatch … --wrap "just --no-deps sub::tree"                                     → 23474902
sbatch … --dependency=afterok:23474902 --kill-on-invalid-dep=yes \
       --wrap "just --no-deps sub::index"                                      → 23474903
sbatch … --dependency=afterok:23474901:23474903 --kill-on-invalid-dep=yes \
       --wrap "just --no-deps align"                                           → 23474904
```

Every job runs `just --no-deps`, or `align` would run `fetch` and `index` again inside its
own allocation. `afterok` releases a job only when everything it waits on exited 0, and
`--kill-on-invalid-dep=yes` cancels the rest of the chain when something upstream fails,
rather than leaving it pending as `DependencyNeverSatisfied` until someone notices. If an
`sbatch` fails part way, what is already queued stays queued and the error names it.

In the job browser a chained job shows `↳` before its name, a pending one says `waits on
tree`, and one whose upstream failed says `upstream failed`. `s` on any of them submits that
job alone, still with `--no-deps`. A row with `each` is one array job in the chain, and the
jobs after it wait for every task.

**Running locally** goes through the same chooser: `Enter`, `r`, `n` and `a` on a recipe with
dependencies open it titled `Run align and what it runs with`, and `Enter` there runs one
`just --no-deps` per checked row, in order, stopping at the first failure. A recipe without
dependencies runs at once, as it always did. What was unchecked is remembered for both.

### Waiting on jobs already queued

A chain orders the jobs of one submission. To start a job only once something **already on
the queue** has finished — last night's alignment, a colleague's download you are not part
of — press `F7` in the form. It lists your running and pending jobs; `space` ticks any
number of them, `Enter` keeps the ticks, `Esc` drops them:

```
╭ Wait for which jobs? ────────────────────────────────────────────────────╮
│ ▸ [x] 23474919  level3-run-s02_refilter   RUNNING   01:12:33  qib-compute│
│   [ ] 23474920  level3-run-s03_tree       PENDING   Dependency           │
│   [x] 23474901  fetch-hg38                RUNNING   00:04:12  qib-compute│
│                                                                          │
│   waits on 2 jobs   starts once each has finished ok; cancelled if one fails
╰ space toggle · a all · n none · r refresh · ⏎ done · esc back ───────────╯
```

The form then shows an `after` line and the command carries
`--dependency=afterok:23474919:23474901 --kill-on-invalid-dep=yes`, the same terms a chain
uses. Unlike a link of a chain the job keeps running its own `just` dependencies: the jobs
it waits on are not them. The not-yet-started remainder of an array is offered as the array
as a whole, so the job waits for every task. The ids are not a setting — they are recorded
in the history, but neither saved to a config nor carried into the next submission.

In a chain, `f` opens a row's form, and `F7` there makes that link wait on the picked jobs
as well as on the links before it.

### Logs

Always under `logs/` in the justfile's base directory, mirroring the module structure:

| recipe | log file |
| --- | --- |
| `build` | `logs/build-%j.out` |
| `demo::greet` | `logs/demo/greet-%j.out` |
| `level3::db::tree` | `logs/level3/db/tree-%j.out` |

Array jobs use `-%A_%a` instead of `-%j`. The directory is created before submitting.

## Groups

A recipe carrying `[group('x')]` is filed under a collapsible folder inside its module —
**next to** the modules, never instead of them, since that is what `just --list` does too:

```
│▾ project/                     ← the module
││ ▸ tools/                     ← a real `mod`, untouched
││ • default ★  Show every rec… ← ungrouped recipes stay put, above the folders
││ ▾ build  2 recipes           ← [group('build')]
││ │ • compile  Build the binary
││ │ • release  Optimised build
││ ▾ data  2 recipes            ← [group('data')]
││ │ • fetch  Download the inputs
││ │ • clean  Drop the cache
```

The layer only appears where it actually divides something: a module whose recipes fall into
two or more buckets (ungrouped counts as one). A module where everything shares a single
group, or none at all, is left exactly as it was.

Groups are display only — a namepath never contains one, so running, submitting and config
scopes are unaffected. `m` folds the layer away and back; groups expand, collapse, search and
navigate like any other folder.

## Looking at jobs

`S` opens the job browser: `squeue` for what is queued or running, `sacct` for what has
finished, merged into one list, newest first.

```
╭ Slurm jobs — 4 shown of 4 in the last 7 days ──────────────────────────────────────────╮
│ ▸ 4211       PENDING    greet-name-ada     0:00      Resources                         │
│   4210       RUNNING    nightly-run        00:12:33  qib-compute                       │
│   4190       FAILED     tree-force-1       00:00:35  exit 1                            │
│   4180       COMPLETED  build              00:03:50  ok                                │
│                                                                                        │
│   submitted 2026-09-08T22:00:00  ·  level3::db::tree force=1  ·  qib-compute · mem 128G │
│   $ sbatch --partition=qib-compute --mem=128G --wrap "just level3::db::tree force=1"    │
│╭ stderr — logs/level3/db/tree-force-1-4190.err ────────────────────────────────────────╮│
││ loading 4.2M rows                                                                     ││
││ slurmstepd: error: Exceeded job memory limit                                          ││
│╰───────────────────────────────────────────────────────────────────────────────────────╯│
╰ ↑↓ job · ⇥ stdout · ⏎ open log · u reuse settings · f all · d 7d · r reload · esc back ─╯
```

`f` opens a window of states — `RUNNING`, `PENDING`, `COMPLETED`, `FAILED`, `CANCELLED`,
`TIMEOUT`, `OUT_OF_MEMORY`, `NODE_FAIL`, plus anything else this cluster has reported — each
with how many jobs hold it. `space` turns one on or off and the list behind the window
follows at once, so there is nothing to apply; `a` goes back to showing everything. Choosing
none means all of them.

`v` hides the log pane, giving the whole window to the queue — and nothing is read while it
is hidden.

While the browser is open it **refreshes itself**: the clock on a running job ticks every
second, and every five seconds `squeue` and `sstat` are re-asked for states and usage. `p`
pauses that; `r` reloads everything including `sacct`.

A running job shows what it is **actually using** against what it reserved:

```
23474919  RUNNING   level3-run-s01_msa-nonfocal_tgt…  00:01:32   233G/1280G  18%   64c  93%
23474878  RUNNING   level3-run-s01_msa-nonfocal_cong…  06:39:02  1240G/1280G  97%   64c  98%
```

`MaxRSS` and `AveCPU` come from one `sstat` call for every running job at once, not one per
job. CPU % is CPU time consumed against CPU time reserved — `AveCPU / (elapsed × cpus)` —
so 100% means every allocated core was busy throughout.

Colours read as strain: memory is red near its limit, and **CPU is the other way round** —
red means allocated cores are idling, green means they are busy. Say the word if you want
CPU coloured like memory instead.

**Nothing that talks to Slurm runs on the drawing thread.** `squeue`, `sacct`, `sstat`,
`scontrol` and the cluster detection behind the submit form are all asked for on threads and
delivered through a channel the event loop drains before each frame. The browser opens on
`⠋ asking squeue and sacct…` rather than on a pause, the submit form opens on free text and
fills its pick lists in when the controller answers, and the five-second refresh never lands
in the middle of a keystroke.

Finding a log can mean waiting on `scontrol` and walking a large `logs/` tree, so it happens
on a background thread. The pane spins while it works and the list stays live — arrow keys,
filters and the clock all keep going. One loader runs at a time: holding a cursor key down
would otherwise put a thread and a directory walk behind every row it passed over. Whatever
ends up selected is read once the current one comes back, and answers for a job the cursor
has already left are dropped.

The bottom pane is the **tail of the selected job's log**, `stderr` first, with anything that
looks like an error picked out in red. The log file is found by asking `scontrol` while the
job is still known to the controller, and otherwise by looking for a file ending in `-<job id>`
under the job's working directory — so jobs submitted outside just-tui are readable too.

| in the browser | |
| --- | --- |
| `↑` `↓` | move between jobs |
| `Tab` | switch between `stderr` and `stdout` |
| `Enter` `o` | open the whole log in `$PAGER` |
| `u` | load the settings this job ran with back into the submit form |
| `v` | hide the log pane — the queue takes the whole window |
| `f` | filter window: pick which states to show |
| `d` | how far back to look: 1 / 7 / 30 / 90 days |
| `s` | submit the same job again (only once it has stopped) |
| `x` | kill the job (`scancel`), after confirming |
| `X` | kill it and submit the same job again |
| `p` | pause or resume the five-second refresh |
| `r` | reload · `y` copy the log path · `PgUp`/`PgDn`/`g`/`G` scroll |

### Killing and rerunning

Three keys, all reading the settings back from the history record, so a job that needs
another attempt does not have to be retyped:

| | |
| --- | --- |
| `s` | submit the same job again — for one that has **stopped**: completed, failed, cancelled, out of memory |
| `x` | cancel the job |
| `X` | cancel it **and** submit the same job again — for one still queued or running |

`s` is refused while a job is still on the queue, since two copies of it is almost never
what was meant; `X` is the key for that. Either way the job comes back with a new id and is
recorded as its own submission.

Both ask first and take nothing but `y`:

```
╭ Kill this job and run it again? ─────────────────────────────╮
│  scancel 23474919   level3-run-s02_refilter-tgt_filt_rank    │
│                                                              │
│  then submit the same job again:                             │
│  $ sbatch --partition=qib-compute --cpus-per-task=64 --mem…  │
╰ y do it · any other key leaves the job alone ────────────────╯
```

`s` and `X` need a history record, so they only offer themselves for jobs just-tui
submitted. `x` works on anything Slurm lets you cancel.

## Old settings: `.just-tui-cluster-history`

Every submission is appended to `.just-tui-cluster-history` beside the justfile — the job id,
the time, the exact `sbatch` line, and every field the form held. Unlike
`.just-tui-cluster-state`, which only keeps the *last* run of each recipe and is overridden by
any config file, this file forgets nothing.

- `H` lists every past submission; `Enter` loads one back into the submit form.
- `F6` in the form lists that recipe's past runs first — and since the title already names the
  recipe, those rows show the **arguments** instead, which is what tells two runs apart. Below
  them come your [presets](#presets-just-tuicluster-presets), then a `cluster` row per partition
  (its name, the time and memory Slurm gives a job there by default, a GPU where its nodes have
  them, and your default account), then what **other recipes** were submitted with *or only
  set to* — `not sent` in the id column — newest first and each allocation once. Taking any of
  these changes only the allocation: this recipe's arguments, task file and job name stay; a
  preset or a partition row sets only the fields it names.
- `u` in the job browser jumps from a job straight to the settings it ran with.

So a job that failed three weeks ago can be found, read, and resubmitted with one field
changed. The file is machine-written and gitignored; it is trimmed to the last 500 entries.

### Defaults: `.just-tui-cluster-config`

```ini
# defaults for every recipe in this scope
partition = qib-compute
time      = 48:00:00
cpus      = 32
mem       = 64G

[level3::db::tree]   # one recipe, by its full path
mem  = 128G
time = 96:00:00
```

Keys: `partition` (or `queue`), `account`, `qos`, `cpus`, `mem`, `time`, `nodes`, `gpus`
(or `gres`), `array`, `extra`, `args`, `each` (or `glob`, `inputs`). An empty or absent key means the flag is not passed.
The state file alone also carries `skip`, the chain rows left unchecked last time.

Precedence, weakest first — **the nearer config always wins**, and every config beats the
automatically recorded state:

0. the `[default]` preset, only when nothing below says anything for this recipe
1. what that recipe was last submitted with, or last set to in a form (`.just-tui-cluster-state`)
2. `~/.just-tui-cluster-config`
3. `<justfile dir>/.just-tui-cluster-config`
4. each module directory's `.just-tui-cluster-config`, outermost first
5. a `[recipe::path]` section in any of the above
6. whatever you type in the form

So a module setting `partition = bigmem` overrides the project's `partition = general` for
every recipe in that module — and editing a config immediately overrides what you last
submitted with. The state file only fills in fields no config sets. The form shows where the
selected field's value came from, next to it.

### Presets: `~/.just-tui/cluster-presets`

Named settings kept once for every project, in the same format:

```ini
[default]        # a recipe with no settings of its own starts from this
partition = compute
time      = 04:00:00
mem       = 8G

[gpu]            # picked by hand with F6 in the form
partition = gpu
gpus      = 1
mem       = 64G
```

`F9` in the submit form lists them, followed by a `slurm` row for every partition that has no
preset of its name yet — its default time and memory, a GPU where its nodes have them, and your
default account. `Enter` applies one, `e` opens the file in `$EDITOR` at that preset (creating
it with an explanation the first time), `i` saves the `slurm` row under the cursor as a new
section and `I` saves all of them. Saving appends, so what you wrote by hand stays as it was.

`[default]` fills the form only for a recipe that has never been submitted and that no
config file mentions; the form then says `from preset default`. Every preset, `[default]`
included, can be picked with `F6`, and sets only the fields it names — so `[gpu]` adds a GPU
to whatever else the form holds. Keys before any section count as `[default]`; `name`,
`args` and `each` are ignored in a preset.

### Editing configs from the TUI

| in the form | |
| --- | --- |
| `←` `→` | move the caret — or step a pick list, on the fields the cluster fills in |
| `Ctrl-←` `Ctrl-→` | move the caret on those fields too |
| `Home` `End` · `Ctrl-a` `Ctrl-e` | start and end of the field |
| `Del` `Backspace` | delete forwards, delete backwards |
| `Ctrl-u` | clear the field |
| `Ctrl-p` | on any field: the recipe's parameters one row each, filled from `args`, each with its own `Ctrl-o` picker — `Enter` writes them back into `args` |
| `Ctrl-o` | on `each` or `args`: pick a path in the directory explorer, starting on the file the field names — a file becomes `each = @file`, a directory `dir/*`; in `args` it replaces the word under the caret |
| `F2` | write the current values as **module** defaults |
| `F3` | write them as **project** defaults |
| `F4` | write them as a `[recipe]` section, for this recipe only |
| `F5` | pick a scope and open its config in `$EDITOR` (created from a template if absent) |
| `F6` | past submissions of this recipe, then presets, partitions, and other recipes' settings |
| `F7` | tick running or pending jobs this one waits on (`--dependency=afterok`) |
| `F8` | in a chain link's form: the same allocation for every checked link after it |
| `F9` | presets: apply one, edit the file, or save what Slurm suggests per partition |

Saving or editing re-reads the files at once, so the form updates in place.

Submitting also records what was used in `.just-tui-cluster-state` (machine-written,
gitignored) so the next submit starts where you left off — but only for fields no config
file sets. So does **leaving a form you changed** without submitting — `Esc`, or `Enter` on a
chain link — and the form then labels those values `last set` rather than `last run`. Every
allocation set or submitted also goes to `~/.just-tui/.just-tui-cluster-recent`, the last 30,
which is where `F6` finds other recipes' settings in any project.

## What the panes show

**Explorer** — the justfile as a tree: the root, its `mod`s, recipes, and aliases, plus a
`⌂` root for each global recipe file. The
default recipe is starred, private recipes are hidden until `p`, and a search highlights the
characters it matched.

**Documentation** — the full comment block above the recipe (not just the last line, which
is all `just --list` gives you), parameters with their defaults and whether they are
variadic, dependencies split into those that run before and after the body, attributes,
settings and variables for modules, and the exact `just …` command to invoke it.

**Source** — the recipe as written in the justfile, with line numbers matching the file, and
highlighting for interpolations, strings, shell variables and comments. When a recipe cannot
be located in its file the body is rebuilt from just's own dump and marked
`reconstructed`.

## Versions

Releases use the global `git` recipes in `~/.config/just/git.just`, the same in every
repository. `main` only takes changes through pull requests, so a release is a pull request
too:

```sh
git::bump minor              # 0.4.0 -> 0.5.0 on branch release/v0.5.0, pull request opened
git::merge release/v0.5.0    # waits for CI, squash-merges
git::tag                     # tags the merged main as v0.5.0 and pushes the tag
cargo publish                # puts that release on crates.io
```

`cargo publish` runs on the tagged `main` and needs a crates.io token once (`cargo login`).
A published version can never be replaced, only yanked, so publish only what is tagged. CI
runs `cargo package` on every pull request, so the crate stays publishable in between.

The binary stamps itself with the commit it was built from, which is what tells two installs
apart:

```
$ just-tui --version
just-tui 0.2.0 (v0.2.0-4-g8a9c685, 2026-09-11)
```

That reads: release `0.2.0`, four commits past the tag, at `8a9c685`. On a cluster after a
`git pull` it says exactly what is installed there. A build with no git around says
`unknown` rather than failing.

## Development

```sh
just build      # cargo build
just test       # cargo test
just check      # fmt, clippy, test
just run ../any # browse another project's justfile
```

`--snapshot WxH` renders one frame as plain text and exits; `--keys` replays keystrokes
first (named keys in brackets: `--keys "s[right][down]12G"`). The README screenshot above is
generated that way.

### The browser demo

`docs/demo/` is this application compiled to WebAssembly — the same tree, submit form and job
browser, with the cluster canned. Everything that would reach the operating system goes
through `src/world.rs`, which answers from `src/world/demo/` under `wasm32`.

The fixtures are not invented. The demo's justfile aligns simulated reads to the phiX174
genome with [minibwa](https://github.com/lh3/minibwa), and its logs were captured by running
that pipeline: `curl`'s transfer table, minibwa's mapping progress, `samtools flagstat`'s
table, and minibwa's own `ABORT!` against a reference that had not been indexed. A job's `.out` and `.err` are genuinely different files, because minimap2 and
samtools genuinely write to different streams. The queue ends in a chain: the alignment running,
the sort and the depth report waiting behind it with `--dependency`, and `s` on `align::depth`
opens the chooser with the index already unchecked. `src/tests/demo.rs` checks all of that without
a browser.

```sh
rustup target add wasm32-unknown-unknown && cargo install trunk
just demo-build && just demo-serve
```

### The documentation site

`docs/` is plain HTML, published by GitHub Pages together with the browser demo, which the
Pages workflow compiles from the same commit on every push to `main`. A landing page, then
five documentation pages behind it. `just docs`
regenerates them from `docs/_content.py`; `just docs-serve` previews them locally. See
[`docs/README.md`](docs/README.md).

### Layout

| | |
| --- | --- |
| `just.rs`, `model.rs` | run `just --dump`, parse its JSON |
| `source.rs` | find a recipe's real text in its justfile |
| `tree.rs` | the explorer tree, and the search filter |
| `highlight.rs`, `theme.rs` | justfile syntax colouring |
| `app/` | state, navigation, key handling |
| `ui/` | one module per pane, plus the overlays |
| `slurm/` | cluster detection, settings, `sbatch`, `squeue`/`sacct` |
| `config.rs`, `submit.rs` | `.just-tui-cluster-config`, the submit form |
| `history.rs` | `.just-tui-cluster-history`, every submission ever made |
| `params.rs` | the argument form, and `.just-tui-run-args` |
| `batch.rs`, `chain.rs` | `each` expansions, and dependencies as a chain of jobs |
| `terminal.rs`, `snapshot.rs` | the real terminal, and rendering without one |

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option. Unless you explicitly state otherwise, any
contribution intentionally submitted for inclusion in just-tui, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or conditions.

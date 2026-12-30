# SocialSim

A headless simulation of a community, written in Rust, for experiments on social, economic,
political, moral and ecological behaviour. The first question: **what is required for a
sustainable community?**

It is an early research model. Every behaviour number is a guess or comes from a summary of
a study, and nothing has been compared with real data. Results describe the model, not real
communities.

## Run it
Needs a Rust toolchain.

```sh
cargo run --release -- experiments/minimal-city.json   # run one or more experiments
cargo run --release -- report <results folder>         # rebuild that folder's report
cargo run --release -- bench experiments/whole.json    # time each module
cargo run --release -- tree <run file>                 # print a run's family tree
cargo test --release                                   # the usual check
cargo test --release water                             # only tests with "water" in the name
cargo test --release fingerprint -- --ignored          # are all results as stored? minutes
cargo test --release in_full -- --ignored              # module order, every full run: many minutes
```

`cargo run --release -- estimate experiments/<name>.json ...` says roughly how long
experiments will take, from a small sample of their runs.

`cargo run --release -- judge results/<name>/<time>` marks every run as passing or failing the
sustainability test in the spec, and writes `sustainability.json` there.

`cargo run --release -- trace results/<name>/<time>/runs/<run>.json [from_year to_year] [ids]`
reruns that run with recording on and writes a page to inspect it, day by day and person by
person. Without years it records the last one.

On Windows, `run-overnight.ps1` runs the large night experiments and `run-bench.ps1` times
the model from 100 to 10,000 citizens. Both keep the machine awake.

## How it works
- An **experiment** (`experiments/*.json`) names a starting town, a level for each module,
  parameters, what is varied, replications and the indicators to record.
- A **town** (`cities/*.json`) holds the people, resources and climate.
- The **engine** (`src/engine.rs`) advances one day at a time. Modules never call each
  other: they read and write values declared in `src/domains/vocabulary.rs`, each with one
  writer.
- **Indicators** are kept by the module that knows them; `src/indicators.rs` gathers them and
  adds the town-wide ones (`under5_deaths`, `under5_mortality`). Inequality of money is
  `wealth_gini`, reported when the economy module is in use.
- **Modules** (`src/domains/`) each cover one domain. Leaving a module out, or level 0, is
  the simplest version. Each file says what it does, what it leaves out and what could come
  later.
- **Results** go to `results/<name>/<time>/`: `report.html` to read in a browser (warnings,
  things to check, a table of conditions and charts over time), `results.json` with the
  summary and code version, and one file per run. They are not kept in git.

Runs with the same seed give the same results, whatever order the modules run in.

## What every town has
Weather, disasters, politics, water and the burial of the dead are in every town, whether or
not an experiment names them. Water never runs out, and burying costs nothing, unless an
experiment says otherwise.

The foraging band (`experiments/foraging-band.json`) is the fullest small community: it
drinks, gathers, hunts, fishes, moves camp, keeps food by household, shares and steals it,
mends houses, clears debris and buries its dead. It is not yet a sound model of a real band:
it is hungry on most days (see [docs/communities.md](docs/communities.md)).

## Spatial model
Off by default. With `geography` at level 2, houses and public buildings have tiles, walking
takes working time and fire spreads from tile to tile. Physical movement and collisions are
not built.

## Documents
| File | Holds |
|---|---|
| [docs/spec.md](docs/spec.md) | Purpose, rules of design, the sustainability test |
| [docs/dev-plan.md](docs/dev-plan.md) | What is done and what comes next |
| [docs/NOTES.md](docs/NOTES.md) | Where things stand |
| [docs/communities.md](docs/communities.md) | The small communities the basic levels should handle |
| [docs/experiments/](docs/experiments/README.md) | 62 ideas for experiments, how the model fits them and the order to build |
| [content-policy-log.md](content-policy-log.md) | Where AI content policy narrowed the model |
| [research/behaviour-sources.md](research/behaviour-sources.md) | Sources for behaviour numbers |

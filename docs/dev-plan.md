# Development plan

Status on 2026-12-30. Items are in the order proposed; the order is open to change.

## Done
- Engine with declared shared values, seeded randomness and repeatable runs.
- Experiment files, result folders, per-module benchmark, family tree.
- 44 modules. Spatial model, first version (places).
- Level 2 of values (decisions with talk), economy, association and government.
- A report (`report.html`) for every experiment.
- Speed measured: one simulated year at 10,000 citizens takes about 67 s on one core of a
  12th-generation i5 laptop, with all modules then built (before places and institutions).

- Overnight experiments run once; a town with a scarce resource (scarcity); the
  sustainability test built and applied; early-life deaths; gathering of wild food.
- Water, burial and mourning in every town; hunting and camps; food spoilage; work by age
  (curve from a source); household sharing and theft; mending and debris; founder families,
  age gap, miscarriage and death in childbirth; demography split into levels 1 and 2.

## Next: small communities
The goal set on 2026-12-30: the basic levels handle foragers, fishers, small farmers and a
modern permaculture community. See [communities.md](communities.md).

| # | Work | Done when |
|---|---|---|
| 1 | Reference communities and their figures (first version done) | each has published figures to compare with |
| 2 | Water (first version done) | a town can go short of it |
| 3 | Food spoilage and storage (spoilage, drying, smoking and storing first version done) | a lean season can follow a full one |
| 4 | Work by age (work done; meals still child or adult) | children and elders bring in and eat realistic amounts |
| 5 | Game hunting, then moving camp (first version done) | a band can follow its food |
| 6 | Gardens and farming, herding later | the farming and permaculture communities run |
| 7 | Droughts and bad years for every food source | one bad year reaches all of them |

Next, before any new feature: the foraging band is hungry on most days (communities.md).
1. Find which food stock runs out (done: the fish, communities.md), and compare land and game
   with what real foragers had (read 2026-12-31: food brought in is in the real range, land is far
   smaller than real; neither changed in the model).
2. Meet the criteria proposed in communities.md.

## Still open from before
| Work | Done when |
|---|---|
| Screen which guessed numbers change conclusions | a short list of numbers to source |
| Find and read sources for those numbers | their modules reach evidence grade 2 or more |
| Reproduce a published commons model | the pattern appears without being fitted |
| First real experiment: association rules against government quota against neither | the answer holds across eating rules and seeds |

## Experiment catalogue (proposed)
The order for the 62 scenarios, and what each waits for, is in
[experiments/README.md](experiments/README.md). Ideas from its engine notes that are not covered
elsewhere here:
- several towns with their own rules, trade and moving between them;
- world truth, public claims and each person's beliefs kept apart, with where each came from;
- bounded attention, foresight and reasoning, different from person to person;
- finding organisations and norms in what citizens do, by a detection rule set beforehand;
- if language models ever enter runs: neutral names for systems, only local knowledge, no words
  that hint at outcomes, and checks by rewording, swapping names and rules-only twins.

**Idea (author, 2027-01-01): the told one.** One person is told they are in a simulation, as in
The Matrix. Watch what they do and whether the belief spreads. Needs a person who can weigh an
unheard-of claim: with rules alone the answer would be whatever we wrote, so it belongs with
minds that reason (see "Thought, memory, communication and decisions"). Compare with the same
town and seed where nobody is told, and with another strange claim in place of this one.

## Later
- **Model:** ownership, markets and outside trade; institutions with money and staff; food
  that spoils; wild and farm animals.
- **Innovation:** the discovery record and a pre-made list; generated discoveries after that.
- **Space:** positions in the results, a map view, full places, fire fighting, then physical
  movement and collisions.
- **Engineering:** performance optimization, below.

## Visual inspection (planned, not started)
For checking that a run is plausible, looking into details and replaying it. A separate
viewer that only reads files; the engine draws nothing.

| Stage | Shows | Needs | Useful for |
|---|---|---|---|
| 1. Run report (done: `report.html`) | warnings, plausibility flags, conditions table, series over time, why towns died, one run with its series and family tree | only the result files | prima facie plausibility |
| 2. Inspector (first version done: `trace`) | one day or one person: age, ties, hunger, what they did, events such as births, deaths, fires and cases | a recording switch that reruns a chosen seed and writes a trace | finding why something happened |
| 3. Map replay | houses, people, fires and places over time | stage 2, `geography` level 2, and positions in the trace | spatial checks |

- A run is repeatable, so nothing detailed has to be stored until someone asks: rerun the
  same seed, condition and code version with recording on.
- A trace covers a chosen span of days, and can sample people, to keep files small.
- Recording must not change results; a test compares a run with and without it.
- Proposed form: a single HTML page that opens local files, with no server.

Stage 1 fits beside step 2 above; stages 2 and 3 when a result needs explaining. Stage 2 does
not yet show fires or court cases.

## Performance optimization (planned)
Where it stands: replications already run one per core. A single run uses one core. At
10,000 citizens motivation takes about half the time, relationships about a fifth and the
engine about an eighth, and the engine's cost per person rises fastest with size.

| # | Work | Why |
|---|---|---|
| 1 | Time 10 and 50 years at 10,000 citizens and measure memory | only the first year is measured; ties and feelings build up |
| 2 | Compiler settings for release builds (link-time optimization, one code unit) | cheap to try |
| 3 | Motivation: update feelings less often than daily, and keep fewer affects per person | the largest cost |
| 4 | Relationships: cap ties and drop faint ones sooner | the second cost, and it grows with size |
| 5 | Engine: profile it, then cut repeated work (each quantity now scans every claim) | grows fastest with size; the cause is not yet profiled |
| 6 | Use several cores within one run | only if 1 to 5 are not enough |

- Measure before and after with `run-bench.ps1`.
- Items 2, 5 and 6 must leave results identical (the fingerprint test). Items 3 and 4 change
  the model, so check that conclusions do not change.
- Do this when run time limits an experiment, not before.

## Thought, memory, communication and decisions (proposed, not started)
A thought must be able to change what a citizen does, or it is only illustration.

**Built since (2026-12-29):** `values` level 2, a first version: beliefs about the fish from
sight and talk, worry, present bias, shifting baseline and conformity. No memory records,
repertoire or deliberation yet.

**Before that:** each person keeps a few fading memories and thinks about the strongest; gossip
moves one town-wide reputation figure; thoughts change nothing but stress. Each module that
needs a choice (fishing, cheating, work or rest) makes its own, by chance and fixed rules.

| Layer | Who | How often | Source | Reproducible |
|---|---|---|---|---|
| Routine | everyone | daily | rules | fully |
| Repertoire | everyone | when a situation arises | a versioned library of thoughts and responses written beforehand by a language model | fully, if the library is published |
| Deliberation | a few people | turning points, with a budget per run | a live call | replay only |

- **Memory** is a structured record: what happened, to whom, when, how it felt, and whether
  it was seen or heard. It shapes which thoughts come up, fades, and can change on retelling.
- **Communication** passes such records, or claims about them, between people: who told
  whom, how much it is believed, what was altered or false. Meetings, gatherings, leaders
  and later writing carry it. It is how a memory outlives its witnesses and how an idea
  spreads.
- **Decision making** is one shared way of choosing: what options a person sees, what they
  expect from each (from memory and what they were told), how much each need, value and tie
  weighs, and habit when nothing presses. Most choices are quick and habitual; a few are
  deliberated, and those are where the layers above act.
- **Cognitive biases** change what is noticed, remembered, believed or chosen. Each is a
  switch with a strength, different from person to person. Candidates, from general
  knowledge and not yet sourced:

  | Bias | Effect | Why it may matter here |
  |---|---|---|
  | Present bias | today counts far more than later | overfishing |
  | Loss aversion | a loss weighs more than an equal gain | resisting a lower quota |
  | Optimism | bad outcomes seem unlikely to happen to oneself | late reaction to a falling stock |
  | Availability | recent and vivid events seem common | rules made after a crisis, then dropped |
  | Shifting baseline | the stock one grew up with seems normal | slow decline goes unnoticed |
  | Conformity | doing what most others do | norms holding or collapsing |
  | Confirmation | news that fits is believed more | how rumours and warnings spread |
  | Wishful thinking | what one wants to be true is believed more | a fisher concluding the stock is fine |
  | Framing | the same fact moves people differently as a loss or a gain | how a quota proposal is put to the town |
  | Anchoring | the first number heard pulls later judgements | the first proposed quota, or the catch of good years |
  | In-group favouritism | own group trusted and excused | conflict over shared rules |

  Start with present bias, shifting baseline and conformity. These are biases of the
  simulated citizens, not of the language model, which is checked separately.
- **Words are only a rendering.** The simulation works on the structured records; text is
  made from them for inspection, and marked as generated.
- **Every thought ends in an effect:** choose an action, change an attitude or a tie, tell
  someone, or propose something. What cannot be expressed is logged as wanted.
- **Conclusions rest only on rules and the frozen library.** Live deliberation is for
  exploration, off by default and marked in the report; good results are reviewed and added
  to the library.
- **Bias:** models lean towards cooperation, so the library must include selfish, fearful
  and foolish responses, and its mix is counted before use.
- **Test:** same seeds with each layer off and on; keep a layer only if conclusions change.

Order: structured memory, communication, decision making and a few biases by rules; the
inspector; the library; then live deliberation in a town of about 150. This revises the spec's "language models are not used
inside runs", so that line needs a decision before the last step.

## Innovation (designed, only general know-how built)
The record format, kinds and checks are in `src/domains/innovation.rs`.

**Path of a discovery:** need, idea, checks, trial (may fail), spread (know-how through ties;
rules and institutions by a town decision), loss when too few keep it up. Citizens can only
combine effects the model has; anything else is logged as wanted. Harm to the town is not a
reason to reject an idea.

**Sources, one reviewed library:**
- by hand, about six first: three tools that catch more and three rules that restrain;
- directed generation outside runs, for given needs, including plausible but poor ideas;
- exploratory live runs, to find what the library is missing.

A conclusion rests only on the frozen library. A live discovery counts once it is added and
tested in new runs with new seeds.

**When an entry can appear:**
| Condition | Examples | Effect |
|---|---|---|
| Hard | prerequisites, materials, skill, enough people to keep it | blocks it completely |
| Soft | pressing need, remembered crisis, contact with others, spare time, personality | changes the chance |

Keep hard conditions few and defensible. Need raises the chance, but the starving have no
time to experiment, so both count.

**Plausibility checks:** order of appearance; timing and frequency across runs; halve and
double the chances to see whether conclusions flip; small or struck towns sometimes forget.
The report should show a timeline of what each run discovered, adopted and lost.

**Caution:** conclusions depend on the library, and a model will tend to propose what worked
historically. Vary strengths or compare separately generated libraries.

## Breaking and repair (noted 2026-12-31, not designed)
Any object or system can break. It may then be repairable at a cost, or be lost for good.

- Objects: houses, tools, boats, stores of food, water works.
- Systems: institutions, rules and their enforcement, trade, know-how, a fish or game stock.
- To settle for each: what makes it break, what repair costs (work, materials, money, time),
  who pays, and when it can no longer be recovered.

### What the modules do today (checked 2026-12-31, from their notes and settings, not line by line)
| Thing | Breaks by | Repaired | Lost for good |
|---|---|---|---|
| Houses | decay without wood; disasters; fire | rebuilt from wood; debris cleared first | no |
| Public buildings | fall without wood for upkeep | built again; no repair | no |
| Stored food | spoils | no | each portion, yes |
| Tools | too few people able to keep them | remade when there are keepers again | no |
| Skill | dies with its holder | relearnt by practice | only what level 1 leaves untaught |
| Water source | runs dry | refills | no |
| Forest, fish, game | overuse | regrows | not checked for a stock at zero |
| Trust, ties, legitimacy | fade or fall | recover | no |
| Institutions, voted rules | do not break (rules can be repealed) | n/a | no |

Energy works, boats, wells and pipes are not modelled, so they cannot break yet.

### First step, if wanted **[proposed]**
No general "breakable thing" in the engine. Add it where an experiment would ask a question:
- **One object:** public buildings take damage (neglect, disasters), are repaired for less
  wood and work than building anew, and past a level of damage must be rebuilt.
- **One system:** an institution stops working when too few members attend, can be revived
  within some years, and after that must be founded again (founding is not built either).
- Lost for good needs a reason in the world: the last holder of a craft dies, a species is
  gone from the land. Neither needs a new mechanism beyond a check that it stays at zero.

## Rules
- A mechanism stays only if it meets "Less is more" in the spec, and needs a test showing
  that it has an effect. Many modules added early do not have such a test yet.
- Switch a part off on the same seeds to see whether a conclusion depends on it.

## Open
- Which shared resource after the fish lake?
- Is collapse on one dimension enough to count as unsustainable?
- Are the proposed thresholds right?
- Licence and repository visibility.

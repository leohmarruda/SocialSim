# SocialSim: plan

Status: draft, 2026-12-29. Items marked **[proposed]** were suggested by Claude and are not yet decided.

## Purpose
A fast, headless simulation of a community, for experiments on social, economic, political, moral and ecological behaviour. First for the author's own exploration; possibly academic work or a product later.

## Decided
- **First question:** what is required for a sustainable community?
- **Size:** 10,000 citizens over 50 simulated years.
- **Workflow:** prompt, setup, default city, complexity level per domain, parameters, replications, indicators.
- **Core language:** Rust **[proposed]**. Python for experiments; a separate replay viewer, secondary.

## What "sustainable" means [proposed]
A community is sustainable over the run if it stays within limits on each of these, without outside rescue. They are reported separately, not merged into one score.

| Dimension | Example indicators |
|---|---|
| People | Population trend, age structure, net migration |
| Material | Share of people with unmet basic needs, wealth and income inequality |
| Ecological | Resource stocks, regrowth compared with harvest |
| Social | Isolation, cooperation rate, conflict |
| Institutional | Trust, rule compliance, turnover without breakdown |
| Wellbeing | Health, life satisfaction |

Thresholds are set before an experiment runs, and are part of its definition.

A first testable form of the question: **which rules and social conditions let a community share a renewable resource without exhausting it?** Ostrom's design principles for commons institutions give hypotheses to switch on and off.

### Operational test (decided 2026-12-30)
A run passes if all four hold. Thresholds are starting guesses, accepted by the author on 2026-12-30. The second and fourth were loosened the same day, after the first results showed that a steady town failed them by chance.

| Condition | Measure | Threshold |
|---|---|---|
| People survive | population, last 10 years against the start | at least 80%, never extinct |
| People renew themselves | births against deaths, last 20 years | at least 90% |
| People eat | share of person-days hungry, any one year | below 5% |
| The food lasts | each regrowing food stock (fish, wild food) against what the untouched lake or land holds, and its trend over the last 20 years | above 30%; last 10 years at least 75% of the 10 before |

The last condition first judged the fish alone. **[proposed]** On 2026-12-30 it was widened to every regrowing food stock, with the same thresholds.

A condition counts as sustainable if at least 90% of seeds pass; the share is always shown.

### A new measure for "people eat" **[proposed]**, drafted 2026-12-31, not in use
The measure above counts a day a little short the same as a day with nothing. In the foraging
band most hungry days are the first kind. Proposed: a run passes "people eat" if **both** hold
in every year.

| Part | Measure | Threshold (a guess) |
|---|---|---|
| Enough food | meals eaten as a share of meals needed | at least 90% |
| Nobody far behind often | person-days with less than half a meal | below 5% |

- **This was drafted after seeing the results**, like the loosening above. It should be
  accepted or changed before the next run it is used to judge.
- The foraging band as set would **still fail** it: it eats 85% of what it needs and 7% of
  person-days are under half a meal (100 runs of 50 years). No run passes either part in all
  years. It fails "the food lasts" and "people eat" today in every run.
- To use it, every level of the food module must record meals needed, meals eaten and days
  under half a meal. Only level 2 does now.
- Not covered: how long a shortfall lasts, and who goes without (children, one household).

**Monitored, not pass or fail:** health (`sick_share`, `illnesses`, `illness_deaths`), debt
(nothing borrows yet, so it stays at zero; until then `unable_to_pay_share`), trust,
rule-following, inequality and wellbeing.

## Experiment workflow
1. **Prompt:** the question in plain words. A language model may draft the experiment file from it; the author reviews it.
2. **Setup:** duration, time resolution, what is varied, and the thresholds.
3. **Default city:** a named, versioned starting population and territory.
4. **Complexity:** a level for each domain.
5. **Parameters:** values or ranges, each with its source or marked as a guess.
6. **Replications:** seeds. The same seeds are used across conditions, so differences come from the conditions.
7. **Indicators:** what is recorded, how often.

The experiment file, not the prompt, is what runs. It is stored with the results and the code version.

Experiments are JSON files in `experiments/`. Each execution writes a new folder, `results/<name>/<time>/`, with `results.json` (the whole experiment, the city, the code version, and mean, spread and range per condition over time) and `runs/<id>.json` (parameters, variable values, seed, end and series of one run). Summaries cover the runs still going on each day, and `runs_going` says how many that is.

## Less is more (decided 2026-12-29)
Complexity is added only where it helps explain an outcome, or where there is evidence that
its effect is large. To be added or kept, a variable or mechanism needs one of:

1. an indicator that cannot be explained without it, or
2. published evidence of a sizeable effect.

A test for keeping it: switch it off and see whether any conclusion changes (same seeds).

Every mechanism also needs a test showing that it has an effect: a rule that is written but
never runs looks the same in the results as one that does not matter.

**Evidence grades**, one for each domain level, written into every results file:

| Grade | Meaning |
|---|---|
| 0 | Assumption: a guess |
| 1 | Source: a named study or theory, known from a summary |
| 2 | Direction: the study has been read, and supports that the effect exists and its sign |
| 3 | Size: the strength comes from data |
| 4 | Checked: the model reproduces an observed pattern it was not fitted to |

A conclusion carries the lowest grade among the mechanisms it depends on. A higher level of
a domain should not replace a lower one by default unless its grade is at least as high.
Today nothing is above grade 1.

## Levels (decided 2026-12-29)
- **0:** null (the module is left out), or about one input where that alone can change an
  outcome. The input is something a person does or risks, a rule, or a condition from
  outside. Town-wide statistics such as birth rate or household size are results, never
  inputs.
- **1:** the simplest version with mechanisms of its own.
- **2 and up:** more detail, only when it earns it.

A figure used to set an input cannot also be used to check the model, and a published death
rate must have the causes removed that other modules add.

## The shared space (decided 2026-12-29)
Modules hand each other values only through names declared in `src/domains/vocabulary.rs`,
each with a scope, unit and range, and relations between two people. Everything else is
private. A module declares what it reads and writes; each has one writer; a write out of
range or undeclared stops the run. `results.json` lists the wiring of each condition.

**Cost:** `socialsim bench <experiment>` measures each module's time per person and day and
how it grows with town size. Costs are measured, not estimated, and hold for one machine
and one set of settings.

## Complexity levels [proposed]
- **0:** off, or held constant.
- **1:** simple rules with few parameters.
- **2:** individual differences, memory and adaptation.

A level is a separate implementation behind the same interface. A level is added only when an experiment needs it.

## Design
- **Time:** a calendar with scheduled events; each domain updates at its own rate.
- **Agents:** stored as flat arrays: needs, traits, values, beliefs, memory, resources.
- **Network:** layers for family, friendship, work and trade.
- **Institutions:** entities with members, rules and money.
- **Domains:** read shared state and emit events; they do not call or wrap each other.
- **Randomness:** separate streams per domain and agent, so results repeat at any thread count.
- **Language models:** not used inside runs at first.
- **Output:** indicators always; detailed events only when asked for, because of their size.

## Engine contract
**Decided:** the engine stays stable. Domain modules may differ in variables and equations, but the way they are called and interact is fixed and predictable. The details below are **[proposed]**.

**The engine owns** the calendar and scheduler, agent identity, the shared state, the network, randomness, the rules for resolving conflicts, and output. It knows nothing about any particular domain.

**Every domain, at every level, does the same things:**

| Step | What the domain does |
|---|---|
| Declare | Its name and level, how often it runs, what shared state it reads and writes, its events, parameters and indicators |
| Initialise | Builds its private state from the default city and its own random stream |
| Propose | Reads a frozen view of the shared state and submits intended changes |
| Apply | Updates its private state from the outcome |
| Report | Returns its indicators |

**One cycle:** the scheduler picks the domains that are due; all of them propose from the same view; the engine resolves and applies the changes in a fixed order; the outcomes are sent back.

**Rules**
- A domain never calls, imports or wraps another domain.
- Shared state changes only through the engine. Private state is invisible to other domains.
- Domains affect each other only through shared quantities and events, which have fixed names, units and ranges.
- Competing claims on a quantity are settled by the engine with a general rule (proportional or random order). The experiment file chooses the rule for each quantity, so the engine never knows what is being divided.
- All levels of a domain provide the same shared quantities and events. Level 0 provides them as constants.

```rust
trait Domain {
    fn manifest(&self) -> Manifest;
    fn init(&mut self, city: &City, rng: &mut Streams);
    fn propose(&mut self, now: Time, world: &WorldView, rng: &mut Streams, out: &mut Intents);
    fn apply(&mut self, outcomes: &Outcomes);
    fn report(&self, out: &mut Indicators);
}
```

**Keeping it stable**
- The shared vocabulary is small, versioned and recorded with every result.
- One set of contract tests runs against every level of every domain.
- A change to the engine needs a written reason; adding a domain or level should need none.

**The cost:** changes take effect in the next cycle, not instantly, and a new interaction between domains needs a new shared quantity or event. The shared vocabulary is therefore the hardest part to get right. It is designed in phase 0 and tried with two or three domains in phase 2 before being frozen.

## Space
One map, at two levels of detail, so that things can be occupied, used, targeted, moved,
travelled to and collide.

| Level | Time step | What it answers | State |
|---|---|---|---|
| None | day | nothing spatial | default |
| Places (`geography` level 2) | day; a fire runs in short steps inside it | which buildings and residents a fire reaches, travel cost, neighbours | first version built |
| Physical | seconds | collisions, crowding at a door, escape routes | proposed, for chosen events or days |

Places needed no change to the engine: the module keeps the map and publishes what others
need. The physical level would need a way to run short steps across modules.

## Performance
Measured on 2026-12-29: one simulated year at 10,000 citizens with `whole.json` takes 67 s on
one core of a 12th-generation i5 laptop, about 55 minutes for 50 years if later years are no
slower. Memory use is not measured. Many runs are costly at this size (100 runs of 50 years
is about 90 core-hours), so screen on small towns and confirm at full size.

## Phases [proposed]
Current order of work is in [dev-plan.md](dev-plan.md).

| | Build | Done when |
|---|---|---|
| 0 | Model description (ODD format), indicators and thresholds | It is clear what result would show the model wrong |
| 1 | Core: agents, scheduler, randomness, experiment file, output | 10,000 idle-rule agents run 50 years, repeat exactly, and speed is measured |
| 2 | Demography, needs, one renewable resource | A community can both persist and collapse, for understandable reasons |
| 3 | Relationships | Few close ties, many weak ones; like befriends like |
| 4 | Morals, norms, simple institutions | Cooperation fades without sanctions, as in experiments. **First real experiment** |
| 5 | Economy | Wealth more unequal than income |
| 6 | Politics | Rules can be changed by the people they bind |
| 7 | Culture and generations | Norms pass on and drift |

## Checking the model [proposed]
- Before new mechanisms, reproduce the behaviour of a published commons model.
- Vary parameters to find which ones the conclusions depend on.
- A result that holds only for one set of guessed values is reported as such.
- Without comparison to real data, results are statements about the model, not about real communities.

## Checks before an experiment counts [proposed]
From the experiment catalogue, for runs without language models. **Passing means the model
works as built, not that it gives the hoped-for result, or that it is true.**

1. **Built correctly:** money, food and people add up (start + created - used = end); the same
   seed gives the same result; no impossible states; one citizen alone does what was predicted
   by hand; a final result can be traced to its causes.
2. **Sensible at extremes** (predict first): with no food everyone leaves or dies; with
   unlimited resources scarcity conflicts nearly vanish; with a 100% tax and no public spending
   paid work collapses; with certain detection and total loss of gains planned cheating nearly
   vanishes; with no contact rumours and customs do not spread.
3. **Believable baseline town** (20 runs): it lasts 40 years without collapsing or freezing in
   at least 90% of runs; its outputs stay within ranges written down beforehand from real data;
   it matches patterns not used to tune it; the same situation leads to varied choices.
4. **Able to detect something:** baseline against baseline, split at random many times, differs
   in about 5% of comparisons; a known effect, such as 20% less food, is detected in the right
   direction; the new rule is actually used in a run; the main indicator is not already at its
   minimum or maximum.

A check by kind of question: identical voters who all agree give the same decision under every
system; with nobody corrupt, anti-corruption measures only cost; multiplying all prices by ten
changes nothing real; with enough medicine for all, the sharing rule stops mattering; swapping
two invented groups mirrors the results; a governor with no power gives the same town as none.

- **Hard-coding audit:** list every line that directly changes the main indicator.
- **Placebo:** announce a new system that changes nothing.
- **Exploratory or confirmatory:** confirmatory runs freeze code and settings, state one main
  indicator, the smallest difference that matters, the run count and the analysis, and use
  seeds not used for tuning. If a gate fails, fix it and repeat them all.

**Runs needed per version** (80% power, two-sided). One run is one observation, however many
citizens it has. SD is the variation between runs of the same version, or of the differences
when paired. A planning guide only; redo it from pilot runs.

| Difference between versions | Independent runs, one test (α = 0.05) | Independent runs, strict (α = 0.005) | Paired runs, one test | Paired runs, strict |
|---|---|---|---|---|
| Small (0.2 SD) | 394 | 668 | 199 | 337 |
| Medium (0.5 SD) | 64 | 109 | 34 | 58 |
| Large (0.8 SD) | 26 | 44 | 15 | 25 |

## Shared indicators [proposed]
To compare scenarios. Never combined into one score: any weighting is a political choice.

| Area | Measure | In the model |
|---|---|---|
| Needs met | average share of basic needs met, also for the worst-off 10% | partly: days hungry and thirsty |
| Output | goods and services per person a year | no |
| Inequality | Gini of income and of wealth | wealth only (`wealth_gini`) |
| Mobility | parent and adult child wealth rank correlation | no |
| Power | share of successful decisions driven by the top 5% | no |
| Freedom | share of wanted harmless acts blocked by rules or threats | no |
| Participation | share who voted, proposed, protested or served in the year | no |
| Trust | willingness to cooperate with a random citizen | trust between people, no town figure checked |
| Conflict | thefts, assaults and forced exits per 100 a year | partly: assaults, thefts |
| Resilience | months to regain 90% of needs met after a shock | no; could come from the series |
| Legitimacy | losers who still follow the decision | a different `legitimacy` figure |
| Invention | new creations used by 5% after two years | partly: discoveries, know-how |
| Exit | departures minus arrivals | partly: arrivals and departures |

## Open
1. Which shared resource comes first: fishery, water, farmland or forest?
2. May people enter and leave the community?
3. Is collapse of one dimension enough to count as unsustainable?
4. Licence and repository visibility.

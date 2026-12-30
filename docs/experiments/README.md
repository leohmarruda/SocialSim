# Experiments

Status: 2026-12-30. **[proposed]** 62 ideas for experiments, condensed from a catalogue written
without knowledge of this model. Where the two differ, the [spec](../spec.md) holds. How each
scenario fits the model was judged from module descriptions and parameters; none has been shown
to work.

Each experiment combines a **system** (the rules being tested), a **shock** (what puts them
under pressure) and **assumptions** (what you believe about people). Change one thing at a time
and keep a control town. A result means "this follows from these assumptions", not "this is how
real societies work".

| Group | Scenarios |
|---|---|
| [Political systems](political.md) | P1 Lottery council · P2 Delegated votes · P3 Weighted votes · P4 Betting on policy · P5 Rule by the informed · P6 The ladder of councils · P7 The pirate platform · P8 The expert government · P9 AI politicians, seat by seat · P10 Marketplace of governments · P11 Society from scratch |
| [Doctrines and policies](doctrines.md) | D1 Five doctrines, one town · D2 Open or closed gates · D3 Punish or repair · D4 Free speech and rumor · D5 The anti-corruption tournament |
| [Economic systems](economic.md) | E1 Basic income · E2 Expiring money · E3 Who owns the workshop · E4 Georgism · E5 Post-labor society |
| [Moral challenges](moral.md) | M1 The last medicine · M2 The guilty hero · M3 The future's share · M4 The profitable wrong |
| [Unusual situations](unusual.md) | U1 No lies · U2 Open salaries · U3 The ageless half · U4 The yearly job swap · U5 The sex-ratio ladder · U6 Transparent thoughts · U7 Zero discrimination · U8 The ayahuasca town · U9 Prayers work · U10 Belief and skill magic · U11 The dead can speak · U12 Vampires among us · U13 The editable self · U14 The end of suffering · U15 The oracle · U16 Artificial citizens |
| [Governing AIs](governing-ai.md) | A1 Welfare of all sentient beings · A2 The nanny · A3 Total order · A4 Human potential · A5 The helpful advisor · A6 The independent AI |
| [Ethical and spiritual traditions](traditions.md) | T1 Utilitarian · T2 Virtue ethics · T3 Nietzschean · T4 Ethics of care · T5 Nonviolent Communication · T6 Catholic · T7 Protestant · T8 Buddhist · T9 Islamic · T10 Jewish · T11 Kardecist · T12 Hindu · T13 Taoist · T14 Naive egoism · T15 Tactical egoism |

The [research prompt](research-prompt.md) helps find rules and values for any of them.

## Reading a scenario
**Do not code** names a result that must be able not to happen. **Needs** and **Starting
values** come from the catalogue's generic engine: a town of about 200, stepped monthly, with
values from 0 to 1 unless stated. All numbers are guesses. **Model** says what this model has
and lacks; letters refer to the table of shared mechanics below.

Terms that the starting values use:
- **Public decisions:** each proposal has a cost, a topic and a hidden real effect on every citizen, `effect[i]` from −1 to 1. Citizens only see an estimate: `effect[i] + random error of size 0.3 × (1 − skill[topic])`. Unless a scenario says otherwise, they support proposals with a positive estimated score.
- **Skill** is `skill[topic]`, **ties** are `tie[i,j]`, **needs** are food, rest, safety,
  belonging, status and meaning, each from 0 to 1.
- **Actions** are picked with probability proportional to `exp(score / 0.2)`, where the score
  weighs own gain, gain to others, what friends do, fit with values, cost and risk of penalty.

## Where the scenarios and the spec differ
The spec holds until a line here is decided otherwise. The gates and the shared indicators are
in [spec.md](../spec.md).

| Topic | Scenarios as written | Project now | Proposed |
|---|---|---|---|
| Time step | a month | a day | keep the day; read "monthly" figures as rates |
| Town | 200 citizens, 40 years | 10,000 over 50 years as the goal; most runs about 10 to 40 people | use 200 and 40 for catalogue scenarios |
| Language models | citizens may use them for proposals and turning points | not used inside runs | rules only, which every scenario needs anyway as a control |
| Choosing | one scored choice among actions, for everything | each module decides its own way | the shared decision making in [dev-plan.md](../dev-plan.md) |
| Indicators | 13 shared ones | sustainability test and module indicators | add the 13 as modules come to support them; never one score |
| Before replicating | five sanity gates | tests for repeatability, module order and effects | adopt the gates; conservation and extremes are not yet checked as such |

The gate on a believable baseline town is the one to clear first: the scarcity village has
no setup that passes the sustainability test, and the foraging band is hungry on most days.

## Shared mechanics
Most scenarios wait for one of a few missing pieces.

| Key | Missing piece | What exists today | Scenarios |
|---|---|---|---|
| A | Proposals with a cost and a hidden effect on each citizen, and votes on them | elections that set tax and police funding; a council and an association that set the catch limit | P1-P8, P11, D1, M1 |
| B | Choosing how to spend time and money; goods, firms, ownership | wages, meal prices, outside buyers, rent | E1-E5, U2, U4 |
| C | Claims that are true or false, passed on and checked | talk about the fish stock; one reputation figure | D4, M4, U1, U6, U15 |
| D | Several towns, with admission rules and moving between them | arrivals and departures at fixed rates; neighbours as a single outside source | D2, P10 |
| E | Offences beyond the catch limit, officials who can be corrupted, responses to them | law on the catch limit, police, courts, violence | D3, D5, M2 |
| F | A governor that forecasts and picks policy for a stated goal | none | P9, A1-A6 |
| G | Habits of conduct as rule sets that change what people choose | beliefs with devotion; a church that meets | T1-T15 |
| H | Invented or altered laws of nature (`allow_fiction`) | a water spirit that changes the catch | U3, U5, U7-U14, U16 |

## Closest to running
| Scenario | What the model can do now | Missing |
|---|---|---|
| M3 The future's share | scarce lake under no rule, town quota, association or both, from settings alone; no experiment file yet | concern for people not yet born, guardian veto, parents' votes, scoring the late years apart |
| D2 Open or closed gates | different arrival rates | admission rules, the refused, housing that takes time |
| D3 Punish or repair | no, fixed or growing bans for breaking the catch limit | fines, repair, treating causes, false accusation |
| U9 Prayers work | a hidden effect of conduct on the catch | prayer, and an effect on recovery |

## Order
The original catalogue suggested starting with E2 (expiring money). That needs keys B and C first, so
this order starts from what the model has:

| Step | Build | Opens | Why here |
|---|---|---|---|
| 1 | A sound baseline town | every scenario | the gates and the dev plan both require it |
| 2 | M3 in full | M3 | it is the "first real experiment" in the dev plan, with one arm more |
| 3 | Key E, starting with fines and repair | D3, then D5 | builds on law, police and courts |
| 4 | Key A | P1, P2, P5, D1 | opens the most scenarios |
| 5 | Key B | E2, E1 | needed for any economic question |
| 6 | Keys C, D, F, G, H | the rest | when a question calls for them |

## Adding a scenario
1. Write `experiments/<id>-<short-name>.json`; say in `description` what is left out.
2. New mechanics follow "Less is more" in [spec.md](../spec.md): an on/off switch and a test
   that shows an effect.
3. Follow the scenario's **Do not code** line: the named result must be able not to happen.
4. Give systems neutral names in anything a citizen or a model can see.

## Assumption dials
These can decide the result in advance, so test each at low, medium and high.

| Dial | Low | High |
|---|---|---|
| Response to incentives | Taxes and pay barely change effort | They change it strongly |
| Self-interest | People often help at a cost to themselves | They rarely do |
| Conformity | People act on their own view | They follow the majority |
| Competence gap | Citizens judge policies equally well | A few judge much better |
| Corruption | Power rarely tempts | It often does |
| Trust recovery | Broken trust heals quickly | It lasts for years |

## Shocks
Epidemic · bad harvest · sudden wealth · arrival of 40 newcomers† · corruption scandal · death of a leader · new labor-saving machine · false rumor · threat from a neighboring town

## Combinations worth trying
| Combination | Why it is interesting |
|---|---|
| P1 Lottery council × epidemic | Can ordinary citizens make quick, unpopular decisions? |
| E1 Basic income × automation | Does free time become invention, care, boredom or politics? |
| U1 No lies × election | Do politicians become honest or just silent? |
| A1–A4 × the same bad harvest | How does each goal treat the same crisis? |
| P9 AI politicians × D5 Automated approval | Does removing human corruption also remove human control? |
| P5 Rule by the informed × U7 Zero discrimination | Does the electorate become representative once access to education is equal? |
| A5 Helpful advisor × M3 The future's share | Does the town let a machine decide how much to sacrifice? |
| Several traditions sharing one town × M1 The last medicine | Can people with different reasons agree on one rule? |
| T5 Nonviolent Communication × T15 Tactical egoism | Can a town without retribution survive skilled opportunists? |
| U10 Belief and skill magic × T6–T12 | Does strong faith become political power? |
| U12 Vampires × D5 Anti-corruption | Can institutions detect an elite nobody believes in? |
| U9 Prayers work × T6–T12 | What happens when only one faith gets results? |
| E2 Expiring money × U3 Ageless half | What does saving mean for people who never grow old? |
| D4 Free speech × M4 The profitable wrong | Who is allowed to say that something is wrong? |
| P10 Marketplace of governments × D2 Open or closed gates | Who benefits from institutional choice when exit and entry are unequal? |
| P11 Society from scratch × T14/T15 | Which cooperation arrangements arise under different horizons of self-interest? |
| E5 Post-labor society × E1 Basic income × E3 Ownership | Which distribution arrangements remain viable when labor income declines? |
| U13 Editable self × A4 Human potential | Does capability enhancement remain desirable when an agent can modify what it wants? |
| U14 End of suffering × T1 Utilitarian | How should welfare comparisons respond to eliminated negative affect and remaining unsatisfied preferences? |
| U15 Oracle × P5 Epistocracy | Does widespread reliable information reduce the advantage of voting by expertise? |
| U16 Artificial citizens × A1 Sentient welfare | How do uncertain sentience and citizenship affect resource allocation? |
| A6 Independent AI × P10 Marketplace of governments | Can peaceful separation and negotiated exchange remain stable? |

## Limits
- **AI citizens are not people.** A [2025 review](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12627210/) calls validation the central challenge for this kind of simulation. Believable behavior is not evidence of accuracy.
- **AI models may repeat familiar stories** about dictators, markets or revolutions instead of reacting to the town.
- **Traditions are not rule lists.** They are lived, argued over and changing. A few rules can only capture a small part.
- **A town is not a country.** People know each other, and there are no large parties, armies or global markets.
- **Good uses:** exploring ideas, finding loopholes in rules, generating hypotheses, teaching and storytelling.
- **Bad use:** claiming that a real policy or doctrine has been proved right or wrong.

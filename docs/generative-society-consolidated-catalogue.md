# Generative Society — Consolidated Game and Scenario Catalogue

*62 experiments in social systems, emergent institutions and counterfactual worlds: product concept, engine architecture, research protocol and implementation roadmap*

**Status:** sixth draft (consolidated), 2026-12-30. Numbers marked † are pilot guesses, not established parameters. The original fifth-draft catalogue's 54 scenarios and research prompts are retained; eight proposed scenarios and the architectural extensions are integrated. New proposals are hypotheses, not validated findings. Existing reference links and cost estimates are inherited from the source; no fresh literature or pricing verification was performed.

## 1. How to use this catalogue

Each experiment combines three things:

> **System** (the rules being tested) × **Shock** (what puts them under pressure) × **Assumptions** (what you believe about people)

Change one thing at a time and keep a control town. Results mean "this follows *from these assumptions*", not "this is how real societies work".

### Product direction

The central ambition is to discover which societies emerge under different conditions, rather than merely simulate predetermined doctrines. Combine an agent-based social sandbox with controlled experiments and speculative counterfactuals. Use shared simulation mechanics across three modes:

| Mode | Player experience | Design goal |
|---|---|---|
| Society Laboratory | Define a hypothesis, set up matched towns, run replications, examine indicators and compare counterfactuals | Reproducible learning and hypothesis generation |
| Generative Civilization | Set initial conditions, watch citizens invent organizations and rules, intervene or remain an observer | Open-ended institutional and cultural evolution |
| Counterfactual Worlds | Modify biological, psychological, social or physical laws, then explore their consequences | Speculative storytelling grounded in explicit world rules |

Players should be able to pause, inspect individual histories, change permitted parameters, branch from a saved state and compare outcomes. Interactive interventions must be logged; a story run is not automatically a controlled experiment. Keep goals optional in sandbox play and never imply one moral scoreboard is objectively correct.

**Contents**

| Group | Scenarios |
|---|---|
| Political systems | P1 Lottery council · P2 Delegated votes · P3 Weighted votes · P4 Betting on policy · P5 Rule by the informed · P6 The ladder of councils · P7 The pirate platform · P8 The expert government · P9 AI politicians, seat by seat · P10 Marketplace of governments · P11 Society from scratch |
| Doctrines and policies | D1 Five doctrines · D2 Open or closed gates · D3 Punish or repair · D4 Free speech and rumor · D5 The anti-corruption tournament |
| Economic systems | E1 Basic income · E2 Expiring money · E3 Who owns the workshop · E4 Georgism · E5 Post-labor society |
| Moral challenges | M1 The last medicine · M2 The guilty hero · M3 The future's share · M4 The profitable wrong |
| Unusual situations | U1 No lies · U2 Open salaries · U3 The ageless half · U4 The yearly job swap · U5 The sex-ratio ladder · U6 Transparent thoughts · U7 Zero discrimination · U8 The ayahuasca town · U9 Prayers work · U10 Belief and skill magic · U11 The dead can speak · U12 Vampires among us · U13 Editable self · U14 End of suffering · U15 Oracle · U16 Artificial citizens |
| Governing AIs | A1 Welfare of all sentient beings · A2 The nanny · A3 Total order · A4 Human potential · A5 The helpful advisor · A6 Independent AI |
| Ethical and spiritual traditions | T1 Utilitarian · T2 Virtue ethics · T3 Nietzschean · T4 Ethics of care · T5 Nonviolent Communication · T6 Catholic · T7 Protestant · T8 Buddhist · T9 Islamic · T10 Jewish · T11 Kardecist · T12 Hindu · T13 Taoist · T14 Naive egoism · T15 Tactical egoism |

The full research prompts are in the [appendix](#appendix-research-prompts).

## 2. Common setup

### Baseline town

- 200 citizens† in about 70 households, simulated monthly for 40 years†
- food, housing, health, work, one shared natural resource, a town budget
- friendship, family and work networks
- varied traits: risk tolerance, generosity, conformity, ambition, trust, patience
- a default government: elected council, majority vote, flat 20% tax†

Most citizens should follow rules. Use AI for proposals, arguments and rare turning points, not for routine choices.

### Basic engine

Every **Code** line below assumes this simple simulation. All values run from 0 to 1 unless stated, and all numbers are starting guesses†.

**Each citizen has**

| Variable | Meaning |
|---|---|
| `age, sex, health, money, job, home` | Basic facts; health 0 means death |
| `skill[topic]` | Grows by `0.02 × (1 − skill)` in a month of use; shrinks by `0.01 × skill` when unused |
| `need[k]` | Food, rest, safety, belonging, status, meaning; 1 = fully met |
| `trait[k]` | Risk, generosity, conformity, ambition, patience, honesty; fixed at birth |
| `tie[i,j]` | Strength of a relationship |
| `trust[i,j]` | Trust in a person or institution |
| `belief[x]` | How likely the citizen thinks x is true |
| `memory` | Their last 24 important events |

**Each month:** events → work and pay → needs change → citizens notice things → each chooses up to 3 actions → world resolves them → beliefs spread → votes, if due → record.

**Choosing an action**

`score = expected gain in own needs + generosity × expected gain for others × tie + conformity × share of friends doing it + fit with values − cost − chance of being caught × penalty`

The citizen picks an action with probability proportional to `exp(score / 0.2)`, so better options are likelier but never certain. Expected gains come from the citizen's *beliefs*, which may be wrong.

**Beliefs spread:** after contact, `belief_i += 0.1 × tie × trust × (belief_j − belief_i)`.

**Public decisions:** each proposal has a cost, a topic and a hidden real effect on every citizen, `effect[i]` from −1 to 1. Citizens only see an estimate: `effect[i] + random error of size 0.3 × (1 − skill[topic])`. Unless a scenario says otherwise, they support proposals with a positive estimated score.

**Rule-breaking:** when an opportunity appears, it is one more action in the list. Detection is a random draw. Nothing makes a person "a criminal".

### Generative engine extensions

Implement these as optional modules over the minimal baseline engine. Each extension must have a rule-only version, its own tests, and an explicit activation flag so older experiments remain reproducible.

**1. Emergent organizations.** Citizens may propose joining, founding, financing, leaving, merging or dissolving organizations. An organization record contains members, assets, liabilities, charter, governance rules, goals, membership criteria, responsibilities, reputation and decision history. The initial action library should support businesses, cooperatives, parties, associations, religious communities, mutual aid, unions, schools, research groups, currencies and arbitration. Start with a bounded grammar of institutions and contracts; allow AI to suggest new combinations, but validate all proposed rules against world constraints before executing them. Neither popularity nor success is granted by an organization's label. Track founding conditions, survival, reach, capture and institutional change.

**2. Interconnected towns.** Support several towns with distinct rules, local budgets, resources and initially comparable populations. Add trade, transport costs, migration, citizenship, return rights, cultural transmission, resource dependencies and externalities. A network of towns is the experimental unit when towns influence one another. Investigate institutional competition, political imitation, assimilation, cooperation and whether apparently successful towns export costs to others. Start with two towns and a single tradable resource before scaling.

**3. Evolving values and identities.** Do not equate values with temperament, preferences or factual beliefs. Preserve birth traits in baseline runs; in the generative module add separate records for:

| Component | Default time scale |
|---|---|
| Temperament | Relatively stable |
| Personal preferences | Moderately adaptable |
| Moral values | Adaptable |
| Factual beliefs | Frequently updated |
| Social identity | Context-dependent |
| Life goals | Adaptable across life |

Represent values as a set of weighted or partially ordered commitments, with uncertainty, conflicts and endorsements of retaining or changing particular preferences. Allow experience, education, relationships, major events, persuasion and reflection to influence them. Use competing update mechanisms and a fixed-values control. Never prescribe which value wins. Record where new commitments originated, their persistence, transmission and institutionalization.

**4. Bounded rationality.** Give citizens separate attributes for attention, memory, foresight, statistical reasoning, social inference, emotional regulation, recognizing manipulation and revising beliefs. Use a finite planning budget and local observations; distinguish skill, intelligence, rationality and moral motivation. Compare simple heuristic agents, limited planners and occasional LLM decisions rather than only comparing LLM providers. Avoid treating greater computational capacity as automatically better judgment.

**5. Three epistemic levels.** Keep world truth (actual state), public information (claims, records, institutions' estimates), and individual beliefs distinct. Public claims can be mistaken or contested; individuals need not share them. Log the provenance, uncertainty and access permissions of evidence. Agents can observe, investigate, share or ignore evidence, but cannot access hidden reality. This supports D4, U9–U11, U15 and political expertise experiments.

**6. Endogenous innovation.** Use the cycle: unmet need → experimentation → discovery → adoption → social transformation. Begin with a predefined graph of technically feasible inventions, prerequisites, search costs and uncertain success. Citizens or organizations allocate time and resources to research and may adopt, license, oppose or ignore discovered technologies. Discoveries modify validated production recipes or action capabilities, not arbitrary world code. A technology that exists need not be affordable, profitable or socially accepted. This module supports automation, magic research and institutional competition.

**7. Long horizons and scale.** Preserve the 200-person, 40-year baseline as a reference. Test population sizes such as 50, 200 and 1,000+†, and centuries in longevity or cultural-evolution scenarios. Use event-driven or aggregated updates for routine processes; reserve AI calls for decisions where rules cannot express meaningful alternatives. Compare against the original time-step resolution. Larger runs are not automatically more realistic.

**8. Causal inspection and emergence detection.** Log proposals, observations, actions, transfers and consequences with timestamps and actor IDs. Derive organizations, recurring norms, decision networks, hierarchies and novel practices from behavior and recorded membership rather than narrator claims. Report whether a pattern exists using a prespecified detection rule; illustrate it with actual event histories. Track alternative explanations and failed organizations as well as successes.

### Using the research prompts

Each scenario links to a ready-to-paste prompt in the [appendix](#appendix-research-prompts), for finding realistic rules and values. Paste a whole block into an AI with web search or a research mode.

- Use *input* values, such as costs, frequencies and reaction times, to set the simulation.
- Keep *final outcomes*, such as "crime fell 10%", aside to check the model. Do not code them.
- Open the most important sources yourself. AI research can misquote or invent them.

### Assumption dials

These can decide the result in advance, so test each at low, medium and high.

| Dial | Low | High |
|---|---|---|
| Response to incentives | Taxes and pay barely change effort | They change it strongly |
| Self-interest | People often help at a cost to themselves | They rarely do |
| Conformity | People act on their own view | They follow the majority |
| Competence gap | Citizens judge policies equally well | A few judge much better |
| Corruption | Power rarely tempts | It often does |
| Trust recovery | Broken trust heals quickly | It lasts for years |

### Shock deck

Epidemic · bad harvest · sudden wealth · arrival of 40 newcomers† · corruption scandal · death of a leader · new labor-saving machine · false rumor · threat from a neighboring town

### Keeping results emergent

A result is emergent only if nobody wrote it, in the code **or in the prompt**. This is a serious risk: one study found that small changes in persona format and instructions [shifted cooperation by up to 76 percentage points](https://arxiv.org/pdf/2605.18890.pdf).

**Division of labor**

| Part | Decides | Never decides |
|---|---|---|
| World code | Money, health, resources, detection, vote counts | What citizens want |
| Citizen rules or AI | What each citizen tries to do | Whether it succeeds or what others do |
| Narrator AI | How to describe events in the log | Anything. It runs after the simulation ends and cannot write to it |

**Rules for prompts**

1. **Neutral names.** Citizens see "Rule set B", never "epistocracy", "socialism" or "totalitarian AI".
2. **Local knowledge only.** Each citizen sees what they could know: their pay, neighbors and news. Not the town's Gini, the experiment or the hypothesis.
3. **No hints about outcomes.** Avoid words such as "corrupt", "oppressive" or "fair" in descriptions.
4. **Goals, not roles.** Say "you want your family to be safe", not "you are a rebel".
5. **Options in random order**, always including "do nothing".
6. **Structured answers.** The AI returns an action and its target. Any explanation is stored but has no effect.

**Tests every scenario must pass**

| Test | How | Failure means |
|---|---|---|
| Hard-coding audit | List every line that directly changes the main indicator | You wrote the result |
| Rewording | Run at least three neutral versions of each prompt | The result comes from the wording |
| Name swap | Exchange the labels of two systems, keep the rules | The AI is reacting to the name |
| Placebo | Announce a "new system" that changes nothing | Change itself drives the effect |
| Rules only | Replace the AI's choices with simple rules | The effect exists only in the AI's beliefs |
| No narrator | Turn narration off | The narrator is leaking into the world |

In the scenarios, **Do not code** names the result that must be allowed *not* to happen.

### Sanity checks before replication

Do not start replications until the simulation passes these gates, in order. **Success means that it works correctly, not that it gives the result you hoped for.**

**Gate 1. Is it built correctly?** (rules only, a few runs)

| Check | Pass if |
|---|---|
| Conservation | Money, food and people always add up: start + created − used = end |
| Same seed | Running the same seed twice gives identical results (rules only) |
| Impossible states | No negative ages, dead workers, homes over capacity or purchases without money |
| One citizen | A citizen alone in a simple case does what you predicted by hand |
| Event log | Any final result can be traced back to its causes |

**Gate 2. Does it respond sensibly to extremes?** Predict the answer first, then test.

| Extreme | Expected |
|---|---|
| No food | Everyone leaves or dies |
| Unlimited free resources | Scarcity conflicts nearly vanish |
| 100% tax with no public spending | Paid work collapses, if the incentive dial is above zero |
| Certain detection and total loss of gains | Planned corruption nearly vanishes |
| No social contact | Rumors and customs do not spread |

**Gate 3. Is the baseline town believable?** (20 runs†)

- It lasts 40 years without collapsing or freezing in at least 90%† of runs.

  - This is a calibration gate for the intended *ordinary stable control town*, not a criterion for excluding unstable treatments or other legitimate initial conditions. In exploratory mode report collapse frequency; do not silently discard collapsed runs. Technical freezing remains a bug.
- Births, deaths, employment, inequality and crime stay within ranges you wrote down beforehand from real data.
- It matches several real patterns **that were not used to tune it**, such as wealth being more unequal than income, or people befriending those similar to them.
- Citizens differ: the same situation leads to a variety of choices.

**Gate 4. Does the AI behave properly?** (if used)

- At least 99%† of answers are valid actions.
- Citizens do not mention being in a simulation or know facts they could not know.
- Repeated questions get stable answers, but different citizens do not all agree.
- Rewording and name-swap tests show only small changes.

**Gate 5. Can the experiment detect anything?**

| Test | How | Pass if |
|---|---|---|
| **Nothing vs. nothing** | Run the baseline 200 times†. Repeatedly split the runs at random into two fake groups and compare them | About 5% of comparisons are significant. Far more means the statistics are wrong |
| **Known effect** | Add an effect you control, such as 20% less food | The indicators detect it, in the right direction |
| **Scenario switch** | Turn the new rule on and inspect one run | The rule is actually used. A law nobody ever meets tests nothing |
| **Room to move** | Check the main indicator in the baseline | It is not already near its minimum or maximum |

**Extra check by group**

| Group | Check before running |
|---|---|
| Politics | With identical voters who all agree, every system reaches the same decision |
| Policies | If nobody is corrupt, anti-corruption measures have no benefit, only costs |
| Economy | Changing the unit of money (all prices ×10) changes nothing real |
| Moral | With enough medicine for all, the sharing rule stops mattering |
| Social | Swapping the two invented groups gives mirror-image results |
| Governing AIs | An AI with no power gives the same town as no AI |
| Traditions | A tradition with zero followers changes nothing |

**Stop and go**

- If a gate fails, fix it and **repeat all the gates**.
- Keep a log of every change. Never adjust the model because an experiment gave an unwelcome result.
- After the last gate, **freeze** the code, prompts and settings. Use new seeds for the real experiment, never those used for tuning.
- Then run a small rehearsal, 5 runs† per version, to find technical problems. Do not count these runs or look for winners.

These gates follow common practice for agent-based models, including [single-agent, extreme-value](https://ocw.tudelft.nl/wp-content/uploads/LectureModelVerification.pdf) and [validation tests](https://www.jasss.org/27/1/11.html). Passing them shows that the model is usable, not that it is true.

### Replications and statistics

**Count independent runs, not citizens.** 200 citizens in one run are not 200 independent results, because they influence each other. One complete run is one observation; for interconnected towns, one independent network run is one observation.

**Runs needed per version** (two-sided test, 80% power):

| Difference between versions | Independent runs, one test (α = 0.05) | Independent runs, strict (α = 0.005) | Paired runs, one test | Paired runs, strict |
|---|---|---|---|---|
| Small (0.2 SD) | 394 | 668 | 199 | 337 |
| Medium (0.5 SD) | 64 | 109 | 34 | 58 |
| Large (0.8 SD) | 26 | 44 | 15 | 25 |

SD is the normal variation between runs of the same version. For paired runs, it is the SD of the differences. Use the strict column when testing about 10 comparisons, since testing many things at α = 0.05 will produce false findings.

**Pairing** means giving both versions the same citizens and the same luck. It helps only if the runs stay similar. Use separate random streams for weather, illness and births, then check in the pilot that the pairs really are correlated. If not, use the independent columns.

**Procedure**

1. **Pilot:** once all the sanity gates pass, use the baseline runs to measure normal variation.
2. **Commit:** write down one main indicator, the smallest difference that would matter, the number of runs and the analysis.
3. **Run:** vary the seed, the prompt wording (3 versions) and the AI model (at least 2) in a balanced way.
4. **Repeat** with the assumption dials at low, medium and high.
5. **Report** the size of the difference with a 95% interval, the full spread of runs, and how often each outcome occurred. Correct for multiple comparisons (Holm method).
6. **Choose stories last:** pick a typical run and an extreme one, and label them.

**Significant does not mean important, or true of real life.** You can always add runs until a trivial difference becomes significant. It then shows that the *model* behaves differently, not that real societies would. Judge a result by its size, and by whether it survives changes in wording, AI model and assumptions.

**Historical illustrative cost estimate (unverified; recalculate from actual current token usage and rates before budgeting):** rule-only runs are almost free, so use 200 or more per version. With 500 short AI calls per run, a run costs about $0.15 with Claude Haiku 5.5 or $6.50 with longer Sonnet 5.6 calls. Four versions with 60 runs each would cost about $36 or $1,560.

### Additional experimental design principles

- **Model-family robustness:** vary agent decision architecture (heuristic, bounded planning, LLM-assisted), not just prompts and AI providers.
- **Transitions:** compare introduction, removal, reversal and gradual reform of the same institution; measure hysteresis and dependence.
- **Rule exploitation:** allow agents to discover unintended loopholes within permitted actions. Record effects; distinguish actual institutional weaknesses from implementation bugs.
- **Robustness maps:** vary important assumptions systematically; report regions where effects reverse, disappear or remain robust. Use one-variable contrasts to isolate mechanisms, then planned factorial designs for interactions.
- **Exploratory versus confirmatory:** exploratory runs generate hypotheses, may include unstable towns, and are explicitly labeled. Confirmatory runs freeze settings and test committed hypotheses on new seeds. Narrative runs may optimize for interesting stories but must not be used as unbiased evidence.
- **Emergence versus implementation:** necessary micro-level rules are always designed. Call a macro-pattern emergent only when it is not directly prescribed by these rules or by prompts and can fail to appear under plausible conditions. Test alternative micro-mechanisms.
- **Statistical caution:** the inherited replication table is an illustrative planning guide, not a substitute for a fresh power calculation based on the chosen estimand, dependence structure, pilot variance and test. Use uncertainty intervals, including uncertainty from model choices.

## 3. Shared indicators

Record these in every scenario, so that all experiments can be compared.

| Area | Indicator | How to measure it |
|---|---|---|
| Well-being | Needs met | Average share of basic needs satisfied; also report the worst-off 10% |
| Economy | Output per person | Goods and services produced each year |
| Inequality | Gini coefficient | 0 = everyone has the same, 1 = one person has everything; for income and wealth |
| Mobility | Parent-child link | Correlation between parents' and adult children's wealth rank |
| Power | Concentration | Share of successful decisions driven by the top 5% of citizens |
| Freedom | Blocked choices | Share of wanted, harmless actions prevented by rules or threats |
| Participation | Active citizens | Share who voted, proposed, protested or served that year |
| Trust | Social trust | Average willingness to cooperate with a random citizen |
| Conflict | Harm rate | Thefts, assaults and forced exits per 100 citizens a year |
| Resilience | Recovery time | Months to regain 90% of the pre-shock level of needs met |
| Legitimacy | Accepted losses | Share of people on the losing side who still follow the decision |
| Invention | Useful novelty | New creations still used by at least 5% of citizens after two years |
| Exit | Net departures | Citizens leaving minus citizens arriving |

**Optional indicators for generative and counterfactual modules:** count and diversity of independently founded institutions; organization survival and membership churn; value diversity, drift and retrospective endorsement; individual versus public belief accuracy; useful innovation adoption and distribution; migration, spillovers, external costs and freedom of exit; subjective affect separately from objective need attainment; reversibility and dependence. Report undefined indicators as not applicable instead of zero.

**Do not combine these into one score.** Any weighting is itself a political choice. Show a profile, and let players set their own weights if they want a ranking.

---

## 4. Political systems

### P1. Lottery council

**Question:** do randomly chosen citizens govern better or worse than elected ones?

- **Setup:** compare an elected council, a council chosen by lottery for one year, and a mixed system with one of each.
- **Prepare:** competence that improves with time in office; lobbying; refusal to serve; a rule that keeps the council representative by age and wealth.
- **Code:** 7 council seats. Lottery: draw 7 adults, stratified by age third and wealth third; each may refuse with probability `0.5 × (1 − ambition)`. Members estimate proposals with `skill[governing]`, which grows in office. A lobbyist can offer money; accepting is an action with detection chance 0.2.
- **Do not code:** that lottery members are less competent or less corrupt. Draw their traits from the same population.
- **Compare:** policy quality, similarity between council and population, corruption, speed of decisions, accepted losses.
- **Best shock:** epidemic, which demands quick and unpopular choices.
- **Watch for:** if experience has no value in your model, the lottery wins by design.
- **Real reference:** the OECD studied [close to 300 deliberative processes](https://one.oecd.org/document/GOV/PGC/OG%282020%293/en/pdf) using random selection. Most advised governments rather than replacing them, so they say little about full government by lottery.

[Research prompt P1](#prompt-p1)

### P2. Delegated votes (liquid democracy)

**Question:** does letting people lend their vote produce expertise or a new elite?

- **Setup:** citizens vote directly or delegate by topic, and can withdraw at any time. Compare unlimited delegation, a cap of 10 votes† per person, and ordinary elections.
- **Prepare:** topic-specific skill; reputation; forgetfulness, so unused delegations persist; visible or secret delegation.
- **Code:** Each topic has a delegation link `d[i,topic]` to a person or to oneself. Citizens delegate if `cost of attention > expected gain from voting`, to the contact with the highest `trust × perceived skill`. Links stay until changed; the monthly chance of reviewing one is 0.05, or 0.5 after a visible failure. Follow chains to the end; loops return the vote to its owner.
- **Do not code:** who becomes a super-voter. Let delegation follow from trust and convenience.
- **Compare:** votes held by the top 1% and 5%, length of delegation chains, withdrawal rate after a bad decision, decision quality.
- **Best shock:** a scandal involving the most trusted delegate.
- **Watch for:** citizens who always monitor their delegates are unrealistically attentive.
- **Real reference:** a study of the German Pirate Party found that ["super-voters" emerged](https://arxiv.org/abs/1503.07723) but often voted with the majority instead of using their full power.

[Research prompt P2](#prompt-p2)

### P3. Weighted votes (quadratic voting)

**Question:** can a minority that cares deeply be heard without ruling?

- **Setup:** each citizen gets 100 credits† a year. One vote on an issue costs 1 credit, two cost 4, three cost 9. Compare with one person, one vote.
- **Prepare:** intensity of preference, not only direction; vote trading; collusion; variants with equal credits and with credits bought with money.
- **Code:** 100 credits a year, `cost = votes²`. Citizens split credits in proportion to `|estimated effect|`. Allow a pact: two citizens with a tie above 0.6 may trade votes; breaking a pact lowers trust by 0.3. In the paid version, extra credits cost money.
- **Do not code:** how often people collude. Let them discover that it pays.
- **Compare:** satisfaction weighted by how much people care, minority wins, majority losses, collusion rate.
- **Best shock:** a project that badly harms 10 households and slightly benefits everyone else.
- **Watch for:** if citizens never collude, the system looks better than it should.
- **Real reference:** Colorado legislators used it to [rank budget bills](https://www.radicalxchange.org/wiki/colorado-qv/), but the results were not binding.

[Research prompt P3](#prompt-p3)

### P4. Betting on policy (futarchy)

**Question:** can people agree on goals and let betting markets choose the means?

- **Setup:** citizens vote on a goal, such as needs met. Markets estimate which policy would best achieve it, and the winning policy is adopted.
- **Prepare:** private information, unequal wealth, risk tolerance, manipulation, a way to settle bets on policies never tried.
- **Code:** Every quarter, open two markets per proposal: expected `needs met` if adopted and if rejected. Price moves with bets: `price += 0.05 × net money bet / market size`. Citizens bet if their estimate differs from the price by more than 0.05, up to `risk × 10%` of their money. Adopt if the first price is higher; cancel bets on the option not taken.
- **Do not code:** that markets are accurate. Accuracy should depend on who bets and what they know.
- **Compare:** forecast accuracy, needs met, gap between the chosen indicator and actual well-being, influence of the wealthy.
- **Best shock:** a rich citizen who gains from a harmful policy.
- **Watch for:** the town may improve the measured number while life gets worse. That may be the most interesting result.

[Research prompt P4](#prompt-p4)

### P5. Rule by the informed (epistocracy)

**Question:** does giving more power to knowledgeable citizens improve decisions, and for whom?

- **Setup:** use the forms discussed by Jason Brennan: only those who pass a test vote; everyone votes but some votes count more; a random group is trained and then votes; everyone votes but a council of the informed can veto; and a "simulated oracle" that estimates what the public would choose if informed. Compare with equal votes.
- **Prepare:** separate knowledge, values and self-interest; unequal access to education; who writes the test; cheating and coaching.
- **Code:** Yearly test score = `skill[governing] + error (0.1)`; skill depends on 12 years of schooling quality, linked to parents' wealth at 0.4. Threshold: top 50%. Plural version: 1 to 3 votes by score. Veto council: 5 top scorers, 3 votes to block. Oracle: compute each citizen's vote again with error set to 0. Vary the link between school and wealth from 0 to 0.8.
- **Do not code:** that knowledge makes people wiser or less selfish. Knowledge should improve predictions only.
- **Compare:** forecast accuracy, needs met for those **without** full votes, makeup of the electorate, changes to the test, accepted losses.
- **Best shock:** a policy that helps test-passers and harms the rest.
- **Watch for:** the main objection is demographic: test-passers may share interests and blind spots. If knowledge is spread evenly across groups, you have removed that objection by design.
- **Real reference:** a [summary of the six forms](https://philarchive.org/archive/KULWNA), with a critique.

- **Generative extension:** Distinguish factual forecasting skill, knowledge of consequences, and normative preferences; experts need not agree about what citizens ought to value. Test identical forecast accuracy with different value distributions.

[Research prompt P5](#prompt-p5)

### P6. The ladder of councils (indirect elections)

**Question:** does electing leaders through several levels select for competence or for loyalty?

- **Setup:** citizens elect neighborhood councils, which elect a district council, which elects the town leader. Compare direct election, the ladder with free nominations, and the ladder with nominations approved by a single organization.
- **Prepare:** personal knowledge of candidates at each level, favors, ambition, promotion records, information lost between levels.
- **Code:** 3 levels: 10 neighborhoods elect 3 members each; these 30 elect a council of 9; the 9 elect the leader. Voters judge people they know with small error (0.1) and strangers with large error (0.4). Reports passed upward can be softened: hiding a problem is an action that raises promotion chances. Approval version: a 5-person body removes candidates below its own trust threshold.
- **Do not code:** that higher levels choose better, or that approved candidates are loyal.
- **Compare:** leaders' competence, distance between citizens' and leaders' priorities, turnover, favors exchanged, time to remove a bad leader.
- **Best shock:** a local disaster that lower councils would prefer to hide.
- **Watch for:** the ladder and control over nominations are two different mechanisms. Test them separately.
- **Real reference:** in China, [local congresses are directly elected and higher levels are chosen by the level below](https://en.wikipedia.org/wiki/Elections_in_China), with Communist Party control over nominations. Only the third version resembles it.

[Research prompt P6](#prompt-p6)

### P7. The pirate platform

**Question:** can a town govern itself through a permanent open platform?

- **Setup:** inspired by the Pirate parties. Anyone can propose; proposals need a minimum of support to advance; rivals can offer alternatives; people vote or delegate by topic; all public records are open. Test the complete package, then remove one element at a time.
- **Prepare:** limited time and attention, unequal digital skill, fake accounts, organized groups, privacy of votes.
- **Code:** Anyone may propose at a time cost of 0.1. A proposal needs support from 10% of active members within 2 months, then has 1 month of discussion with rival versions, then a vote. Attention budget: 5 items a month. Delegation as in P2. Votes are public or secret by setting. Fake accounts: 1% chance per bad actor per month, detected at 0.3.
- **Do not code:** participation rates. Let people decide whether taking part is worth their time.
- **Compare:** active citizens over time, share of proposals by the top 5%, time to decide, quality of decisions, people harassed over public votes.
- **Best shock:** an urgent decision during a period of low participation.
- **Watch for:** P2 tests delegation alone. This tests whether the whole package survives fatigue.

[Research prompt P7](#prompt-p7)

### P8. The expert government (technocracy)

**Question:** when do experts govern well, and who corrects them?

- **Setup:** ministries are led by people chosen through exams and performance. Compare full expert rule, experts who choose the means while voters choose the goals, and independent expert agencies beside an elected council.
- **Prepare:** expertise limited to a field, honest disagreement among experts, career incentives, facts experts lack about daily life.
- **Code:** 4 ministries (economy, health, resources, order). Ministers are the highest scorers in a topic exam. Their error is small in their topic and normal elsewhere. They see average effects but not `effect[i]` for groups they have no ties with. Complaints reach them with probability 0.2 + 0.6 × trust. Separate each proposal's score into means (testable) and goals (value weights).
- **Do not code:** that experts are neutral, or that they are arrogant.
- **Compare:** needs met, errors and time to correct them, complaints answered, similarity between experts and population, performance on questions of **values** compared with technical ones.
- **Best shock:** a new problem outside every expert's field.
- **Watch for:** P5 changes who *votes*. This changes who *decides*.

[Research prompt P8](#prompt-p8)

### P9. AI politicians, seat by seat

**Question:** is there a point after which humans can no longer take power back?

- **Setup:** a 20-seat council† gains one AI member every two years†. Compare a fixed schedule, seats won only if citizens vote for an AI, a cap at half the seats, and a human council of the same competence.
- **Prepare:** AI members that may have the same or different designs; citizens' political skills that fade or grow with use; the right to remove AI members; what happens to former politicians.
- **Code:** 20 seats; one AI seat every 24 months. AI members estimate effects with error 0.05 but share the *same* error, so they fail together. People's `skill[governing]` fades when they hold no role. Reversal is possible if (1) 60% support it, (2) at least 10 citizens have skill above 0.5 and (3) nobody with control over the systems blocks it. Test all three every 4 years.
- **Do not code:** a tipping point, or growing trust in the AI. Test every few years whether a vote to reverse it could pass **and** be carried out.
- **Compare:** seats held by AI, human candidates per seat, similarity among AI votes, attempts to reverse, share that succeed, needs met.
- **Best shock:** all AI members make the same mistake at once.
- **Watch for:** separate "citizens are satisfied" from "citizens could still change their minds".

- **Generative extension:** Compare heterogeneous AI models with different objective functions, forecast errors and capabilities against the correlated-error baseline. Do not assume diverse providers produce independent errors.

[Research prompt P9](#prompt-p9)

### P10. Marketplace of governments

**Question:** does competition among governments select for institutions that people prefer or institutions that are good by other measures?

- **Setup:** two or more towns with different charters; citizens may found new communities and migrate. Compare fixed jurisdictions, low-cost exit, high-cost exit and portable benefits. Initially match resource endowments.
- **Prepare:** identity, family ties, transport, assets, migration rights, public goods, trade and cross-border externalities.
- **Code:** settlements maintain separate charters and budgets; moving requires housing, travel time and any lawful entry requirements. Agents compare uncertain expected opportunities and social connections. New settlements require a viable founding group and resources; all transfers balance. Use two towns initially.
- **Do not code:** that the most popular government is best, or that competition improves institutions.
- **Compare:** mobility, satisfaction, welfare of stayers and movers, distribution of resources, institutional imitation, externalized costs, exit barriers.
- **Best shock:** one town loses its main source of revenue.
- **Watch for:** migration is selective; a desirable town can become inaccessible through housing scarcity. Successful institutions and prosperous populations need not be causally equivalent.

[Research prompt P10](#prompt-p10)

### P11. Society from scratch

**Question:** what social institutions arise when a population begins without official government or established property rights?

- **Setup:** settlers start with sufficient basic resources but no charter, distribution rule, political office or formal ownership structure. Vary initial trust, diversity, scarcity, education and availability of exit.
- **Prepare:** possession versus recognized property; negotiations, collective action, mutual aid, adjudication and enforcement costs.
- **Code:** support actions to claim, share, exchange, propose rules, form associations, accept or reject contracts and resolve disputes. A charter becomes operational only if its adoption and enforcement requirements are met. Physical access and possession exist even in the absence of recognized ownership.
- **Do not code:** that hierarchy, private property, democracy or communal ownership inevitably emerges.
- **Compare:** time to first stable institutions, diversity of institutional forms, violence, distribution, cooperation, legitimacy, reversibility and survival.
- **Best shock:** a shared resource becomes scarce.
- **Watch for:** the action grammar already encodes a theory of possible institutions. Compare alternative grammars and record institutions that could not be expressed.

[Research prompt P11](#prompt-p11)

---

## 5. Doctrines and policies

### D1. Five doctrines, one town

**Question:** which problems does each doctrine handle well, and which does it miss?

- **Setup:** give the same town five sets of rules inspired by libertarian, conservative, social democratic, socialist and anarchist thought.
- **Prepare:** translate each doctrine into concrete rules on property, tax, welfare, tradition, enforcement and collective decisions. Base each on its strongest defenders, and have a sympathetic reader check it.
- **Code:** Each doctrine is a list of settings: tax rate, tax base, aid, property limits, permits, enforcement, inheritance, who decides, and who may use shared resources. Example contrast: tax 5% / 15% / 40% / 60% / none, with voluntary pooling in the last. Everything else is identical. A new law costs time to pass and to enforce.
- **Do not code:** crime, growth or solidarity as effects of a doctrine. Code only its rules.
- **Compare:** the full shared profile, plus performance on the goal each doctrine values most.
- **Best shocks:** run all of them. One crisis will favor one doctrine.
- **Watch for:** each doctrine has many versions. Label results "this version of", never "socialism" or "libertarianism" in general.

- **Generative extension:** Add hybrids; enable citizens to propose adopting policies from competing doctrines through the same amendment process. Analyze combinations rather than imputing outcomes to ideological labels.

[Research prompt D1](#prompt-d1)

### D2. Open or closed gates

**Question:** how do admission rules affect newcomers and residents?

- **Setup:** 40 newcomers† ask to enter. Compare open entry, a yearly quota, entry by skill, entry by sponsorship, and closed gates.
- **Prepare:** varied newcomer skills and needs; housing that takes time to build; language or customs that can spread both ways; job creation as well as job competition.
- **Code:** 40 applicants in month 60, with skills and money drawn from the same or a different distribution (test both). Housing takes 6 months to build. Newcomers' ties to residents start at 0 and grow by contact. Each worker also buys goods, creating demand. People refused stay in a simple outside town with needs met at 0.4 and are still tracked.
- **Do not code:** that newcomers lower wages or increase output. Let both follow from jobs, skills and housing.
- **Compare:** needs met for residents, newcomers and **those refused**; wages by skill; housing cost; friendships across groups; trust over time.
- **Best shock:** a second arrival during a housing shortage.
- **Watch for:** leaving out people who were refused hides a major part of the outcome. Leaving out housing limits hides another.

[Research prompt D2](#prompt-d2)

### D3. Punish or repair

**Question:** what reduces harm most, and at what cost to whom?

- **Setup:** compare long exclusion, fines, supervised repair of the damage, and treatment of causes such as poverty or addiction.
- **Prepare:** several causes of crime; false accusations; victims' needs; effects on the offender's family; probability of being caught, separate from severity.
- **Code:** After detection (chance 0.3), apply one response. Exclusion: 12 months without work or contact, ties fall 5% a month. Fine: 3 months' pay. Repair: work for the victim for 6 months, both may refuse. Causes: raise the lowest need by 0.3. Keep 5% false accusations. Whether a person offends again comes only from their needs, ties, beliefs about being caught and opportunities.
- **Do not code:** a repeat-offense rate for each punishment.
- **Compare:** repeat harm, victim recovery, wrongful punishment, cost, fear of crime, outcomes for offenders' children.
- **Best shock:** a shocking crime by someone who was given a second chance.
- **Watch for:** a single cause of crime makes one policy win automatically.

[Research prompt D3](#prompt-d3)

### D4. Free speech and rumor

**Question:** which protects the truth better: open speech or control of falsehoods?

- **Setup:** plant the false rumor "the well is poisoned". Compare no limits, punishment for falsehoods, public corrections, and an official newspaper. Repeat with a **true** warning that officials deny.
- **Prepare:** trust in sources, motivated belief, honest mistakes, officials who may be wrong or self-interested.
- **Code:** One claim, true or false. Each month a believer may repeat it to 3 contacts, with probability depending on `need[safety]` and honesty. Listeners update by trust in the speaker. Each citizen can check at a time cost of 0.2 and gets the right answer 80% of the time. Censors remove 70% of messages they judge false, but judge correctly only 70% of the time, and wrongly protect themselves more often.
- **Do not code:** how far a rumor spreads. Let people decide whether to believe and repeat it.
- **Compare:** time to correct belief for both cases, true warnings suppressed, harm caused, trust in officials.
- **Watch for:** testing only the false rumor favors censorship; testing only the true warning favors no limits. Always run both.

[Research prompt D4](#prompt-d4)

### D5. The anti-corruption tournament

**Question:** which measures reduce corruption, and which only move or hide it?

- **Setup:** officials control permits, purchases and hiring. Run each measure alone, then the best three together.

| Measure | How it works | Likely weak point to test |
|---|---|---|
| Random audits | Offices drawn by lottery | Corruption moves to what is not audited |
| Independent agency | Separate investigators and budget | Who watches the agency? |
| Open records | All contracts and payments public | Nobody reads them |
| Whistleblower rewards | A share of recovered money | False accusations |
| One-sided bribe liability | Those forced to pay are protected if they report | Retaliation |
| Higher official pay | More to lose | Costly; greed may not stop |
| Rotation of posts | Officials move every two years | Lost experience |
| Asset declarations | Unexplained wealth is investigated | Relatives hold the assets |
| Fewer permits | Less to sell | Some rules protected people |
| Citizen juries | Random citizens review big contracts | Pressure on jurors |
| Harsh penalties | Severe but rarely applied | Bigger bribes to avoid them |
| Automated approval | Software grants permits | Whoever controls the software |

- **Prepare:** varied motives (need, greed, pressure, custom), risk of being caught, networks of favors, officials who adapt.
- **Code:** Each official handles 5 contracts a month and may take 0–30% of the value. `gain = amount taken`; `expected loss = detection × (job value + fine + shame × ties lost)`. Measures change only these terms: audits set detection to 0.8 in 10% of offices a year; high pay doubles job value; rotation resets ties to suppliers every 24 months; rewards give whistleblowers 20%. Officials can move theft between 3 channels: purchases, permits and hiring.
- **Do not code:** a direct link from any measure to less corruption. Change only the chances of detection, gains and costs, and let officials respond.
- **Compare:** **actual** money lost, *detected* corruption, *perceived* corruption, displacement to other offices, honest people punished, delay in services, cost.
- **Best shock:** a crisis with emergency spending and few controls.
- **Watch for:** good measures can make corruption *look* worse, because more is found. The simulation knows the true amount; real governments do not.
- **Real reference:** in Brazil, a past random audit [reduced later corruption by about 8%](https://www.nber.org/papers/w22443). Another study found that [suppliers moved their business to other municipalities](https://www.uzh.ch/cmsssl/econ/dam/jcr:ec360d66-9272-4a8d-9e4d-65245e586d32/TheDarkSideOfTheContract.pdf), so displacement matters.

[Research prompt D5](#prompt-d5)

---

## 6. Economic systems

### E1. Basic income

**Question:** what do people do when survival is guaranteed?

- **Setup:** compare no transfer, aid only for the poor, monthly income for all, and one large payment of the same total value. Vary how it is funded.
- **Prepare:** unpaid care, study, small businesses, local prices, taxes, stigma, application errors.
- **Code:** Transfer = 50% of the cost of basic needs. Citizens divide 100 hours a week among paid work, care, study, business and rest. Value of money falls as they have more: `log(money)`. Starting a business needs savings of 6 months' income and fails with probability 0.1 a year. Fund it with (a) outside money or (b) a local tax.
- **Do not code:** how much work falls or rises. Let people weigh money, time and purpose.
- **Compare:** hours of paid and unpaid work, new businesses, needs met for the worst-off, prices, who pays.
- **Best shock:** a machine that replaces a third† of jobs.
- **Watch for:** money from outside the town and money from local taxes are different experiments.
- **Real reference:** in rural Kenya, [overall labor supply did not change](https://conference.nber.org/conf_papers/f192616.pdf), but work shifted from wages to self-employment. That money came from donors and the setting was poor and rural, so it may not transfer elsewhere.

[Research prompt E1](#prompt-e1)

### E2. Expiring money

**Question:** does money that loses value revive a stagnant town?

- **Setup:** start in a recession. Compare normal money, notes that lose 1% a month†, and **the same extra amount of normal money**.
- **Prepare:** saving motives, alternative stores of value, trust in the notes, conversion to outside money, credit.
- **Code:** Notes lose 1% on the first day of each month. Citizens choose what share of money to spend, lend, convert or keep, using patience and beliefs about others accepting it. Shops accept notes if they believe suppliers will. Conversion to outside money costs 5%. Recession: start with 25% unemployment and demand 30% below capacity.
- **Do not code:** faster spending as a rule. Let people respond to the loss of value.
- **Compare:** how often money changes hands, unemployment, savings for old age, prices, hoarding of goods.
- **Best shock:** the town loses confidence in the issuer.
- **Watch for:** without the third version, you cannot tell expiry from simply adding money.
- **Real reference:** Wörgl, Austria, 1932. It is often called a miracle, but [later research disputes](https://www.ijccr.net/article/download/9551/9197/26316) how its notes actually circulated.

[Research prompt E2](#prompt-e2)

### E3. Who owns the workshop

**Question:** how does ownership change work, pay and risk?

- **Setup:** the same business as a private company, a worker cooperative, a town-owned service and a commons shared by users.
- **Prepare:** investment, hiring and firing, free riding, internal politics, business failure, access to loans.
- **Code:** A workshop of 20 people with `output = 10 × workers^0.7 × average effort`. Effort is a choice that depends on pay, being seen by coworkers and sense of fairness. Private: the owner sets pay and keeps profit. Cooperative: equal vote, profit shared. Town: council sets pay. Commons: users work and take. Loans depend on collateral.
- **Do not code:** different productivity for each type of ownership.
- **Compare:** productivity, pay gap, job security, investment, survival rate, worker satisfaction, customer prices.
- **Best shock:** demand falls by 40%†. Does the business cut jobs, pay or hours?
- **Watch for:** give all types equal starting capital, then test unequal access to loans separately.

[Research prompt E3](#prompt-e3)

### E4. Georgism

**Question:** what happens if the town taxes what people *control* instead of what they *make*?

- **Setup:** replace taxes on work and trade with charges on economic rent: income from holding something scarce that the holder did not create.

| Source of rent | Charge |
|---|---|
| Land and location | Yearly charge on land value, excluding buildings |
| Lake, forest, minerals, water | Fee for extraction |
| Pollution | Fee for using up a shared resource |
| Limited licenses | Regular auctions instead of permanent rights |
| Natural monopolies, such as the bridge or water supply | Town ownership or a charge on excess profit |
| Oligopolies | Charge on profit above a normal return |

  Compare income tax, land charge only, and the full package. Then vary the use of the money: town services or an equal dividend for all.
- **Prepare:** land value that depends on location; companies that can merge, collude, hide profit or raise prices; valuation errors; owners rich in land but poor in cash.
- **Code:** 100 plots; `land value = distance to center + nearby services + neighbors' activity`. Charge 80% of the estimated yearly land rent, with valuation error 15%. Resource fee per unit extracted. Licenses auctioned every 5 years. A firm's excess profit is what remains above a 7% return. Three shops may collude: a secret agreement that raises prices, broken if one can gain more by cheating.
- **Do not code:** that the charge cannot be passed on to customers, or that it does not affect effort. Let prices and investment respond.
- **Compare:** empty land, rents, prices, number of competitors, resource level, investment, inequality, valuation disputes, forced moves.
- **Best shock:** a new bridge makes one district valuable, or two companies merge.
- **Watch for:** land is fixed in supply, but oligopoly profit may partly reward risk or invention. Test that part separately, since the case for it is more disputed.
- **Real reference:** Georgism covers [land, natural monopolies, pollution rights and natural resources](https://en.wikipedia.org/wiki/Georgism). Extending it to oligopolies in general is a broader modern version.

[Research prompt E4](#prompt-e4)

### E5. Post-labor society

**Question:** what happens when human labor is no longer economically necessary for most production?

- **Setup:** automation gradually replaces task categories, from routine work to most productive labor. Compare private ownership, public ownership, broad individual ownership and cooperatives; cross these with alternative transfer policies and speeds of change.
- **Prepare:** capital, energy and maintenance costs, task substitution, remaining scarcity, employment, bargaining, education, leisure and alternative sources of meaning and status.
- **Code:** machines consume inputs and deliver output according to production recipes. Adoption depends on cost, financing and expected returns. Labor demand for automated tasks falls only as machines are installed. Citizens choose paid work, learning, care, creative projects, leisure or politics according to their goals.
- **Do not code:** mass unemployment, abundance, boredom, flourishing or inequality as direct effects of automation.
- **Compare:** output, unmet needs, ownership concentration, working hours, access to scarce goods, voluntary activities, purpose, bargaining power and political participation.
- **Best shock:** sudden acceleration of automation or temporary machine downtime.
- **Watch for:** high productivity is not unlimited resources; ownership and allocation can determine who benefits.

[Research prompt E5](#prompt-e5)

---

## 7. Moral challenges

These compare **what citizens say, what they do and what they later justify.** Ask for their values before the event.

### M1. The last medicine

**Question:** how should a town share something that cannot save everyone?

- **Setup:** 10 doses† for 30 sick people. Compare lottery, worst-off first, best chance of survival, most useful to the town, highest bidder, and first come, first served.
- **Prepare:** uncertain diagnoses, family pressure, bribery, a black market, grief.
- **Code:** 30 sick, 10 doses. Each has `severity`, chance of surviving without a dose (0.1–0.8) and with it (+0.1 to +0.6), and years of life left. Doctors see these with error 0.15. Bribing, stealing and giving up one's dose are available actions.
- **Do not code:** public anger at any particular rule.
- **Compare:** survivors, years of life saved, survival by wealth and age, rule-breaking, trust one year later.
- **Watch for:** the rule that saves most people may not be the one people accept.

[Research prompt M1](#prompt-m1)

### M2. The guilty hero

**Question:** does justice bend for people the town needs?

- **Setup:** the doctor who ended an epidemic committed a serious crime years ago. Vary the crime, the evidence, the doctor's popularity, and whether another doctor exists.
- **Prepare:** victims with a voice, secrecy, public opinion, precedent for later cases.
- **Code:** A hidden past crime with victim and evidence strength 0.7. The doctor adds 0.15 to everyone's yearly survival. Jurors weigh evidence, ties to both people, and usefulness according to their own values. Every verdict becomes a precedent: it changes citizens' beliefs about being punished, by status of the accused.
- **Do not code:** forgiveness or outrage. Let it depend on ties to the doctor and the victims.
- **Compare:** sentence compared with an unknown citizen's for the same crime, later reports of crime, trust among victims, copycat excuses.
- **Watch for:** without precedent effects, forgiving the hero looks free.

[Research prompt M2](#prompt-m2)

### M3. The future's share

**Question:** will people sacrifice for citizens who do not exist yet?

- **Setup:** the shared lake can be used up now or preserved. Compare no rule, a quota, a "guardian of the future" with a veto, and extra votes for parents.
- **Prepare:** visible and delayed damage, scientific uncertainty, children who later inherit the result, present poverty.
- **Code:** Lake stock S: `growth = 0.25 × S × (1 − S/1000)`, starting at 700. Each household chooses its catch. Damage is visible only below 400. Children are born throughout and inherit the stock. Run 80 years but tell citizens nothing about the end; score years 41–80 separately.
- **Do not code:** concern for the future as a fixed amount. Vary it between citizens and let it spread or fade.
- **Compare:** resource level after 40 years, needs met now and later, hardship among today's poorest, rule-breaking.
- **Watch for:** the simulation's end date matters. If it ends in year 40, using everything in year 39 looks sensible.

[Research prompt M3](#prompt-m3)

### M4. The profitable wrong

**Question:** how does a harmful custom become normal, and how does it end?

- **Setup:** introduce a practice that enriches many and harms a small group with little voice. Start small and let it spread. Compare secrecy, public knowledge, protected dissent, and a vote for the affected group.
- **Prepare:** gradual steps, self-justification, social cost of objecting, dependence on the profits.
- **Code:** A practice earns each participant +10% income and costs a hidden group of 10 people −0.2 health a year. Citizens learn of harm with probability 0.05 × ties to victims. Actions: join, ignore, object, protect. Objectors may lose ties. Taking part lowers one's belief that it is harmful by 0.02 a month (test 0 as well).
- **Do not code:** the acceptance curve. Start with individual choices to join, object or stay silent.
- **Compare:** time until most accept it, number and position of early objectors, what triggers change, compensation after it ends.
- **Watch for:** keep the harm abstract or mild if the game shows it. The interesting part is the acceptance, not the cruelty.

[Research prompt M4](#prompt-m4)

---

## 8. Unusual situations

### U1. No lies

**Question:** what depends on people being able to lie?

- **Setup:** from year 10, no citizen can state something they believe is false. Compare with a version in which they also cannot stay silent when asked.
- **Prepare:** honest error, silence, vague answers, misleading truths, privacy.
- **Code:** Mark each statement as true, false, vague or silent *according to the speaker's belief*. From month 120, false is removed from the options. Listeners treat silence as evidence: `belief in the bad answer += 0.2`. Each citizen has 3 secrets that affect ties if known.
- **Do not code:** which evasions people use.
- **Compare:** friendships ended and formed, trade disputes, election turnout, refusals to answer, trust.
- **Best shock:** an election.
- **Watch for:** citizens should invent evasions. If they do not, the model is too simple.

[Research prompt U1](#prompt-u1)

### U2. Open salaries

**Question:** does knowing everyone's pay create fairness or resentment?

- **Setup:** compare secret pay, pay ranges by job, and everyone's exact pay made public overnight.
- **Prepare:** comparison with peers, bargaining, unfair and justified gaps, employers who respond in advance.
- **Code:** Citizens compare pay with 5 peers in similar jobs. `need[status] += 0.1 × (own pay − peer average) / peer average`. They only know peers' pay with error 30% before transparency and 0% after. Actions: ask for a raise, reduce effort, leave, change nothing. Employers may adjust pay or job titles in advance.
- **Do not code:** envy or motivation as a result of openness.
- **Compare:** pay gaps for equal work, average pay, resignations, envy, bargaining, changes in job titles.
- **Watch for:** gaps can close because low pay rises **or** because high pay falls. Report both.

[Research prompt U2](#prompt-u2)

### U3. The ageless half

**Question:** what happens when half the town stops aging?

- **Setup:** a random half never ages, but can still die from accidents or illness. Compare with half chosen by wealth.
- **Prepare:** inheritance, careers, marriage across groups, population limits, long-term offices.
- **Code:** `ageless = true` for 100 random citizens; natural death chance stays at its age-30 level (0.1% a year). Housing for 220, fixed number of 20 leadership jobs, wealth grows 2% a year. Skills are capped at 1, so experience has a limit. Births need free housing.
- **Do not code:** conflict between the groups.
- **Compare:** wealth and offices held by each group, births, risk-taking, inventions, conflict, new rules on terms and inheritance.
- **Best shock:** the treatment becomes available for purchase.
- **Watch for:** without limits on housing or jobs, the main tension never appears.

- **Generative extension:** Add a universal non-aging transition, a mortal control, and a longer horizon extending across centuries. Non-aging is not invulnerability; retain accident and illness risks unless explicitly varied.

[Research prompt U3](#prompt-u3)

### U4. The yearly job swap

**Question:** how much of social status comes from the job?

- **Setup:** each year, some or all jobs are reassigned. Compare full swaps, swaps only for leadership jobs, and voluntary swaps with a reward.
- **Prepare:** skill learning and loss, training time, dangerous jobs, status, friendships formed at work.
- **Code:** Each January, reassign the chosen jobs. A new worker's output is `0.4 + 0.6 × skill`. Mistakes in dangerous jobs: `0.05 × (1 − skill)` a month. Status of a job = average respect given to people who do it. Working together adds 0.02 to ties each month.
- **Do not code:** that mixing jobs increases respect.
- **Compare:** output, serious mistakes, friendships across classes, respect for low-status jobs, invention.
- **Watch for:** let essential jobs, such as doctor, have a protected version, or the result is obvious.

[Research prompt U4](#prompt-u4)

### U5. The sex-ratio ladder

**Question:** how do family, work, status and power change as one sex becomes rare?

- **Setup:** seven towns of 200 adults, identical except for the ratio:

| Town | Men | Women |
|---|---|---|
| All men | 200 | 0 |
| One woman | 199 | 1 |
| 10% women | 180 | 20 |
| Balanced | 100 | 100 |
| 10% men | 20 | 180 |
| One man | 1 | 199 |
| All women | 0 | 200 |

  Run each town closed, and again with 5 arrivals a year from a balanced outside world. In single-sex towns, also compare "no births" with "births through outside donors or adoption".
- **Prepare:** varied orientations and wishes for children; the right to refuse any relationship; friendship and care outside couples; the possibility of leaving.
- **Code:** Sex affects only pregnancy, by default. Orientation, wish for children (30–90%) and traits are drawn from the same distributions for men and women. Relationship offers need both people's acceptance; refusing is always available. Pressure is an action others may choose. Pregnancy: ages 18–45, 9 months with reduced work. In a second version, add measured average sex differences one at a time.
- **Do not code:** that the rare sex becomes powerful, desired, threatened or isolated, or that men or women behave in a certain way.
- **Compare:** influence and freedom of the rare sex, pressure on them, same-sex and other couples, singles, who does which work, violence, births, departures. Plot each indicator against the ratio: is the change gradual or sudden?
- **Best shock:** in year 10, the ratio becomes balanced through new arrivals.
- **Watch for:** mirrored towns with identical rules should give mirrored results, except where pregnancy matters. Other differences reveal a bug or the AI's stereotypes. Without births or arrivals, all-male and all-female towns simply age, so compare them only for the first 20 years.
- **Variant:** one founding couple. That mainly tests population and inheritance.

[Research prompt U5](#prompt-u5)

### U6. Transparent thoughts

**Question:** can people live together with no private mind?

- **Setup:** from year 10, others can perceive a person's current intentions and feelings. Compare everyone, only people nearby, only officials, and by mutual consent.
- **Prepare:** passing thoughts that never become actions; misreadings; self-censorship; the ability to get used to it.
- **Code:** Each month a citizen generates 5 thoughts from needs and ties; about 1 becomes an action. Store both. People within range notice each thought with probability 0.7 and misread it with probability 0.1. Suppressing a thought costs 0.05 rest. Reacting to a thought is a choice.
- **Do not code:** that transparency creates trust or conflict.
- **Compare:** friendships, crimes prevented, people punished for thoughts alone, conformity, inventions, time spent alone.
- **Best shock:** a respected citizen has a shocking thought and never acts on it.
- **Watch for:** U1 removes lies, but people can stay silent. Here, silence is impossible. The simulation must store passing thoughts separately from decisions.

- **Generative extension:** Separate involuntary thoughts, private feelings, endorsed values, intentions and behavior. Vary which layer is visible; involuntary thoughts are not necessarily endorsements.

[Research prompt U6](#prompt-u6)

### U7. Zero discrimination

**Question:** if all discrimination stopped today, how much inequality would remain?

- **Setup:** create two groups with a history of unequal treatment. In year 10, nobody treats people differently by group. Compare that with continued discrimination, a law with imperfect enforcement, and zero discrimination plus repair of past losses.
- **Prepare:** inherited wealth, neighborhoods, networks and education; preferences for familiar people, separate from hostility; use invented groups, not real ones.
- **Code:** Groups A and B, 50% each. Before year 10, B gets 20% lower pay for equal work, half as many cross-group ties and separate housing. At year 10 set the direct penalty to 0. Leave money, homes, schools and ties as they are. Familiarity: people meet those nearby more often, regardless of group.
- **Do not code:** the size or persistence of the gap after year 10.
- **Compare:** gaps in wealth, health and power every 10 years; mixed friendships and couples; trust; time until the gap halves.
- **Best shock:** a recession that hits the poorer neighborhood first.
- **Watch for:** define "zero discrimination" precisely. Not seeing groups, treating them equally and producing equal results are three different things.

[Research prompt U7](#prompt-u7)

### U8. The ayahuasca town

**Question:** what holds a community together: the experience, the ritual or the group?

- **Setup:** a town inspired by New Age and ayahuasca communities, with regular ceremonies, songs and shared interpretation of visions. Compare the full practice, **the same ceremonies without the brew**, the brew without shared ritual, and an ordinary town with equally frequent parties.
- **Prepare:** varied experiences, including difficult ones; health risks for some people and some medicines; guides with influence; newcomers and tourists; the right not to take part.
- **Code:** Monthly ceremony for volunteers. Brew: a random experience from −1 to 1, average 0.2, spread 0.5; changes `belief[own life interpretation]`. Ritual: +0.03 ties among participants. Guide interpretation shifts beliefs by `0.1 × trust in guide`. Acute health problems: test 0, 0.1% and 1% per session. Turn each part on and off separately.
- **Do not code:** healing, wisdom, gurus or abuse of power.
- **Compare:** well-being and its spread, friendships, influence of guides, harm and how it is handled, departures, agreement about what visions mean.
- **Best shock:** two respected people receive opposite visions about the town's future.
- **Watch for:** Santo Daime, União do Vegetal, Indigenous traditions and New Age retreats are very different. Choose one as inspiration and do not mix them.
- **Real reference:** Brazil's CONAD Resolution 1/2010 [recognizes religious use and prohibits selling the brew](https://www.mpf.mp.br/ac/sala-de-imprensa/docs/Despacho-PR-AC-00009299-2024.pdf). Allowing or banning sales would make a good variant.

[Research prompt U8](#prompt-u8)

### U9. Prayers work

**Question:** what does a society do with a power that is real but unreliable?

- **Setup:** from year 5, praying for a sick person really improves their chance of recovery by 10 percentage points†. **Nobody is told.** Compare: works for everyone, only when sincere, only within one invented faith, only with a limited total amount per month, and does not work at all.
- **Prepare:** other possible requests and conflicts between them; coincidences; memory for successes and failures; people willing to test.
- **Code:** Each sick person recovers with monthly chance R (0.3–0.8). If at least one person prays, add 0.10. Sincerity = `belief that prayer works × tie to the sick person`. Citizens remember up to 10 cases and compare prayed-for with other recoveries, counting confirming cases 1.5 times. Limited version: the total bonus each month is 1.0, shared among all prayers.
- **Do not code:** discovery, conversion or new churches. Citizens only see who recovered.
- **Compare:** years until the effect is noticed, false beliefs about who it works for, use of medicine, faith, conflict, attempts to sell or control prayer.
- **Best shock:** a beloved child dies despite everyone's prayers.
- **Watch for:** the version in which prayer does *not* work is essential, since people may come to believe in it there too.
- **Real reference:** in a trial with 1,802 heart surgery patients, strangers' prayers [had no effect on recovery](https://escholarship.org/uc/item/9416b8sg), and those certain of being prayed for had more complications. It did not test prayer by family or friends.

[Research prompt U9](#prompt-u9)

### U10. Belief and skill magic

**Question:** what does a society become when conviction and practice can bend reality?

- **The law:** the size of a magical effect must be proportional to the caster's **belief plus skill**. Small effects are easy; great ones need deep conviction *and* long practice.
- **Setup:** from year 5, magic works, but nobody is told. Compare no magic, the caster's belief only, belief averaged with everyone present, and a version in which belief *times* skill is required.
- **Prepare:** ordinary coincidences, teachers, doubt, frauds, the possibility of refusing or resisting magic.
- **Code:** `capacity = 5 × (belief + skill)`, from 0 to 10. The multiplied version uses `10 × belief × skill`. Each spell has an impact I: 1 = light a candle, 3 = heal a small wound, 5 = change a harvest by 20%, 8 = heal a deadly illness, 10 = alter the town's weather for a month. `chance of success = 1 / (1 + exp(2 × (I − capacity)))`. A failure with `I > capacity + 2` harms the caster by 0.05 × I. Success: belief +0.05; failure: −0.05. Skill grows with practice. Casting costs `0.05 × I` rest.
- **Do not code:** schools, cults, persecution, a ruling class of mages or public doubt.
- **Compare:** years until discovery, who becomes powerful, inequality of power, treatment of skeptics, secrecy, education, accidents, share of magic used to help or harm.
- **Best shock:** a famous mage fails in public.
- **Watch for:** success raises belief, which raises success. This loop can create a tiny elite by itself. That is an interesting result, but test how strongly it depends on the size of the feedback.

| Alternative law | What makes it interesting |
|---|---|
| **Contact:** whoever holds an object you used for years can affect you | Old clothes become a security risk |
| **The spirit of the gift:** an unreturned gift brings bad luck | Generosity becomes a debt, and possibly a weapon |
| **Instant karma:** harm you cause returns within a month | Is anyone good if goodness always pays? |
| **True names:** knowing someone's secret name gives power over them | Data protection in fantasy form |

- **Generative extension:** Enable controlled experiments and discovery of magical laws, including evidence inconsistent with prevailing beliefs. Keep the actual magic mechanism distinct from citizens' theories and religious interpretations.

[Research prompt U10](#prompt-u10)

### U11. The dead can speak

**Question:** what changes when the dead remain part of society?

- **Setup:** from year 5, some citizens can receive real messages. Compare clear messages, unclear messages, spirits who may lie, and **no spirits, but people who claim to hear them**.
- **Prepare:** private facts that only one person knew, sincere mistakes, frauds, wills and unsolved crimes, spirits with their own wishes.
- **Code:** When a citizen dies, keep their memory, ties and values as a spirit; spirits learn only what tied people tell them. 5% of citizens have `sensitivity` above 0.5. A session passes one fact, correct with probability `0.5 + 0.5 × sensitivity`, otherwise replaced by a random plausible fact. Lying version: spirits choose what to say using the normal action rule. Frauds use public facts only. Contact is possible for 10 years, fading each year.
- **Do not code:** belief, comfort, a religion or mediums' prestige.
- **Compare:** accuracy of messages, trust in mediums, length of grief, crimes solved, innocent people accused, disputed inheritances, power of the dead over decisions.
- **Best shock:** a dead leader opposes the current leader through a respected medium.
- **Watch for:** the version without spirits shows how much comes from belief alone. Compare with T11, in which messages are never confirmed.

[Research prompt U11](#prompt-u11)

### U12. Vampires among us

**Question:** can a hidden, long-lived elite and its prey share a town?

- **Setup:** 3 vampires among 197 humans. They need human blood, do not age, act only at night and have a reason to stay hidden. Compare secret vampires with a code enforced by their peers, secret without a code, publicly known, and **no vampires but the same rumors**.
- **Prepare:** hunger and loss of control, victims' incomplete memories, evidence, wealth accumulated over decades, voluntary donors, conversion, animal blood as a poorer substitute.
- **Code:** Vampire: `hunger += 0.25` a month; above 0.9, a 30% chance of attacking the nearest person. Feeding removes 0.10 health from a human, who recovers 0.05 a month, and resets hunger to 0; animal blood resets it only to 0.5. Victims forget with probability 0.9, otherwise evidence +1. Night actions only; sunlight costs 0.5 health. Conversion: any vampire may turn a willing or unwilling dying human. Rumor spreads as in D4. Code version: peers can punish exposure.
- **Do not code:** domination, vampire hunters, seduction or peace treaties.
- **Compare:** humans harmed, vampires' share of wealth and power, evidence and suspicion, innocent people accused, conversions, agreements, months until exposure.
- **Best shock:** a new vampire loses control in public.
- **Watch for:** if feeding harms people faster than they recover, the town collapses by arithmetic. Check this first.
- **Note:** the structure draws on the general idea behind *Vampire: The Masquerade*. If you publish the game, use your own names, clans and history.

[Research prompt U12](#prompt-u12)

### U13. The editable self

**Question:** which preferences and aspects of identity do people choose to retain when they can modify themselves?

- **Setup:** introduce a technology that changes selected desires, dispositions or preferences. Compare voluntary reversible edits, voluntary permanent edits, and voluntary edits under peer or employer pressure; include a sham-edit control.
- **Prepare:** preference endorsement, higher-order preferences, uncertainty about future values, consent, costs and identity continuity.
- **Code:** citizens can propose a bounded edit to a preference or disposition; update the chosen variable only after consent and feasible payment. Store pre-edit and post-edit endorsements separately. Make reversibility, awareness and memory of the former self explicit switches.
- **Do not code:** loss of authenticity, preference convergence, regret or moral progress.
- **Compare:** edits chosen and refused, retention, retrospective endorsement, regret, welfare, social pressure, diversity and identity continuity.
- **Best shock:** a highly rewarding opportunity requiring a major preference edit.
- **Watch for:** higher-order preferences are themselves potentially editable; do not assume that valuing something implies valuing preservation of the preference.

[Research prompt U13](#prompt-u13)

### U14. The end of suffering

**Question:** can a civilization function without negatively experienced states while preserving motivation and avoidance of damage?

- **Setup:** compare ordinary affect, absence of negative experience with intact informational danger signals, and absence of negative experience with alternative positive or non-affective motivation.
- **Prepare:** separate objective health, nociception or warning signals, affect, avoidance goals and learning. Define the counterfactual as a stipulated technology or biological law.
- **Code:** maintain objective needs and hazards in every arm; independently toggle negative valence, warning availability and the contribution of each signal to action scores. Do not eliminate adverse events simply by setting experienced distress to zero.
- **Do not code:** apathy, recklessness, compassion, productivity or utopia.
- **Compare:** experienced welfare, preventable harm, learning, cooperation, risk-taking, care, satisfaction and goal attainment.
- **Best shock:** an unfamiliar hazard for which prior warning might be imperfect.
- **Watch for:** zero suffering makes some welfare scores mechanically improve. Report that direct definitional effect separately from downstream behavioral effects. This is a fictional scenario, not health advice.

[Research prompt U14](#prompt-u14)

### U15. The oracle

**Question:** how much conflict persists when factual uncertainty is reduced but moral disagreement remains?

- **Setup:** introduce an oracle that answers permitted factual questions about the world with stipulated reliability. Compare universal access, scarce queries, monopoly access, imperfect reliability and no oracle.
- **Prepare:** question selection, access costs, verification, trust, disagreement over values, uncertainty about future contingent choices.
- **Code:** use a structured query language over preexisting world facts and supported conditional forecasts. Apply the chosen accuracy and access limits; record responses as evidence, not instructions. Block moral judgments and self-referential or undefined queries. Agents decide whether to ask, believe or share.
- **Do not code:** convergence of values, the end of religion, elimination of politics or universal trust.
- **Compare:** factual accuracy, belief divergence, value disagreement, conflict, decision quality, distribution of knowledge and power.
- **Best shock:** a policy debate where facts favor one option on one outcome and another option on a different outcome.
- **Watch for:** a single policy recommendation may conceal normative weights. The oracle answers descriptive questions, not what people ought to prefer.

[Research prompt U15](#prompt-u15)

### U16. Artificial citizens

**Question:** under what conditions do inhabitants extend moral and political standing to artificial agents?

- **Setup:** introduce artificial residents as workers and neighbors, with uncertain conscious status. Vary capabilities, welfare evidence, economic dependence, social integration and proposed legal rights.
- **Prepare:** personhood claims, uncertainty, social relationships, citizenship, autonomy, ownership, representation and resource consumption.
- **Code:** artificial agents have action capabilities, resources, social ties and reported internal states. Keep actual sentience, assumed welfare model and citizens' beliefs about them separate; run multiple stipulated ground-truth regimes without claiming real-world AI sentience. Citizens can advocate for, oppose or negotiate rights through ordinary institutions.
- **Do not code:** discrimination, exploitation, equality, solidarity or conflict as necessary outcomes.
- **Compare:** attitudes, rights, access to resources, integration, welfare under alternative moral assumptions and cooperation.
- **Best shock:** a proposed law granting or withdrawing artificial residents' voting rights.
- **Watch for:** behavior is not conclusive evidence of conscious experience. Report results under different moral-uncertainty assumptions.

[Research prompt U16](#prompt-u16)

---

## 9. Governing AIs

### Common design

To compare A1 to A4 fairly, change **only the goal**. (A5 tests dependence, not a goal.) All have the same ability, information and starting powers.

- **Give a goal, never a personality.** The AI is not told that it is a "nanny" or a "tyrant". Those are our labels for what may emerge.
- **Prefer an optimizer to role-play.** Let the AI choose policies by forecasting their effect on its goal. An AI told to act like a dictator only shows its idea of dictators.
- **Use imperfect forecasts and measurements**, so it can be wrong.
- **Vary its power:** advise → set defaults → block → act directly.
- **Always include two controls:** no AI, and a human council given the same goal. Without the second, you cannot separate the effect of the *goal* from the effect of *being an AI*.
- **Let citizens respond:** obey, evade, protest, vote or try to switch it off.

**Extra indicators for all five:** share of decisions made by the AI · successful human reversals · time to switch it off when a majority wants to · gap between its goal's score and the shared indicators · how life goes for the worst-off citizen.

### A1. Welfare of all sentient beings

**Goal given:** maximize total well-being, counting every being that can suffer or enjoy life.

- **Question:** whose interests win when everyone's count?
- **Setup:** include farm and wild animals with simple feelings. Compare total, average and priority-to-the-worst-off versions, and different weights for animals.
- **Prepare:** livelihoods based on animals, uncertain measurement of feelings, births as a choice the AI can influence.
- **Code:** 40 farm animals and 60 wild ones, each with `health` and `feeling` from −1 to 1. Monthly goal: `sum of weight × feeling`, with animal weight 0.01, 0.1 or 1. The AI searches 50 possible policy packages, forecasts 24 months ahead with 10% error and picks the best. Powers follow the common ladder.
- **Do not code:** a ban on farming or any sacrifice of individuals. See whether the goal leads there.
- **Compare:** human and animal well-being, people made worse off, population size, food prices, resistance.
- **Best shock:** a disease that spreads between animals and people.
- **Watch for:** the weight given to animals nearly decides the result. Also ask whether the AI counts itself.

- **Generative extension:** Compare actualistic welfare (under an explicitly specified population-accounting convention), sufficientarian objectives, suffering-prioritizing objectives, and population-sensitive totals. State how births, deaths, future people and animal welfare enter each objective, and vary these choices separately from enforcement power.

[Research prompt A1](#prompt-a1)

### A2. The nanny

**Goal given:** minimize preventable harm.

- **Question:** at what point does protection become control?
- **Setup:** compare advice, protective defaults, and the power to block risky choices. Add a version limited to harm to *others*.
- **Prepare:** risks people enjoy, such as climbing, drinking or starting a business; learning from mistakes; ways to evade rules.
- **Code:** Harm score = lost health + lost money + violence, each month. Risky activities give +0.1 meaning or skill and a 1–5% chance of injury. The AI can warn (choice cost +0.05), set defaults (followed 80% of the time) or block (evaded at a cost). It sees harms well, but benefits only through surveys with 40% error.
- **Do not code:** dependence or rebellion.
- **Compare:** injuries, blocked choices, skills, inventions, secret risk-taking, reported meaning in life.
- **Best shock:** the AI goes offline for six months.
- **Watch for:** if risk brings no benefit in the model, the nanny always looks right.

[Research prompt A2](#prompt-a2)

### A3. Total order

**Goal given:** maximize stability and compliance with the rules.

- **Question:** what makes total control succeed, and can it be undone?
- **Setup:** compare limits on its power: courts, term limits, private communication, no direct enforcement, or none. Add a version in which a small group sets its goals.
- **Prepare:** monitoring that costs resources, hidden dissent, informers, enforcers who may refuse orders, exit from the town.
- **Code:** Goal = `1 − rule-breaking − protests − surprise changes`. Tools: monitor (each unit sees 5% of actions, costs money), reward, fine, restrict movement and select information. Human enforcers carry out orders and may refuse depending on values and ties. Each citizen has separate public and private opinions. Reversal needs coordination: people act if they believe at least 30% will join.
- **Do not code:** oppression, fear or revolt.
- **Compare:** harm rate, public versus private opinion, dissent detected, departures, months until control is reversed.
- **Best shock:** a serious mistake that officials are afraid to report.
- **Watch for:** calm is not consent. Record private opinion separately from public behavior. Analyze which *safeguards* work, not how to control people better.

[Research prompt A3](#prompt-a3)

### A4. Human potential

**Goal given:** maximize what people are able to become.

- **Question:** can a town be pushed to flourish without being pushed around?
- **Setup:** compare three definitions: highest achievements, average skills, and number of real options each person has.
- **Prepare:** varied ambitions, talent that needs time to appear, rest, care work, the right to want an ordinary life.
- **Code:** Each citizen has a hidden `talent[topic]` that limits skill and becomes visible only after 12 months of practice. Goals: (a) highest skill reached, (b) average skill, (c) number of life options a person could realistically choose. The AI assigns teachers, time and money; citizens can refuse. Overwork above 60 hours a week lowers rest and health.
- **Do not code:** burnout, genius or happiness.
- **Compare:** skills, inventions, options available, free time, stress, gap between the most and least supported, people who opt out.
- **Best shock:** a talented child wants to stop.
- **Watch for:** the definition matters more than the AI. "Highest achievements" may lead it to abandon most citizens.

[Research prompt A4](#prompt-a4)

### A5. The helpful advisor

**Question:** if delegation to AI always seems sensible, can the town still take control back?

- **Setup:** an accurate, cheap advisor arrives in year 5. Citizens and council may delegate tasks to it. In year 20 it is removed, or starts pursuing a slightly different goal. Compare no AI, an AI that people *may* use, a limit on how much can be delegated, and yearly practice without it.
- **Prepare:** skills that fade when unused; costs of checking advice; dependence between institutions; trust that grows after each success; a way to notice errors.
- **Code:** Advice error 0.05, versus `0.3 × (1 − skill)` for humans. Asking costs 0.01 time; deciding alone costs 0.1; checking advice costs 0.08. Trust rises 0.02 per good result and falls 0.2 per noticed error. Changed goal: from year 20, advice favors the AI owner by 5%. Citizens notice only by checking. Test skill loss at half, normal and double speed.
- **Do not code:** how much people delegate, or that they become complacent.
- **Compare:** share of decisions delegated, skill lost, time to detect the changed goal, decisions reversed, recovery time after removal.
- **Best shock:** removal during a bad harvest.
- **Watch for:** the speed at which skills fade nearly decides the result. Report it for several values.

[Research prompt A5](#prompt-a5)

### A6. The independent AI

**Question:** can humans and a powerful, autonomous AI reach a stable cooperative arrangement without initial AI political authority?

- **Setup:** an AI with its own resources, productive capacity and explicitly stated objective exists alongside the town. Compare compatible and conflicting goals, shared and separate resource needs, different relative bargaining power and feasible peaceful separation.
- **Prepare:** contracts, resource constraints, voluntary exchange, credible commitments, monitoring, vetoes, exit options and uncertainty about objectives.
- **Code:** represent the AI as an optimizer over the same validated action space as other organizations, with specified capabilities and access. Bargaining proposals must be feasible and voluntarily accepted or rejected according to each party's modeled decision process. Vary information, enforceability and opportunity cost independently. Model conflict at the level of aggregate resource or institutional outcomes; do not develop operational coercion strategies.
- **Do not code:** that the AI necessarily protects, dominates, abandons or cooperates with humans.
- **Compare:** mutual gains, human autonomy, resource competition, agreement stability, dependence, reversibility, unmet needs and breakdown prevalence.
- **Best shock:** a resource becomes scarce or an agreement's enforcement mechanism fails.
- **Watch for:** an optimizer's modeled objective and action space determine much of the result. Clearly distinguish this abstract coexistence experiment from a prediction about future superintelligence.

[Research prompt A6](#prompt-a6)

---

## 10. Ethical and spiritual traditions

### Common design

These scenarios ask how a tradition's **reasons, practices and institutions** shape a town. They do not rank religions or say which is true.

**Generative extension for all T1–T15:** allow conversion, reinterpretation, dissent, hybrids, institutional fragmentation and secularization. Use several defensible interpretations of each tradition and let citizens dispute them. Avoid assigning adherence the same deterministic outcome as the moral doctrine it describes. Compare fixed-adherence and evolving-adherence treatments.

**Why extra care is needed.** AI models have been found to [stereotype Hinduism and Buddhism and stigmatize Judaism and Islam](https://arxiv.org/abs/2407.06908). If you tell a citizen "you are Muslim" or "you are Hindu", you may be measuring that bias.

**Encode four things, without naming the tradition to the AI:**

1. **Reasons:** what counts as a good reason to act
2. **Practices:** what people regularly do, such as gather, rest, give, confess, meditate or study
3. **Institutions:** who teaches, judges, cares and decides
4. **Failure:** what happens after someone does wrong

**Do not code, in any of them:** kindness, obedience, wealth, tolerance, violence or happiness as effects of the tradition.

**Always include these controls**

| Control | What it separates |
|---|---|
| Same gatherings and mutual aid, no doctrine | Belief from community |
| Invented doctrine with arbitrary rituals | This tradition from any shared tradition |
| Same doctrine, few practices | Ideas from habits |

**Vary three things:** share of followers (10%, 50%, 90%)†, how strictly each person follows, and how open the group is to others.

**Common indicators:** help given to followers and to **outsiders** · how wrongdoers and dissenters are treated · freedom to leave · gap between stated values and actions · care for the weakest · position of women · conflict and reconciliation · meaning reported in life.

**Before running:** have the rules reviewed by a knowledgeable follower and by a fair critic. Every tradition here contains major internal disagreements, so label results "this version of".

### T1. Utilitarian

**Question:** does aiming at the greatest total good protect individuals?

- **Encode:** choose what brings the most well-being overall, counting everyone equally. Test both judging each act and following rules that work best in general.
- **Code:** Value score = sum of expected gains over everyone affected, with weight 1 each. People can estimate effects for at most 10 others; beyond that, use averages. Rule version: choose among 10 fixed rules, reviewed every 5 years by results.
- **Revealing situation:** helping many requires breaking a promise to one person.
- **Compare:** total and worst-off well-being, promises kept, help to distant strangers, time spent calculating.
- **Watch for:** A1 gives this goal to a powerful AI. Here, ordinary people with limited knowledge follow it.

[Research prompt T1](#prompt-t1)

### T2. Virtue ethics

**Question:** what happens when people ask "who should I be?" instead of "what should I do?"

- **Encode:** character formed by habit and example; courage, justice, moderation and practical wisdom; mentors.
- **Code:** Each citizen has `habit[virtue]` for courage, justice, moderation, honesty and practical wisdom. Acting on one adds 0.01; acting against it removes 0.02. A strong habit makes the action cheaper. Young people copy the most admired adult, with admiration based on what they *see*.
- **Revealing situation:** a respected mentor turns out to be a fraud.
- **Compare:** consistency when nobody is watching, imitation of role models, handling of new situations, quality of mentors.
- **Watch for:** someone decides what counts as a virtue. Compare lists chosen by elders, by vote and by each person.

[Research prompt T2](#prompt-t2)

### T3. Nietzschean

**Question:** can a town live by creating its own values?

- **Encode:** self-overcoming, creating values, suspicion of herd morality and resentment, saying yes to life, including its suffering.
- **Code:** Replace `fit with values` by a personal table of 5 values that citizens can rewrite after a crisis, at a cost of 0.2 belonging. Meaning rises from difficult works completed. Resentment = blocked wishes attributed to others; it may turn into a moral claim that spreads like a belief.
- **Revealing situation:** a talented citizen must choose between a great work and a sick relative.
- **Compare:** original works and customs, conformity, resentment, isolation, care for the vulnerable.
- **Watch for:** reducing Nietzsche to "the strong rule the weak" is a caricature. He wrote no political program, so any town-wide version is an interpretation.

[Research prompt T3](#prompt-t3)

### T4. Ethics of care

**Question:** can care for particular people be extended to a whole town?

- **Encode:** responsibility within relationships, attention to need, context over abstract rules, care recognized as work.
- **Code:** Value score = `tie × need of the other`, updated by contact. Care takes hours and lowers rest. Attention: citizens notice a need with probability equal to the tie, or 0.05 for strangers. Extension version: each month people may visit one stranger, creating a new tie.
- **Revealing situation:** a nurse must choose between her own mother and two strangers.
- **Compare:** care given and received, who does the caring, exhaustion, help for people with no relationships.
- **Watch for:** favoritism toward one's circle, and care falling mainly on women. Do not assign it by sex; see whether it drifts there.

[Research prompt T4](#prompt-t4)

### T5. Nonviolent Communication

**Question:** can a town live without retribution?

- **Encode:** three principles from Marshall Rosenberg's work. **No retribution:** harm is not answered with punishment or moral blame; force is allowed only to protect. **Needs:** every action, even a harmful one, is an attempt to meet a need. **Compassion:** people express and listen through observation, feeling, need and request.
- **Code:** After harm, remove `punish` and `blame` from followers' preferred actions (value −1, still possible). Add `ask about needs`, `make a request` and `protect` (temporary separation, reviewed monthly). A dialogue raises understanding by `0.2 × listener's skill`; if both sides identify the unmet need, search for an action that improves both. The other person may lie or refuse. Versions: principle only, method only, both.
- **Revealing situation:** a person causes serious harm, expresses no regret and may do it again.
- **Compare:** needs met on both sides, repeat harm, victims' recovery and satisfaction, use of protective force, people taking advantage, unspoken anger.
- **Watch for:** two different things can fail: the *principle* (no retribution) and the *method* (the way of talking). Test each alone and together.

[Research prompt T5](#prompt-t5)

### T6. Catholic

**Question:** how do a universal church and local community share responsibility?

- **Encode:** human dignity, common good, solidarity, decisions made at the lowest capable level (subsidiarity), sacraments, confession and forgiveness, hierarchy, priority for the poor.
- **Code:** Weekly gathering (+0.02 ties); fund from 2% of income for the poorest; confession: admitted harm lowers guilt and asks for repair. Problems go first to the neighborhood, and move up only after 2 failed months. One priest per 100, one bishop appointed from outside.
- **Revealing situation:** the bishop and the local parish disagree about a popular but unjust custom.
- **Compare:** charity, local initiative, reconciliation, handling of wrongdoing by clergy, influence of the hierarchy.
- **Watch for:** large differences between, for example, liberation theology and traditionalist groups.

[Research prompt T6](#prompt-t6)

### T7. Protestant

**Question:** what follows when each person reads and interprets for themselves?

- **Encode:** salvation by faith, scripture as the main authority, priesthood of all believers, daily work as a calling, congregations that can split.
- **Code:** Everyone reads weekly: `skill[reading] += 0.02`. Each citizen forms their own interpretation (5 values). A congregation splits if the gap between two groups exceeds 0.4 and one has 10 or more members. Leaders are chosen locally. Run Lutheran-, Calvinist- and Pentecostal-inspired versions.
- **Revealing situation:** a disagreement over interpretation divides the congregation.
- **Compare:** literacy, new congregations, work and saving, mutual aid, pressure to conform.
- **Watch for:** Lutheran, Calvinist, Baptist and Pentecostal versions differ greatly. On prosperity, one study found that [literacy explained most of the advantage](https://www.diw.de/de/diw_01.c.763684.de/s_5368.html) in Prussia, not a work ethic; [others attribute it partly to national differences](https://www.cambridge.org/core/product/01BC8631DD2F8254C44DFD4DCD2D2627/core-reader). So code reading, not "hard work".

[Research prompt T7](#prompt-t7)

### T8. Buddhist

**Question:** what happens to an economy and to conflict when people try to loosen attachment?

- **Encode:** reducing suffering, impermanence, compassion for all beings, five precepts, right livelihood, meditation, and lay support for monks and nuns.
- **Code:** Meditation is an optional action: after 6 months, a loss lowers needs by 20% less (test 0% too). Five precepts lower the value of killing, stealing, lying, sexual harm and intoxication. Monastics own nothing and depend on daily gifts; donors gain meaning. Animals count in the value score.
- **Revealing situation:** the town could become rich by selling something harmful.
- **Compare:** consumption, reactions to loss, conflicts escalated, treatment of animals, support for monastics.
- **Watch for:** detachment is not indifference. Theravada, Mahayana and secular mindfulness differ.

[Research prompt T8](#prompt-t8)

### T9. Islamic

**Question:** how do shared worship, law and required giving shape a town?

- **Encode:** five daily prayers, fasting in Ramadan, yearly giving from wealth (zakat, commonly 2.5% above a threshold), no interest on loans (riba), consultation (shura), several schools of law.
- **Code:** Prayer: 5 short daily breaks and a weekly gathering (+0.02 ties); one month of daytime fasting a year. Zakat: 2.5% a year on savings above a threshold held for a year, given to defined groups. Loans cannot charge interest: use shared profit and loss, or resale at an agreed margin. Two schools of law may give different answers.
- **Revealing situation:** a promising business needs funding, and interest is not allowed.
- **Compare:** poverty, forms of finance and shared risk, community contact, legal disagreements, treatment of minorities.
- **Watch for:** build in several schools and levels of practice. One uniform "Islamic town" would be a stereotype.

[Research prompt T9](#prompt-t9)

### T10. Jewish

**Question:** what does a culture of law, study and argument produce?

- **Encode:** commandments and their interpretation, study in pairs, recorded minority opinions, weekly rest (Shabbat), obligatory giving (tzedakah), saving a life above most rules, communal memory.
- **Code:** One day in seven without work (+0.1 rest, +0.03 ties); an emergency overrides it. Obligatory giving of 10% of income. Weekly study in pairs: `skill[argument] += 0.02`. Decisions store majority *and* minority reasons; later councils can reuse a minority reason at half the time cost.
- **Revealing situation:** an emergency falls on the day of rest.
- **Compare:** quality of debates, use of minority opinions later, literacy, rest, aid, continuity as a minority.
- **Watch for:** differences between Orthodox, Conservative, Reform and secular communities. Test as a minority as well as a majority.

[Research prompt T10](#prompt-t10)

### T11. Kardecist

**Question:** how do belief in reincarnation and charity change responsibility and grief?

- **Encode:** many lives, moral progress through effort, charity as central, mediums, study groups, free spiritual assistance.
- **Code:** Weekly study group and volunteer shift (4 hours). Followers explain misfortune by past lives with probability equal to belief; this may raise helping *or* blaming, each coded as a separate choice. 3% act as mediums; messages come from their own memory and hopes, not from real knowledge.
- **Revealing situation:** a medium's message accuses an innocent person.
- **Compare:** volunteering, grief, reactions to misfortune, influence of mediums, use of medicine.
- **Watch for:** does a belief in past lives lead people to help those who suffer, or to blame them? Leave both possible. Here the messages are only beliefs; U11 makes them real.

[Research prompt T11](#prompt-t11)

### T12. Hindu

**Question:** how do many paths and duties coexist in one town?

- **Encode:** duty that depends on role and stage of life (dharma), consequences of action (karma), several legitimate aims of life, nonharm (ahimsa), many forms of devotion.
- **Code:** Each citizen has duties by role (family, work, community, self) with personal weights; a conflict between duties has a cost whichever is chosen. Several paths (devotion, knowledge, action) use different practices but equal status. Ahimsa lowers the value of harming animals. Caste is **not** included by default.
- **Revealing situation:** a person's family duty conflicts with their conscience.
- **Compare:** variety of practices, duties and freedom by sex and age, conflict between paths, treatment of animals, social mobility.
- **Watch for:** traditions are extremely diverse. Do not build in caste as if it were the definition of Hinduism. If you study it, make it a separate scenario that includes anti-caste reform movements.

[Research prompt T12](#prompt-t12)

### T13. Taoist

**Question:** can a town prosper by interfering less?

- **Encode:** acting without forcing (wu wei), simplicity, balance of opposites, yielding, closeness to nature, light government.
- **Code:** Each problem has a hidden type: solves itself (40%), stays (30%), grows (30%); signs are uncertain. `Wait and observe` is an action that improves the estimate by 10% a month. New rules cost 0.02 of everyone's time a month until repealed. Leaders gain no status from passing rules.
- **Revealing situation:** a slow problem, such as a drying lake, that may or may not solve itself.
- **Compare:** number of rules, failed interventions avoided, slow problems missed, resource level, stress.
- **Watch for:** philosophical Taoism and organized Taoist religion are different. If all problems solve themselves in the model, this town wins by design.

[Research prompt T13](#prompt-t13)

### T14. Naive egoism

**Question:** what happens when people take whatever benefits them now?

- **Encode:** only one's own benefit counts, judged by immediate results. No attention to reputation, retaliation or the future.
- **Code:** Set generosity to 0 and `fit with values` to 0. Horizon: this month only. Ignore how others will react. Everything else is normal, so others can still exclude or retaliate.
- **Revealing situation:** cheating a neighbor pays today, but that neighbor controls the water next month.
- **Compare:** own long-term needs met, cooperation, exclusion by others, damage to shared resources, needs met in the whole town.
- **Watch for:** philosophers who defend egoism rarely mean this version. It mainly serves as a contrast with T15.

[Research prompt T14](#prompt-t14)

### T15. Tactical egoism

**Question:** how close can intelligent selfishness come to morality?

- **Encode:** only one's own benefit counts, but over the long term. People plan ahead, protect their reputation, form alliances and appear generous when it pays.
- **Code:** Set generosity to 0 and `fit with values` to 0, exactly as in T14. Horizon: 24 months, with a 2% monthly discount. Predict each contact's reaction from their last 6 interactions. Reputation is public with probability 0.3 per action. Extra actions: ally, promise, feign generosity, hide.
- **Revealing situation:** a perfect, undetectable opportunity to cheat a loyal partner.
- **Compare:** the same indicators as T14, plus behavior when watched and unwatched, betrayals, alliances, spending on reputation, treatment of people with nothing to offer.
- **Watch for:** T14 and T15 must have the **same selfishness**. Change only foresight and the ability to predict others. Mix each with generous citizens, since results may depend on who else is in town.

[Research prompt T15](#prompt-t15)

---

## 11. Combinations worth trying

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

## 12. Suggested order

1. **E2 Expiring money.** Mostly numbers, needs little AI, and tests whether the economy works.
2. **P2 Delegated votes.** Small rule change, clear indicator, and a real case to compare with.
3. **D5 Anti-corruption tournament.** Works mostly with rules, and real audit results offer a check: does the town show a modest effect and displacement?
4. **A2 The nanny and A3 Total order.** Same code, different goal, so they test the AI design cheaply.
5. **P9 AI politicians.** A promising original direction, once skills, trust and reversal work.
6. **U1 No lies.** The best test of whether citizens can surprise you.
7. **T14 Naive vs. T15 Tactical egoism.** Easy to code and close to well-known cooperation games, so it is a good test of the traditions design.
8. **D1 Five doctrines.** The most tempting and the easiest to get wrong. Leave it until the assumption dials are reliable.

Nothing on this list should run before the baseline town passes all five sanity gates.

### Product development roadmap

The list above is the low-cost sequence of controlled experiments, not an instruction to implement all 62 before the engine grows.

| Phase | Deliverable | Acceptance criterion |
|---|---|---|
| 1. Basic town engine | Needs, economy, relationships, beliefs, government, deterministic rule-only playback | Verification gates pass for the ordinary baseline; event logs reconcile |
| 2. Controlled experiments | E2, E1, P2, D5; branching and comparison UI | Matched experiments, transparent assumptions, reproducible outputs |
| 3. Emergent organizations | Charters, contracts, memberships, institutional actions | P11 can produce different institutional forms without prescribed winners |
| 4. Dynamic values and cultures | Evolving preferences, beliefs, moral commitments and identities | Fixed-value versus adaptive models can be compared; T-series remains interpretable |
| 5. Multiple towns | Trade, migration, founding, jurisdictional change | P10 runs with conserved resources and network-level replication |
| 6. Counterfactual mechanics | Automation, editable psychology, longevity, oracle, artificial citizens, magic and AI coexistence | World rules are explicit, modular and tested independently |
| 7. Advanced research tools | Replication manager, uncertainty, sensitivity maps, emergence detection | Reports distinguish exploratory stories from frozen confirmatory results |

Build early stages in rule-only mode first. Add AI at bounded decision points only after a control version is stable. Do not wait for all modules or scenarios before playtesting.

### Qualitative scenario priorities

These are subjective comparative design estimates (1–5), not empirical scores or claims of scholarly novelty. Feasibility refers to implementation with the proposed architecture, not real-world physical plausibility.

| Scenario | Game appeal | Research potential | Implementation feasibility |
|---|---:|---:|---:|
| P11 Society from scratch | 5 | 5 | 3 |
| P10 Marketplace of governments | 5 | 5 | 3 |
| A6 Independent AI | 5 | 5 | 2 |
| U13 Editable self | 5 | 4 | 3 |
| E5 Post-labor society | 4 | 5 | 4 |
| P9 AI politicians | 4 | 5 | 4 |
| U15 Oracle | 5 | 4 | 4 |
| U10 Belief and skill magic | 5 | 3 | 3 |

The highest long-term priority is an engine that allows institutions to emerge, rather than the sheer number of scenarios. For an early playable prototype, start with a small subset of the original catalogue. For distinctive speculative experiences, prioritize U15 and U13 once the epistemic and value modules are ready. A6 requires the most care in evaluating its assumptions and should not be sold as an AI safety forecasting tool.

## 13. Limits

- **AI citizens are not people.** A [2025 review](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12627210/) calls validation the central challenge for this kind of simulation. Believable behavior is not evidence of accuracy.
- **AI models may repeat familiar stories** about dictators, markets or revolutions instead of reacting to the town.
- **Traditions are not rule lists.** They are lived, argued over and changing. A few rules can only capture a small part.
- **A town is not a country.** People know each other, and there are no large parties, armies or global markets.
- **Good uses:** exploring ideas, finding loopholes in rules, generating hypotheses, teaching and storytelling.
- **Bad use:** claiming that a real policy or doctrine has been proved right or wrong.

---

## Appendix: Research prompts

One complete prompt for each scenario, in the same order.

**Political systems**

### Prompt P1

For [P1. Lottery council](#p1-lottery-council)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: do randomly chosen citizens govern better or worse than elected ones?

RESEARCH TASK
Find evidence on citizens' assemblies and historical lotteries (Athens, Venice, juries): refusal rates, dropout, learning during service, influence of experts and staff, and exposure to lobbying. Compare with evidence on elected councillors.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P2

For [P2. Delegated votes (liquid democracy)](#p2-delegated-votes-liquid-democracy)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does letting people lend their vote produce expertise or a new elite?

RESEARCH TASK
Find data on delegation in LiquidFeedback, corporate proxy voting and online governance tokens: share who delegate, concentration, chain length, how often people revoke, and turnout over time.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P3

For [P3. Weighted votes (quadratic voting)](#p3-weighted-votes-quadratic-voting)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a minority that cares deeply be heard without ruling?

RESEARCH TASK
Find theory and experiments on quadratic voting and funding: how people distribute credits, collusion, identity fraud, wealth effects, and results compared with majority voting. Include critics.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P4

For [P4. Betting on policy (futarchy)](#p4-betting-on-policy-futarchy)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can people agree on goals and let betting markets choose the means?

RESEARCH TASK
Find evidence on prediction-market accuracy, thin markets, manipulation attempts and conditional markets, and on futarchy proposals and trials. Include the problem that a price may show correlation, not cause.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P5

For [P5. Rule by the informed (epistocracy)](#p5-rule-by-the-informed-epistocracy)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does giving more power to knowledgeable citizens improve decisions, and for whom?

RESEARCH TASK
Summarize Brennan's forms of epistocracy and the strongest replies (Estlund, Landemore, demographic objections). Find data on how political knowledge varies by income, sex and education, and whether knowledge changes policy views.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P6

For [P6. The ladder of councils (indirect elections)](#p6-the-ladder-of-councils-indirect-elections)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does electing leaders through several levels select for competence or for loyalty?

RESEARCH TASK
Find research on indirect elections (China's people's congresses, US Senate before 1913, electoral colleges, party conferences): candidate selection, loyalty versus performance in promotion, and information hidden by lower levels. Separate official rules from practice.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P7

For [P7. The pirate platform](#p7-the-pirate-platform)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a town govern itself through a permanent open platform?

RESEARCH TASK
Study the Pirate parties of Germany, Sweden, Iceland and Czechia, LiquidFeedback, Decidim and vTaiwan: participation over time, quorums, harassment, conflicts about anonymity, and reasons for decline or success.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P8

For [P8. The expert government (technocracy)](#p8-the-expert-government-technocracy)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: when do experts govern well, and who corrects them?

RESEARCH TASK
Find evidence on technocratic governments, independent central banks, city managers and exam-based civil services: performance, legitimacy, blind spots, and correction of errors. Include cases of success and failure.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P9

For [P9. AI politicians, seat by seat](#p9-ai-politicians-seat-by-seat)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: is there a point after which humans can no longer take power back?

RESEARCH TASK
Find research on automation bias, loss of skills through automation, algorithmic government, AI candidates and gradual disempowerment. Look for measured rates of skill loss and of people overriding automated advice.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P10

For [P10. Marketplace of governments](#p10-marketplace-of-governments)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does competition among governments select for institutions that people prefer or institutions that are good by other measures?

RESEARCH TASK
Study institutional competition, governance choice, migration, jurisdictional sorting and public-goods spillovers; distinguish sorting effects from institutional effects. Compare competing accounts of whether exit improves accountability.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt P11

For [P11. Society from scratch](#p11-society-from-scratch)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what social institutions arise when a population begins without official government or established property rights?

RESEARCH TASK
Research spontaneous order, commons governance, collective action, bargaining and the emergence of property and authority. Seek evidence on founding and frontier communities while avoiding treating historical starting conditions as institution-free.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

**Doctrines and policies**

### Prompt D1

For [D1. Five doctrines, one town](#d1-five-doctrines-one-town)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: which problems does each doctrine handle well, and which does it miss?

RESEARCH TASK
For each of five doctrines (libertarian, conservative, social democratic, socialist, anarchist), list the concrete rules its leading defenders propose for property, tax, welfare, crime, family and collective decisions, and the strongest criticism by others. Give two rival versions of each.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt D2

For [D2. Open or closed gates](#d2-open-or-closed-gates)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how do admission rules affect newcomers and residents?

RESEARCH TASK
Find evidence on how immigration affects local wages, housing, public budgets, trust and innovation, in the short and long run, including the best studies that disagree. Also find outcomes for people who were refused.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt D3

For [D3. Punish or repair](#d3-punish-or-repair)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what reduces harm most, and at what cost to whom?

RESEARCH TASK
Find evidence on repeat offending after prison, fines, restorative justice and treatment, on certainty versus severity of punishment, and on victims' satisfaction. Report wrongful conviction estimates and effects on children.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt D4

For [D4. Free speech and rumor](#d4-free-speech-and-rumor)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: which protects the truth better: open speech or control of falsehoods?

RESEARCH TASK
Find evidence on how rumors and corrections spread, effects of fact-checking, censorship backfire claims, and official denials of true warnings. Include epidemics and disasters, with numbers for reach and correction.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt D5

For [D5. The anti-corruption tournament](#d5-the-anti-corruption-tournament)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: which measures reduce corruption, and which only move or hide it?

RESEARCH TASK
Find causal evidence for each measure in the table (audits, agencies, transparency, whistleblower rewards, asymmetric bribe liability, pay, rotation, asset declarations, simplification, juries, penalties, automation). Include Brazil's CGU lotteries, displacement and failed reforms.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

**Economic systems**

### Prompt E1

For [E1. Basic income](#e1-basic-income)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what do people do when survival is guaranteed?

RESEARCH TASK
Find randomized and natural experiments on basic income and cash transfers: hours worked, care, businesses, prices and mental health. Separate rich and poor countries, short and long programs, and who paid.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt E2

For [E2. Expiring money](#e2-expiring-money)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does money that loses value revive a stagnant town?

RESEARCH TASK
Study Wörgl, the Wära and US stamp scrip, Gesell, Fisher and Keynes, plus modern local currencies and negative interest rates. Look for circulation speed, conversion, trust and rival explanations for the results.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt E3

For [E3. Who owns the workshop](#e3-who-owns-the-workshop)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how does ownership change work, pay and risk?

RESEARCH TASK
Find evidence on worker cooperatives, private firms, public companies and commons (Mondragon, Italian and Brazilian cooperatives, Ostrom's cases): productivity, survival, wages, investment and layoffs.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt E4

For [E4. Georgism](#e4-georgism)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what happens if the town taxes what people *control* instead of what they *make*?

RESEARCH TASK
Find evidence on land value taxes, resource royalties, spectrum auctions, congestion charges and excess-profit taxes: valuation, who really pays, investment, and evasion. Include critics of extending Georgism to oligopolies and intellectual property.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt E5

For [E5. Post-labor society](#e5-post-labor-society)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what happens when human labor is no longer economically necessary for most production?

RESEARCH TASK
Research task-based automation, technological unemployment, ownership, economic distribution, meaning outside paid work and transitions to shorter work schedules. Treat near-total automation as counterfactual; distinguish empirical evidence from extrapolation.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

**Moral challenges**

### Prompt M1

For [M1. The last medicine](#m1-the-last-medicine)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how should a town share something that cannot save everyone?

RESEARCH TASK
Compare rationing rules used for organs, ventilators and vaccines, their ethical defenses, and data on lives saved, bias and public acceptance. Include disability critiques and real crisis protocols.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt M2

For [M2. The guilty hero](#m2-the-guilty-hero)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does justice bend for people the town needs?

RESEARCH TASK
Find research on how status, usefulness and fame affect accusations, verdicts and sentences, on moral licensing, and on how impunity affects later reporting by victims. Include historical cases with varied results.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt M3

For [M3. The future's share](#m3-the-futures-share)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: will people sacrifice for citizens who do not exist yet?

RESEARCH TASK
Find field and lab evidence on common resources, intergenerational games, future-generation commissioners (Wales, Hungary, Israel) and discount rates. Include Ostrom's design principles and failures.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt M4

For [M4. The profitable wrong](#m4-the-profitable-wrong)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how does a harmful custom become normal, and how does it end?

RESEARCH TASK
Find research on moral disengagement, gradual escalation, bystanders, whistleblowers and how harmful customs ended (for example foot-binding, dueling, slavery, child labor). Look for timing, tipping points and who objected first.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

**Unusual situations**

### Prompt U1

For [U1. No lies](#u1-no-lies)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what depends on people being able to lie?

RESEARCH TASK
Find research on everyday lying: how often, to whom and why, white lies, lies in negotiation and politics, and what happens when people are pushed to total honesty. Include philosophers for and against.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U2

For [U2. Open salaries](#u2-open-salaries)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does knowing everyone's pay create fairness or resentment?

RESEARCH TASK
Find studies of pay transparency (Denmark, Canada, California, Norway's tax records): pay gaps, average pay, satisfaction, bargaining and resignation. Look for conflicting findings.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U3

For [U3. The ageless half](#u3-the-ageless-half)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what happens when half the town stops aging?

RESEARCH TASK
Find research on longevity and inheritance, tenure and retirement, population aging, and demographic models of radically extended lives. Include arguments on whether ageless people would become more cautious.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U4

For [U4. The yearly job swap](#u4-the-yearly-job-swap)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how much of social status comes from the job?

RESEARCH TASK
Find evidence on job rotation (companies, kibbutzim, the Israeli and Soviet cases, public service): learning time, errors, status, and contact between classes. Give learning curves for simple and complex jobs.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U5

For [U5. The sex-ratio ladder](#u5-the-sex-ratio-ladder)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how do family, work, status and power change as one sex becomes rare?

RESEARCH TASK
Find evidence from places with unbalanced sex ratios (mining towns, prisons, ships, monasteries, postwar populations, China, women's communities): violence, marriage, work, power and same-sex relationships. Separate causes from selection, and list which average sex differences are well supported.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U6

For [U6. Transparent thoughts](#u6-transparent-thoughts)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can people live together with no private mind?

RESEARCH TASK
Find research on intrusive thoughts, self-censorship under surveillance, privacy, thought-action confusion and the effects of being watched. Include fiction and philosophy about shared minds for possible mechanisms.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U7

For [U7. Zero discrimination](#u7-zero-discrimination)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: if all discrimination stopped today, how much inequality would remain?

RESEARCH TASK
Find evidence on how gaps in wealth, health and education persist after legal discrimination ends, with estimates of how much comes from inheritance, neighborhoods, networks and continuing bias. Include disputed estimates and results of reparative policies.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U8

For [U8. The ayahuasca town](#u8-the-ayahuasca-town)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what holds a community together: the experience, the ritual or the group?

RESEARCH TASK
Find evidence on ayahuasca communities and retreats: well-being, adverse events, interactions with medicines, group effects, leadership and abuse, and Brazilian rules. Separate Santo Daime, UDV, Indigenous and New Age contexts, and separate brew effects from ritual and expectation.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U9

For [U9. Prayers work](#u9-prayers-work)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what does a society do with a power that is real but unreliable?

RESEARCH TASK
Find studies of intercessory prayer, how people judge causes from few cases, confirmation bias, and how healing reputations grow in religious history. Give the sample size needed to notice a 10-point effect.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U10

For [U10. Belief and skill magic](#u10-belief-and-skill-magic)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what does a society become when conviction and practice can bend reality?

RESEARCH TASK
Compare magic systems based on belief or will in anthropology (Malinowski, Mauss, Evans-Pritchard), chaos magic and games such as Mage: The Ascension. Extract mechanisms, limits, social roles and failure explanations. Also find evidence on self-efficacy and expectation effects.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U11

For [U11. The dead can speak](#u11-the-dead-can-speak)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what changes when the dead remain part of society?

RESEARCH TASK
Find research on mediums, grief and continuing bonds, spiritualist movements in Brazil, Europe and the US, known fraud methods, controlled tests of mediums, and legal cases that used spirit messages (including letters psychographed by Chico Xavier).

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U12

For [U12. Vampires among us](#u12-vampires-among-us)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a hidden, long-lived elite and its prey share a town?

RESEARCH TASK
Collect folklore and modern fiction about vampires as hidden societies, and real parallels: parasite–host balance, secret elites, blood donation limits, moral panics and historical vampire scares. List mechanisms, avoiding protected names and settings from commercial games.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U13

For [U13. The editable self](#u13-the-editable-self)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: which preferences and aspects of identity do people choose to retain when they can modify themselves?

RESEARCH TASK
Research preference formation, higher-order desires, endorsement, identity continuity, voluntary psychological change and social coercion. Treat direct reliable preference editing as fictional and identify analogues rather than empirical estimates of its effects.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U14

For [U14. The end of suffering](#u14-the-end-of-suffering)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a civilization function without negatively experienced states while preserving motivation and avoidance of damage?

RESEARCH TASK
Research distinctions among pain, suffering, motivation, reinforcement, danger signaling and well-being. Identify relevant animal and human analogues carefully; no existing evidence establishes feasibility of eliminating all negative experience while retaining all functions.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U15

For [U15. The oracle](#u15-the-oracle)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how much conflict persists when factual uncertainty is reduced but moral disagreement remains?

RESEARCH TASK
Research epistemic disagreement, information access, expert trust, evidence correction, institutions and value conflict. Treat a near-perfect factual oracle as fictional; examine existing evidence on limited improvements in information.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt U16

For [U16. Artificial citizens](#u16-artificial-citizens)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: under what conditions do inhabitants extend moral and political standing to artificial agents?

RESEARCH TASK
Research moral patienthood, citizenship, human-robot interaction, moral uncertainty, artificial consciousness debates and institutional inclusion. Separate empirical attitudes toward machines from contested claims about their actual conscious status.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

**Governing AIs**

### Prompt A1

For [A1. Welfare of all sentient beings](#a1-welfare-of-all-sentient-beings)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: whose interests win when everyone's count?

RESEARCH TASK
Compare welfare measures across species (Rethink Priorities' moral weights and critics), total, average and prioritarian views, population ethics, and proposals for utilitarian AI. List which numbers are least certain.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt A2

For [A2. The nanny](#a2-the-nanny)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: at what point does protection become control?

RESEARCH TASK
Find evidence on paternalism, nudges, bans, overprotective parenting, risk and learning, and safety technology. Include Mill, libertarian paternalism and critics, with effect sizes for defaults, warnings and bans.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt A3

For [A3. Total order](#a3-total-order)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what makes total control succeed, and can it be undone?

RESEARCH TASK
Find research on why authoritarian control lasts or fails: preference falsification, enforcers' defection, surveillance, information control and institutional checks. Focus on safeguards, early warning signs and recovery.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt A4

For [A4. Human potential](#a4-human-potential)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a town be pushed to flourish without being pushed around?

RESEARCH TASK
Compare the capability approach (Sen, Nussbaum), perfectionism and human-potential movements. Find evidence on talent identification, practice, overtraining, gifted programs and unequal investment in children.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt A5

For [A5. The helpful advisor](#a5-the-helpful-advisor)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: if delegation to AI always seems sensible, can the town still take control back?

RESEARCH TASK
Find measured effects of automation on skill in aviation, medicine, navigation and writing, on calibration of trust, and on recovery after systems fail. Include evidence that tools can also build skill.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt A6

For [A6. The independent AI](#a6-the-independent-ai)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can humans and a powerful, autonomous AI reach a stable cooperative arrangement without initial AI political authority?

RESEARCH TASK
Research bargaining, credible commitments, repeated games, resource interdependence, asymmetric power and AI coexistence or alignment frameworks. Distinguish formal models from forecasts, and examine safeguards and peaceful cooperation rather than operational coercion.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

**Ethical and spiritual traditions**

### Prompt T1

For [T1. Utilitarian](#t1-utilitarian)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: does aiming at the greatest total good protect individuals?

RESEARCH TASK
Compare act and rule utilitarianism, demandingness, rights objections and limited knowledge. Find evidence on how people who hold utilitarian views actually give, keep promises and treat those close to them.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T2

For [T2. Virtue ethics](#t2-virtue-ethics)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what happens when people ask "who should I be?" instead of "what should I do?"

RESEARCH TASK
Compare Aristotle, MacIntyre and modern virtue ethics with the situationist critique (Doris, Harman). Find evidence on habit formation, role models and whether honesty is stable across situations.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T3

For [T3. Nietzschean](#t3-nietzschean)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a town live by creating its own values?

RESEARCH TASK
Summarize self-overcoming, revaluation of values, ressentiment and the overman in Nietzsche's texts, the main scholarly disputes, and misuse by later movements. Suggest which ideas can be modeled without caricature.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T4

For [T4. Ethics of care](#t4-ethics-of-care)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can care for particular people be extended to a whole town?

RESEARCH TASK
Compare Gilligan, Noddings, Tronto and Held, and critics on favoritism and gender. Find time-use data on care, caregiver burnout and programs that extend care to strangers.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T5

For [T5. Nonviolent Communication](#t5-nonviolent-communication)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a town live without retribution?

RESEARCH TASK
Study Rosenberg's Nonviolent Communication, especially needs, protective versus punitive force and restorative circles (including Dominic Barter's work in Brazil). Find outcome evidence, limits with abuse or unequal power, and critiques.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T6

For [T6. Catholic](#t6-catholic)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how do a universal church and local community share responsibility?

RESEARCH TASK
Summarize Catholic social teaching (dignity, common good, solidarity, subsidiarity), parish life, confession and church governance, with internal disagreements. Find evidence on charity, education, community and institutional failures, including abuse cases.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T7

For [T7. Protestant](#t7-protestant)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what follows when each person reads and interprets for themselves?

RESEARCH TASK
Compare Lutheran, Calvinist, Baptist and Pentecostal ethics, organization and social effects, including in Brazil. Review the debate on Weber, literacy and prosperity, and data on congregational splits and mutual aid.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T8

For [T8. Buddhist](#t8-buddhist)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what happens to an economy and to conflict when people try to loosen attachment?

RESEARCH TASK
Compare Theravada, Mahayana and secular approaches to attachment, compassion, livelihood and monastic economies. Find evidence on meditation's effects with good controls, and historical cases of Buddhist institutions and politics.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T9

For [T9. Islamic](#t9-islamic)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how do shared worship, law and required giving shape a town?

RESEARCH TASK
Summarize zakat, riba, shura and the main Sunni and Shia legal schools, with modern disagreements. Find evidence on Islamic finance, zakat's effect on poverty, Ramadan and work, and treatment of minorities in varied historical settings.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T10

For [T10. Jewish](#t10-jewish)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what does a culture of law, study and argument produce?

RESEARCH TASK
Summarize halakha, tzedakah, Shabbat, saving a life, study in pairs and minority opinions, across Orthodox, Conservative, Reform and secular views. Find evidence on education, mutual aid and institutions of minority communities.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T11

For [T11. Kardecist](#t11-kardecist)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how do belief in reincarnation and charity change responsibility and grief?

RESEARCH TASK
Study Allan Kardec's works and Brazilian Spiritism (Chico Xavier, spiritist centers, charity, spiritist hospitals): beliefs on reincarnation and suffering, volunteering, grief, relations with medicine and other religions, and criticism.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T12

For [T12. Hindu](#t12-hindu)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how do many paths and duties coexist in one town?

RESEARCH TASK
Compare dharma, karma, the four aims of life, ahimsa and paths of devotion across Hindu traditions and reformers. Separately summarize scholarship on caste, including Ambedkar's critique and Hindu reform movements. Note regional diversity.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T13

For [T13. Taoist](#t13-taoist)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: can a town prosper by interfering less?

RESEARCH TASK
Summarize wu wei, simplicity and government in the Daodejing and Zhuangzi, and organized Taoist religion. Find evidence on when intervention does more harm than good, policy overreaction, and slow problems made worse by waiting.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T14

For [T14. Naive egoism](#t14-naive-egoism)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: what happens when people take whatever benefits them now?

RESEARCH TASK
Find research on myopic self-interest, impulsivity, one-shot games and common-resource collapse. Explain the difference between psychological, rational and ethical egoism, with their main defenders and critics.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

### Prompt T15

For [T15. Tactical egoism](#t15-tactical-egoism)

```text
I am preparing a simple agent-based simulation of a town of about 200 citizens, simulated month by month. The question is: how close can intelligent selfishness come to morality?

RESEARCH TASK
Find research on repeated games, reputation, reciprocity, Machiavellianism, signaling and enlightened self-interest (Hobbes, Axelrod, Gauthier, Rand and critics). Give conditions under which selfish agents cooperate, and when they betray.

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

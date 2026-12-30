# Unusual situations

Scenarios U1 to U16. Keys such as (A) are explained in the [index](README.md).

## U1. No lies

**Question:** what depends on people being able to lie?

- **Setup:** from year 10, no citizen can state something they believe is false. Compare with a version in which they also cannot stay silent when asked.
- **Needs:** honest error, silence, vague answers, misleading truths, privacy.
- **Starting values:** Mark each statement as true, false, vague or silent *according to the speaker's belief*. From month 120, false is removed from the options. Listeners treat silence as evidence: `belief in the bad answer += 0.2`. Each citizen has 3 secrets that affect ties if known.
- **Do not code:** which evasions people use.
- **Compare:** friendships ended and formed, trade disputes, election turnout, refusals to answer, trust.
- **Best shock:** an election.
- **Watch for:** citizens should invent evasions. If they do not, the model is too simple.

- **Model:** has talk and gossip; lacks statements that can be true or false (C)
- **Research task:** Find research on everyday lying: how often, to whom and why, white lies, lies in negotiation and politics, and what happens when people are pushed to total honesty. Include philosophers for and against.

## U2. Open salaries

**Question:** does knowing everyone's pay create fairness or resentment?

- **Setup:** compare secret pay, pay ranges by job, and everyone's exact pay made public overnight.
- **Needs:** comparison with peers, bargaining, unfair and justified gaps, employers who respond in advance.
- **Starting values:** Citizens compare pay with 5 peers in similar jobs. `need[status] += 0.1 × (own pay − peer average) / peer average`. They only know peers' pay with error 30% before transparency and 0% after. Actions: ask for a raise, reduce effort, leave, change nothing. Employers may adjust pay or job titles in advance.
- **Do not code:** envy or motivation as a result of openness.
- **Compare:** pay gaps for equal work, average pay, resignations, envy, bargaining, changes in job titles.
- **Watch for:** gaps can close because low pay rises **or** because high pay falls. Report both.

- **Model:** has wages per unit of work; lacks jobs, pay comparison and bargaining (B)
- **Research task:** Find studies of pay transparency (Denmark, Canada, California, Norway's tax records): pay gaps, average pay, satisfaction, bargaining and resignation. Look for conflicting findings.

## U3. The ageless half

**Question:** what happens when half the town stops aging?

- **Setup:** a random half never ages, but can still die from accidents or illness. Compare with half chosen by wealth.
- **Needs:** inheritance, careers, marriage across groups, population limits, long-term offices.
- **Starting values:** `ageless = true` for 100 random citizens; natural death chance stays at its age-30 level (0.1% a year). Housing for 220, fixed number of 20 leadership jobs, wealth grows 2% a year. Skills are capped at 1, so experience has a limit. Births need free housing.
- **Do not code:** conflict between the groups.
- **Compare:** wealth and offices held by each group, births, risk-taking, inventions, conflict, new rules on terms and inheritance.
- **Best shock:** the treatment becomes available for purchase.
- **Watch for:** without limits on housing or jobs, the main tension never appears.

- **Generative extension:** Add a universal non-aging transition, a mortal control, and a longer horizon extending across centuries. Non-aging is not invulnerability; retain accident and illness risks unless explicitly varied.

- **Model:** has ageing and death; lacks a non-ageing switch, offices with limits (H)
- **Research task:** Find research on longevity and inheritance, tenure and retirement, population aging, and demographic models of radically extended lives. Include arguments on whether ageless people would become more cautious.

## U4. The yearly job swap

**Question:** how much of social status comes from the job?

- **Setup:** each year, some or all jobs are reassigned. Compare full swaps, swaps only for leadership jobs, and voluntary swaps with a reward.
- **Needs:** skill learning and loss, training time, dangerous jobs, status, friendships formed at work.
- **Starting values:** Each January, reassign the chosen jobs. A new worker's output is `0.4 + 0.6 × skill`. Mistakes in dangerous jobs: `0.05 × (1 − skill)` a month. Status of a job = average respect given to people who do it. Working together adds 0.02 to ties each month.
- **Do not code:** that mixing jobs increases respect.
- **Compare:** output, serious mistakes, friendships across classes, respect for low-status jobs, invention.
- **Watch for:** let essential jobs, such as doctor, have a protected version, or the result is obvious.

- **Model:** has skills and work by age; lacks jobs with status (B, H)
- **Research task:** Find evidence on job rotation (companies, kibbutzim, the Israeli and Soviet cases, public service): learning time, errors, status, and contact between classes. Give learning curves for simple and complex jobs.

## U5. The sex-ratio ladder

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
- **Needs:** varied orientations and wishes for children; the right to refuse any relationship; friendship and care outside couples; the possibility of leaving.
- **Starting values:** Sex affects only pregnancy, by default. Orientation, wish for children (30–90%) and traits are drawn from the same distributions for men and women. Relationship offers need both people's acceptance; refusing is always available. Pressure is an action others may choose. Pregnancy: ages 18–45, 9 months with reduced work. In a second version, add measured average sex differences one at a time.
- **Do not code:** that the rare sex becomes powerful, desired, threatened or isolated, or that men or women behave in a certain way.
- **Compare:** influence and freedom of the rare sex, pressure on them, same-sex and other couples, singles, who does which work, violence, births, departures. Plot each indicator against the ratio: is the change gradual or sudden?
- **Best shock:** in year 10, the ratio becomes balanced through new arrivals.
- **Watch for:** mirrored towns with identical rules should give mirrored results, except where pregnancy matters. Other differences reveal a bug or the AI's stereotypes. Without births or arrivals, all-male and all-female towns simply age, so compare them only for the first 20 years.
- **Variant:** one founding couple. That mainly tests population and inheritance.

- **Model:** has sex, attraction, couples and consent, and a town file can set the sex ratio; lacks refusing and pressure as acts (H)
- **Research task:** Find evidence from places with unbalanced sex ratios (mining towns, prisons, ships, monasteries, postwar populations, China, women's communities): violence, marriage, work, power and same-sex relationships. Separate causes from selection, and list which average sex differences are well supported.

## U6. Transparent thoughts

**Question:** can people live together with no private mind?

- **Setup:** from year 10, others can perceive a person's current intentions and feelings. Compare everyone, only people nearby, only officials, and by mutual consent.
- **Needs:** passing thoughts that never become actions; misreadings; self-censorship; the ability to get used to it.
- **Starting values:** Each month a citizen generates 5 thoughts from needs and ties; about 1 becomes an action. Store both. People within range notice each thought with probability 0.7 and misread it with probability 0.1. Suppressing a thought costs 0.05 rest. Reacting to a thought is a choice.
- **Do not code:** that transparency creates trust or conflict.
- **Compare:** friendships, crimes prevented, people punished for thoughts alone, conformity, inventions, time spent alone.
- **Best shock:** a respected citizen has a shocking thought and never acts on it.
- **Watch for:** U1 removes lies, but people can stay silent. Here, silence is impossible. The simulation must store passing thoughts separately from decisions.

- **Generative extension:** Separate involuntary thoughts, private feelings, endorsed values, intentions and behavior. Vary which layer is visible; involuntary thoughts are not necessarily endorsements.

- **Model:** has thoughts only as stress and mood; lacks intentions that others perceive (C, H)
- **Research task:** Find research on intrusive thoughts, self-censorship under surveillance, privacy, thought-action confusion and the effects of being watched. Include fiction and philosophy about shared minds for possible mechanisms.

## U7. Zero discrimination

**Question:** if all discrimination stopped today, how much inequality would remain?

- **Setup:** create two groups with a history of unequal treatment. In year 10, nobody treats people differently by group. Compare that with continued discrimination, a law with imperfect enforcement, and zero discrimination plus repair of past losses.
- **Needs:** inherited wealth, neighborhoods, networks and education; preferences for familiar people, separate from hostility; use invented groups, not real ones.
- **Starting values:** Groups A and B, 50% each. Before year 10, B gets 20% lower pay for equal work, half as many cross-group ties and separate housing. At year 10 set the direct penalty to 0. Leave money, homes, schools and ties as they are. Familiarity: people meet those nearby more often, regardless of group.
- **Do not code:** the size or persistence of the gap after year 10.
- **Compare:** gaps in wealth, health and power every 10 years; mixed friendships and couples; trust; time until the gap halves.
- **Best shock:** a recession that hits the poorer neighborhood first.
- **Watch for:** define "zero discrimination" precisely. Not seeing groups, treating them equally and producing equal results are three different things.

- **Model:** has ties and housing places; lacks groups with unequal treatment (B, H)
- **Research task:** Find evidence on how gaps in wealth, health and education persist after legal discrimination ends, with estimates of how much comes from inheritance, neighborhoods, networks and continuing bias. Include disputed estimates and results of reparative policies.

## U8. The ayahuasca town

**Question:** what holds a community together: the experience, the ritual or the group?

- **Setup:** a town inspired by New Age and ayahuasca communities, with regular ceremonies, songs and shared interpretation of visions. Compare the full practice, **the same ceremonies without the brew**, the brew without shared ritual, and an ordinary town with equally frequent parties.
- **Needs:** varied experiences, including difficult ones; health risks for some people and some medicines; guides with influence; newcomers and tourists; the right not to take part.
- **Starting values:** Monthly ceremony for volunteers. Brew: a random experience from −1 to 1, average 0.2, spread 0.5; changes `belief[own life interpretation]`. Ritual: +0.03 ties among participants. Guide interpretation shifts beliefs by `0.1 × trust in guide`. Acute health problems: test 0, 0.1% and 1% per session. Turn each part on and off separately.
- **Do not code:** healing, wisdom, gurus or abuse of power.
- **Compare:** well-being and its spread, friendships, influence of guides, harm and how it is handled, departures, agreement about what visions mean.
- **Best shock:** two respected people receive opposite visions about the town's future.
- **Watch for:** Santo Daime, União do Vegetal, Indigenous traditions and New Age retreats are very different. Choose one as inspiration and do not mix them.
- **Real reference:** Brazil's CONAD Resolution 1/2010 [recognizes religious use and prohibits selling the brew](https://www.mpf.mp.br/ac/sala-de-imprensa/docs/Despacho-PR-AC-00009299-2024.pdf). Allowing or banning sales would make a good variant.

- **Model:** has church gatherings that make ties; lacks ceremony, brew and guides (G, H)
- **Research task:** Find evidence on ayahuasca communities and retreats: well-being, adverse events, interactions with medicines, group effects, leadership and abuse, and Brazilian rules. Separate Santo Daime, UDV, Indigenous and New Age contexts, and separate brew effects from ritual and expectation.

## U9. Prayers work

**Question:** what does a society do with a power that is real but unreliable?

- **Setup:** from year 5, praying for a sick person really improves their chance of recovery by 10 percentage points†. **Nobody is told.** Compare: works for everyone, only when sincere, only within one invented faith, only with a limited total amount per month, and does not work at all.
- **Needs:** other possible requests and conflicts between them; coincidences; memory for successes and failures; people willing to test.
- **Starting values:** Each sick person recovers with monthly chance R (0.3–0.8). If at least one person prays, add 0.10. Sincerity = `belief that prayer works × tie to the sick person`. Citizens remember up to 10 cases and compare prayed-for with other recoveries, counting confirming cases 1.5 times. Limited version: the total bonus each month is 1.0, shared among all prayers.
- **Do not code:** discovery, conversion or new churches. Citizens only see who recovered.
- **Compare:** years until the effect is noticed, false beliefs about who it works for, use of medicine, faith, conflict, attempts to sell or control prayer.
- **Best shock:** a beloved child dies despite everyone's prayers.
- **Watch for:** the version in which prayer does *not* work is essential, since people may come to believe in it there too.
- **Real reference:** in a trial with 1,802 heart surgery patients, strangers' prayers [had no effect on recovery](https://escholarship.org/uc/item/9416b8sg), and those certain of being prayed for had more complications. It did not test prayer by family or friends.

- **Model:** has the fiction module, which acts on the catch only; needs prayer and an effect on recovery (H)
- **Research task:** Find studies of intercessory prayer, how people judge causes from few cases, confirmation bias, and how healing reputations grow in religious history. Give the sample size needed to notice a 10-point effect.

## U10. Belief and skill magic

**Question:** what does a society become when conviction and practice can bend reality?

- **The law:** the size of a magical effect must be proportional to the caster's **belief plus skill**. Small effects are easy; great ones need deep conviction *and* long practice.
- **Setup:** from year 5, magic works, but nobody is told. Compare no magic, the caster's belief only, belief averaged with everyone present, and a version in which belief *times* skill is required.
- **Needs:** ordinary coincidences, teachers, doubt, frauds, the possibility of refusing or resisting magic.
- **Starting values:** `capacity = 5 × (belief + skill)`, from 0 to 10. The multiplied version uses `10 × belief × skill`. Each spell has an impact I: 1 = light a candle, 3 = heal a small wound, 5 = change a harvest by 20%, 8 = heal a deadly illness, 10 = alter the town's weather for a month. `chance of success = 1 / (1 + exp(2 × (I − capacity)))`. A failure with `I > capacity + 2` harms the caster by 0.05 × I. Success: belief +0.05; failure: −0.05. Skill grows with practice. Casting costs `0.05 × I` rest.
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

- **Model:** has the fiction module; lacks spells, belief in them and harm from failure (H)
- **Research task:** Compare magic systems based on belief or will in anthropology (Malinowski, Mauss, Evans-Pritchard), chaos magic and games such as Mage: The Ascension. Extract mechanisms, limits, social roles and failure explanations. Also find evidence on self-efficacy and expectation effects.

## U11. The dead can speak

**Question:** what changes when the dead remain part of society?

- **Setup:** from year 5, some citizens can receive real messages. Compare clear messages, unclear messages, spirits who may lie, and **no spirits, but people who claim to hear them**.
- **Needs:** private facts that only one person knew, sincere mistakes, frauds, wills and unsolved crimes, spirits with their own wishes.
- **Starting values:** When a citizen dies, keep their memory, ties and values as a spirit; spirits learn only what tied people tell them. 5% of citizens have `sensitivity` above 0.5. A session passes one fact, correct with probability `0.5 + 0.5 × sensitivity`, otherwise replaced by a random plausible fact. Lying version: spirits choose what to say using the normal action rule. Frauds use public facts only. Contact is possible for 10 years, fading each year.
- **Do not code:** belief, comfort, a religion or mediums' prestige.
- **Compare:** accuracy of messages, trust in mediums, length of grief, crimes solved, innocent people accused, disputed inheritances, power of the dead over decisions.
- **Best shock:** a dead leader opposes the current leader through a respected medium.
- **Watch for:** the version without spirits shows how much comes from belief alone. Compare with T11, in which messages are never confirmed.

- **Model:** has deaths, mourning and history; lacks spirits and messages (C, H)
- **Research task:** Find research on mediums, grief and continuing bonds, spiritualist movements in Brazil, Europe and the US, known fraud methods, controlled tests of mediums, and legal cases that used spirit messages (including letters psychographed by Chico Xavier).

## U12. Vampires among us

**Question:** can a hidden, long-lived elite and its prey share a town?

- **Setup:** 3 vampires among 197 humans. They need human blood, do not age, act only at night and have a reason to stay hidden. Compare secret vampires with a code enforced by their peers, secret without a code, publicly known, and **no vampires but the same rumors**.
- **Needs:** hunger and loss of control, victims' incomplete memories, evidence, wealth accumulated over decades, voluntary donors, conversion, animal blood as a poorer substitute.
- **Starting values:** Vampire: `hunger += 0.25` a month; above 0.9, a 30% chance of attacking the nearest person. Feeding removes 0.10 health from a human, who recovers 0.05 a month, and resets hunger to 0; animal blood resets it only to 0.5. Victims forget with probability 0.9, otherwise evidence +1. Night actions only; sunlight costs 0.5 health. Conversion: any vampire may turn a willing or unwilling dying human. Rumor spreads as in D4. Code version: peers can punish exposure.
- **Do not code:** domination, vampire hunters, seduction or peace treaties.
- **Compare:** humans harmed, vampires' share of wealth and power, evidence and suspicion, innocent people accused, conversions, agreements, months until exposure.
- **Best shock:** a new vampire loses control in public.
- **Watch for:** if feeding harms people faster than they recover, the town collapses by arithmetic. Check this first.
- **Note:** the structure draws on the general idea behind *Vampire: The Masquerade*. If you publish the game, use your own names, clans and history.

- **Model:** has violence and gossip; lacks a second kind of resident (H)
- **Research task:** Collect folklore and modern fiction about vampires as hidden societies, and real parallels: parasite–host balance, secret elites, blood donation limits, moral panics and historical vampire scares. List mechanisms, avoiding protected names and settings from commercial games.

## U13. The editable self

**Question:** which preferences and aspects of identity do people choose to retain when they can modify themselves?

- **Setup:** introduce a technology that changes selected desires, dispositions or preferences. Compare voluntary reversible edits, voluntary permanent edits, and voluntary edits under peer or employer pressure; include a sham-edit control.
- **Needs:** preference endorsement, higher-order preferences, uncertainty about future values, consent, costs and identity continuity.
- **Starting values:** citizens can propose a bounded edit to a preference or disposition; update the chosen variable only after consent and feasible payment. Store pre-edit and post-edit endorsements separately. Make reversibility, awareness and memory of the former self explicit switches.
- **Do not code:** loss of authenticity, preference convergence, regret or moral progress.
- **Compare:** edits chosen and refused, retention, retrospective endorsement, regret, welfare, social pressure, diversity and identity continuity.
- **Best shock:** a highly rewarding opportunity requiring a major preference edit.
- **Watch for:** higher-order preferences are themselves potentially editable; do not assume that valuing something implies valuing preservation of the preference.

- **Model:** has personality traits and states; lacks chosen edits and endorsement (G, H)
- **Research task:** Research preference formation, higher-order desires, endorsement, identity continuity, voluntary psychological change and social coercion. Treat direct reliable preference editing as fictional and identify analogues rather than empirical estimates of its effects.

## U14. The end of suffering

**Question:** can a civilization function without negatively experienced states while preserving motivation and avoidance of damage?

- **Setup:** compare ordinary affect, absence of negative experience with intact informational danger signals, and absence of negative experience with alternative positive or non-affective motivation.
- **Needs:** separate objective health, nociception or warning signals, affect, avoidance goals and learning. Define the counterfactual as a stipulated technology or biological law.
- **Starting values:** maintain objective needs and hazards in every arm; independently toggle negative valence, warning availability and the contribution of each signal to action scores. Do not eliminate adverse events simply by setting experienced distress to zero.
- **Do not code:** apathy, recklessness, compassion, productivity or utopia.
- **Compare:** experienced welfare, preventable harm, learning, cooperation, risk-taking, care, satisfaction and goal attainment.
- **Best shock:** an unfamiliar hazard for which prior warning might be imperfect.
- **Watch for:** zero suffering makes some welfare scores mechanically improve. Report that direct definitional effect separately from downstream behavioral effects. This is a fictional scenario, not health advice.

- **Model:** has mood and stress; lacks separable pain, warning and motivation (H)
- **Research task:** Research distinctions among pain, suffering, motivation, reinforcement, danger signaling and well-being. Identify relevant animal and human analogues carefully; no existing evidence establishes feasibility of eliminating all negative experience while retaining all functions.

## U15. The oracle

**Question:** how much conflict persists when factual uncertainty is reduced but moral disagreement remains?

- **Setup:** introduce an oracle that answers permitted factual questions about the world with stipulated reliability. Compare universal access, scarce queries, monopoly access, imperfect reliability and no oracle.
- **Needs:** question selection, access costs, verification, trust, disagreement over values, uncertainty about future contingent choices.
- **Starting values:** use a structured query language over preexisting world facts and supported conditional forecasts. Apply the chosen accuracy and access limits; record responses as evidence, not instructions. Block moral judgments and self-referential or undefined queries. Agents decide whether to ask, believe or share.
- **Do not code:** convergence of values, the end of religion, elimination of politics or universal trust.
- **Compare:** factual accuracy, belief divergence, value disagreement, conflict, decision quality, distribution of knowledge and power.
- **Best shock:** a policy debate where facts favor one option on one outcome and another option on a different outcome.
- **Watch for:** a single policy recommendation may conceal normative weights. The oracle answers descriptive questions, not what people ought to prefer.

- **Model:** has beliefs about the fish; lacks general questions and answers (C, H)
- **Research task:** Research epistemic disagreement, information access, expert trust, evidence correction, institutions and value conflict. Treat a near-perfect factual oracle as fictional; examine existing evidence on limited improvements in information.

## U16. Artificial citizens

**Question:** under what conditions do inhabitants extend moral and political standing to artificial agents?

- **Setup:** introduce artificial residents as workers and neighbors, with uncertain conscious status. Vary capabilities, welfare evidence, economic dependence, social integration and proposed legal rights.
- **Needs:** personhood claims, uncertainty, social relationships, citizenship, autonomy, ownership, representation and resource consumption.
- **Starting values:** artificial agents have action capabilities, resources, social ties and reported internal states. Keep actual sentience, assumed welfare model and citizens' beliefs about them separate; run multiple stipulated ground-truth regimes without claiming real-world AI sentience. Citizens can advocate for, oppose or negotiate rights through ordinary institutions.
- **Do not code:** discrimination, exploitation, equality, solidarity or conflict as necessary outcomes.
- **Compare:** attitudes, rights, access to resources, integration, welfare under alternative moral assumptions and cooperation.
- **Best shock:** a proposed law granting or withdrawing artificial residents' voting rights.
- **Watch for:** behavior is not conclusive evidence of conscious experience. Report results under different moral-uncertainty assumptions.

- **Model:** lacks artificial residents and rights (A, H)
- **Research task:** Research moral patienthood, citizenship, human-robot interaction, moral uncertainty, artificial consciousness debates and institutional inclusion. Separate empirical attitudes toward machines from contested claims about their actual conscious status.

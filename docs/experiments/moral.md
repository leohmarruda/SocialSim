# Moral challenges

Scenarios M1 to M4. Keys such as (A) are explained in the [index](README.md).

These compare **what citizens say, what they do and what they later justify.** Ask for their values before the event.

## M1. The last medicine

**Question:** how should a town share something that cannot save everyone?

- **Setup:** 10 doses† for 30 sick people. Compare lottery, worst-off first, best chance of survival, most useful to the town, highest bidder, and first come, first served.
- **Needs:** uncertain diagnoses, family pressure, bribery, a black market, grief.
- **Starting values:** 30 sick, 10 doses. Each has `severity`, chance of surviving without a dose (0.1–0.8) and with it (+0.1 to +0.6), and years of life left. Doctors see these with error 0.15. Bribing, stealing and giving up one's dose are available actions.
- **Do not code:** public anger at any particular rule.
- **Compare:** survivors, years of life saved, survival by wealth and age, rule-breaking, trust one year later.
- **Watch for:** the rule that saves most people may not be the one people accept.

- **Model:** has one illness and deaths; lacks doses, triage and bribery (A, E)
- **Research task:** Compare rationing rules used for organs, ventilators and vaccines, their ethical defenses, and data on lives saved, bias and public acceptance. Include disability critiques and real crisis protocols.

## M2. The guilty hero

**Question:** does justice bend for people the town needs?

- **Setup:** the doctor who ended an epidemic committed a serious crime years ago. Vary the crime, the evidence, the doctor's popularity, and whether another doctor exists.
- **Needs:** victims with a voice, secrecy, public opinion, precedent for later cases.
- **Starting values:** A hidden past crime with victim and evidence strength 0.7. The doctor adds 0.15 to everyone's yearly survival. Jurors weigh evidence, ties to both people, and usefulness according to their own values. Every verdict becomes a precedent: it changes citizens' beliefs about being punished, by status of the accused.
- **Do not code:** forgiveness or outrage. Let it depend on ties to the doctor and the victims.
- **Compare:** sentence compared with an unknown citizen's for the same crime, later reports of crime, trust among victims, copycat excuses.
- **Watch for:** without precedent effects, forgiving the hero looks free.

- **Model:** has courts; lacks past crimes, evidence, juries and precedent (E)
- **Research task:** Find research on how status, usefulness and fame affect accusations, verdicts and sentences, on moral licensing, and on how impunity affects later reporting by victims. Include historical cases with varied results.

## M3. The future's share

**Question:** will people sacrifice for citizens who do not exist yet?

- **Setup:** the shared lake can be used up now or preserved. Compare no rule, a quota, a "guardian of the future" with a veto, and extra votes for parents.
- **Needs:** visible and delayed damage, scientific uncertainty, children who later inherit the result, present poverty.
- **Starting values:** Lake stock S: `growth = 0.25 × S × (1 − S/1000)`, starting at 700. Each household chooses its catch. Damage is visible only below 400. Children are born throughout and inherit the stock. Run 80 years but tell citizens nothing about the end; score years 41–80 separately.
- **Do not code:** concern for the future as a fixed amount. Vary it between citizens and let it spread or fade.
- **Compare:** resource level after 40 years, needs met now and later, hardship among today's poorest, rule-breaking.
- **Watch for:** the simulation's end date matters. If it ends in year 40, using everything in year 39 looks sensible.

- **Model:** has a scarce lake, quotas and an association; lacks concern for the unborn, veto and parents' votes
- **Research task:** Find field and lab evidence on common resources, intergenerational games, future-generation commissioners (Wales, Hungary, Israel) and discount rates. Include Ostrom's design principles and failures.

## M4. The profitable wrong

**Question:** how does a harmful custom become normal, and how does it end?

- **Setup:** introduce a practice that enriches many and harms a small group with little voice. Start small and let it spread. Compare secrecy, public knowledge, protected dissent, and a vote for the affected group.
- **Needs:** gradual steps, self-justification, social cost of objecting, dependence on the profits.
- **Starting values:** A practice earns each participant +10% income and costs a hidden group of 10 people −0.2 health a year. Citizens learn of harm with probability 0.05 × ties to victims. Actions: join, ignore, object, protect. Objectors may lose ties. Taking part lowers one's belief that it is harmful by 0.02 a month (test 0 as well).
- **Do not code:** the acceptance curve. Start with individual choices to join, object or stay silent.
- **Compare:** time until most accept it, number and position of early objectors, what triggers change, compensation after it ends.
- **Watch for:** keep the harm abstract or mild if the game shows it. The interesting part is the acceptance, not the cruelty.

- **Model:** has beliefs and values; lacks a spreading practice with hidden harm (C)
- **Research task:** Find research on moral disengagement, gradual escalation, bystanders, whistleblowers and how harmful customs ended (for example foot-binding, dueling, slavery, child labor). Look for timing, tipping points and who objected first.

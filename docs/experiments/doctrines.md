# Doctrines and policies

Scenarios D1 to D5. Keys such as (A) are explained in the [index](README.md).

## D1. Five doctrines, one town

**Question:** which problems does each doctrine handle well, and which does it miss?

- **Setup:** give the same town five sets of rules inspired by libertarian, conservative, social democratic, socialist and anarchist thought.
- **Needs:** translate each doctrine into concrete rules on property, tax, welfare, tradition, enforcement and collective decisions. Base each on its strongest defenders, and have a sympathetic reader check it.
- **Starting values:** Each doctrine is a list of settings: tax rate, tax base, aid, property limits, permits, enforcement, inheritance, who decides, and who may use shared resources. Example contrast: tax 5% / 15% / 40% / 60% / none, with voluntary pooling in the last. Everything else is identical. A new law costs time to pass and to enforce.
- **Do not code:** crime, growth or solidarity as effects of a doctrine. Code only its rules.
- **Compare:** the full shared profile, plus performance on the goal each doctrine values most.
- **Best shocks:** run all of them. One crisis will favor one doctrine.
- **Watch for:** each doctrine has many versions. Label results "this version of", never "socialism" or "libertarianism" in general.

- **Generative extension:** Add hybrids; enable citizens to propose adopting policies from competing doctrines through the same amendment process. Analyze combinations rather than imputing outcomes to ideological labels.

- **Model:** has some settings (tax, penalty, catch limit, elections); lacks welfare, property and permits (A, B)
- **Research task:** For each of five doctrines (libertarian, conservative, social democratic, socialist, anarchist), list the concrete rules its leading defenders propose for property, tax, welfare, crime, family and collective decisions, and the strongest criticism by others. Give two rival versions of each.

## D2. Open or closed gates

**Question:** how do admission rules affect newcomers and residents?

- **Setup:** 40 newcomers† ask to enter. Compare open entry, a yearly quota, entry by skill, entry by sponsorship, and closed gates.
- **Needs:** varied newcomer skills and needs; housing that takes time to build; language or customs that can spread both ways; job creation as well as job competition.
- **Starting values:** 40 applicants in month 60, with skills and money drawn from the same or a different distribution (test both). Housing takes 6 months to build. Newcomers' ties to residents start at 0 and grow by contact. Each worker also buys goods, creating demand. People refused stay in a simple outside town with needs met at 0.4 and are still tracked.
- **Do not code:** that newcomers lower wages or increase output. Let both follow from jobs, skills and housing.
- **Compare:** needs met for residents, newcomers and **those refused**; wages by skill; housing cost; friendships across groups; trust over time.
- **Best shock:** a second arrival during a housing shortage.
- **Watch for:** leaving out people who were refused hides a major part of the outcome. Leaving out housing limits hides another.

- **Model:** has arrival rates; lacks admission rules, the refused and housing delay (D)
- **Research task:** Find evidence on how immigration affects local wages, housing, public budgets, trust and innovation, in the short and long run, including the best studies that disagree. Also find outcomes for people who were refused.

## D3. Punish or repair

**Question:** what reduces harm most, and at what cost to whom?

- **Setup:** compare long exclusion, fines, supervised repair of the damage, and treatment of causes such as poverty or addiction.
- **Needs:** several causes of crime; false accusations; victims' needs; effects on the offender's family; probability of being caught, separate from severity.
- **Starting values:** After detection (chance 0.3), apply one response. Exclusion: 12 months without work or contact, ties fall 5% a month. Fine: 3 months' pay. Repair: work for the victim for 6 months, both may refuse. Causes: raise the lowest need by 0.3. Keep 5% false accusations. Whether a person offends again comes only from their needs, ties, beliefs about being caught and opportunities.
- **Do not code:** a repeat-offense rate for each punishment.
- **Compare:** repeat harm, victim recovery, wrongful punishment, cost, fear of crime, outcomes for offenders' children.
- **Best shock:** a shocking crime by someone who was given a second chance.
- **Watch for:** a single cause of crime makes one policy win automatically.

- **Model:** has bans for breaking the catch limit, police and courts; lacks fines, repair and treating causes (E)
- **Research task:** Find evidence on repeat offending after prison, fines, restorative justice and treatment, on certainty versus severity of punishment, and on victims' satisfaction. Report wrongful conviction estimates and effects on children.

## D4. Free speech and rumor

**Question:** which protects the truth better: open speech or control of falsehoods?

- **Setup:** plant the false rumor "the well is poisoned". Compare no limits, punishment for falsehoods, public corrections, and an official newspaper. Repeat with a **true** warning that officials deny.
- **Needs:** trust in sources, motivated belief, honest mistakes, officials who may be wrong or self-interested.
- **Starting values:** One claim, true or false. Each month a believer may repeat it to 3 contacts, with probability depending on `need[safety]` and honesty. Listeners update by trust in the speaker. Each citizen can check at a time cost of 0.2 and gets the right answer 80% of the time. Censors remove 70% of messages they judge false, but judge correctly only 70% of the time, and wrongly protect themselves more often.
- **Do not code:** how far a rumor spreads. Let people decide whether to believe and repeat it.
- **Compare:** time to correct belief for both cases, true warnings suppressed, harm caused, trust in officials.
- **Watch for:** testing only the false rumor favors censorship; testing only the true warning favors no limits. Always run both.

- **Model:** has gossip about people and talk about the fish; lacks claims, checking and censors (C)
- **Research task:** Find evidence on how rumors and corrections spread, effects of fact-checking, censorship backfire claims, and official denials of true warnings. Include epidemics and disasters, with numbers for reach and correction.

## D5. The anti-corruption tournament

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

- **Needs:** varied motives (need, greed, pressure, custom), risk of being caught, networks of favors, officials who adapt.
- **Starting values:** Each official handles 5 contracts a month and may take 0–30% of the value. `gain = amount taken`; `expected loss = detection × (job value + fine + shame × ties lost)`. Measures change only these terms: audits set detection to 0.8 in 10% of offices a year; high pay doubles job value; rotation resets ties to suppliers every 24 months; rewards give whistleblowers 20%. Officials can move theft between 3 channels: purchases, permits and hiring.
- **Do not code:** a direct link from any measure to less corruption. Change only the chances of detection, gains and costs, and let officials respond.
- **Compare:** **actual** money lost, *detected* corruption, *perceived* corruption, displacement to other offices, honest people punished, delay in services, cost.
- **Best shock:** a crisis with emergency spending and few controls.
- **Watch for:** good measures can make corruption *look* worse, because more is found. The simulation knows the true amount; real governments do not.
- **Real reference:** in Brazil, a past random audit [reduced later corruption by about 8%](https://www.nber.org/papers/w22443). Another study found that [suppliers moved their business to other municipalities](https://www.uzh.ch/cmsssl/econ/dam/jcr:ec360d66-9272-4a8d-9e4d-65245e586d32/TheDarkSideOfTheContract.pdf), so displacement matters.

- **Model:** has police and courts; lacks officials with contracts, audits and displacement (E)
- **Research task:** Find causal evidence for each measure in the table (audits, agencies, transparency, whistleblower rewards, asymmetric bribe liability, pay, rotation, asset declarations, simplification, juries, penalties, automation). Include Brazil's CGU lotteries, displacement and failed reforms.

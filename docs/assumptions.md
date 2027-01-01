# Assumptions and open topics

Decisions that rest on something we could not confirm, and questions left open. Add to it when
a run or a design depends on a figure without a source, and remove a line once it is confirmed
or replaced. Figures inside one experiment file that no decision has turned on are not listed;
see [research/behaviour-sources.md](../research/behaviour-sources.md).

## Decisions resting on unconfirmed assumptions
| Decision | Assumption | How much it matters, as far as tested | Since |
|---|---|---|---|
| Hunger raises the risk of illness; it kills directly after 60 missed meals (foraging band) | both settings are guesses | survival nearly holds (one of 12 cells misses); hunger's share of deaths ranges 1 to 26% (H10) | 2026-12-31 |
| Meals grow in a straight line from 0.3 at birth to 1 at 18 | only the start is sourced | not varied | 2026-12-31 |
| A meal is about 2,500 kcal, to compare with food figures | ours | not varied | 2026-12-31 |
| "People eat": 90% of need eaten and under 5% of person-days below half a meal, every year | both thresholds are guesses, chosen after seeing results | decides pass or fail | 2027-01-01 |
| Walking: 4.5 km/h, 6.5 hours a day on food, a 10 km round trip already in the yields | the Hiwi paper gives about 5 km/h for men and 3 to 4 for women; 6.5 hours is long for the Hiwi (under 3) | not varied; `walk` is off by default (H7b) | 2027-01-01 |
| Gathering ground is a circle that empties from the camp outward | ours | not varied | 2027-01-01 |
| Wild food and game per hectare, and their regrowth | no source found | sets how much food there is; halving or doubling it changes band size (H4, H7b) | 2026-12-30 |
| About 1.5 meals gathered a worker a day | treats Hadza women's whole food total as gathering | better yields alone did not end hunger | 2026-12-30 |
| A 6% seasonal weight loss is about an 8% lean-season shortfall | 48 kg body and 4 months, ours | led to building reserves (H11) | 2027-01-01 |
| Reserves: 30 days of meals, 0.2 of a meal extra a day, conceiving at 0.7 full, nothing lost in storing | all guesses | marks hold in 6 of 7 variants; `reserves` is off by default (H12) | 2027-01-01 |
| With reserves, low reserves replace "not short right now" as what stops conception | our reading of the fertility studies Speth cites, which we did not read | is the mechanism itself; Hiwi conceptions fall by degrees and follow gain or loss rather than level, so a single cut-off is likely the wrong shape | 2027-01-01 |
| Spoilage of fresh and preserved food, wood to smoke a meal | guesses | stores never build up as set (H6c) | 2026-12-31 |

## Open topics, for deeper research if they turn out to matter
| Question | What we have | What would be needed | Would matter if |
|---|---|---|---|
| How short of food do real foragers go over a year? | !Kung lose up to 6% in the dry season, secondhand; Hiwi vary 3 to 5% and complain of hunger all year (no need figure) | Wilmsen 1978 and 1982; Berbesque et al. 2014 (famine); a figure for what foragers need | the "people eat" thresholds are used to judge a model change |
| How much wild food does land give per hectare, and how fast does it regrow? | nothing | ecological yield studies | land size or walking decides a result |
| How fast do foragers walk, and how far is a day trip? | daily distances (Wood 2021); radius secondhand | Kelly 2013; Binford 2001 | `walk` is used in a conclusion |
| How fast is stored grain lost in a household granary? | 3% to 50% over 5 to 10 months, by insects, variety and container | a month-by-month study of traditional granaries | farming is built |
| How much does a hand-grown harvest vary between years, and how often does it fail? | wheat plots in Missouri only | a long record from the same hand-worked fields | farming is built |
| Why do lake and river towns differ in many cells? | the overnight grid | an experiment that switches the river's parts off one at a time | water type is part of a conclusion |
| Why do bodies stay thin all year with reserves on? | H12 | runs that look at who is low, and when | reserves are used in a conclusion |
| Why does "renew" fail more often with reserves on? | H12 | births and deaths by year | the same |

# Reference communities

The basic module levels should handle small communities well: what they need to survive and
to last. These four say what "well" means. They are defined by how people get their living,
not by who they are; a real community is usually a mix.

Sources were read on 2026-12-30, each only as far as stated. Values "read off a chart" are
approximate.

## 1. Foraging band
About 30 people, moving camp, living from gathering, hunting and fishing.

| Measure | Target | Source |
|---|---|---|
| Dying before age 5 | about 35% | [GK], Table 2: computed from the average hunter-gatherer parameters |
| Surviving to 15 | 57% | [GK], text on Table 2 |
| Surviving to 45 | about 35% | [GK], same computation |
| Food brought in by children | less than they eat until the mid to late teens | [K], text on Fig. 3 |
| Food brought in by age, men (Ache, Hiwi) | about 0 at 5, 1,000–2,500 kcal/day at 15, peak 5,000–6,000 at 25–45, about 1,000 at 60–65 | [K], Fig. 2, read off a chart |
| Food brought in by age, women | Ache and Hiwi 600–2,500 kcal/day as adults; Hadza about 3,600 | [K], Fig. 2, read off a chart |
| Time on getting food | Hadza about 6–7 hours a day | [E], Fig. 2, read off a chart |
| Band size | about 30 | **Our assumption**, not checked against a source |
| Camp moves a year | not found | |

## 2. Fishing village
About 100 people in one place, living mostly from a lake or river (`cities/village.json`).

| Measure | Target | Source |
|---|---|---|
| Survival by age | as farming village below | assumption: settled, with some food from the land |
| Fish eaten per person per day | not settled: search summaries range from 66 g to over 800 g for Amazon communities | nothing read |
| Catch per fisher per day | not found | |

## 3. Small farming village
Forager-horticulturalists such as the Tsimane: gardens, plus hunting, fishing and gathering.

| Measure | Target | Source |
|---|---|---|
| Dying before age 5 | about 27% | [GK], Table 2: computed from the average forager-horticulturalist parameters |
| Surviving to 15 | 64% | [GK], text on Table 2 |
| Surviving to 45 | about 40% | [GK], same computation |
| Food brought in a day, Tsimane | women about 4,200 kcal, men about 7,200 | [E], Fig. 2, read off a chart |
| Time on getting food | about 4–4.5 hours a day | [E], Fig. 2, read off a chart |
| Garden yield and work per hectare | not yet read | |

## 4. Permaculture community
A modern settlement growing much of its food by permaculture, buying the rest, with access
to medicine and markets.

| Measure | Target | Source |
|---|---|---|
| Crop yield on cultivated land | 22 ± 7 t/ha a year (11 sites; 93.6% vegetables by crop mix) | [R], Results |
| Yield against ordinary German farming | 0.80 ± 0.27 of total, 1.44 ± 0.52 of organic; neither difference significant | [R], Results |
| Work | one person on 1,000 m² averaged 43 hours a week (one French case, cited in [R]) | [R], Discussion |
| Share of own food grown | not found | |
| Survival by age | national figures, not the ones above | not yet chosen |

Vegetables weigh much and feed little, so the yield in tonnes must not be read as calories.

## What the modules can and cannot do yet

| Need | Foraging | Fishing | Farming | Permaculture |
|---|---|---|---|---|
| Wild food, fish | yes | yes | yes | yes |
| Hunting | yes | – | yes | – |
| Gardens, farming | – | – | no | no |
| Water | yes | yes | yes | yes |
| Storage and spoilage | partly | partly | partly | partly |
| Work by age | yes | yes | yes | yes |
| Moving camp | yes | – | – | – |
| Burial and mourning | yes | yes | yes | yes |
| Own stores, sharing, theft | yes | yes | yes | yes |
| Debris of lost houses | yes | yes | yes | yes |
| Trade and outside supply | – | partly | partly | partly |

"Yes" means the module can do it; only the foraging band has these switched on.

## Foraging band, 2026-12-30
`experiments/foraging-band.json`: 30 people, 100 runs of 50 years, seed 1. Land, game, water,
spoilage and hunting figures are guesses. The share dying before 5 is the mean over runs of
each run's estimate.

| Setup | Dying before 5 (target about 35%) | Bands that died out | Person-days hungry |
|---|---|---|---|
| As first described | 57% | 22 | 11% |
| Only work by age added | 69% | 47 | 21% |
| Only hunting added | 44% | 4 | 8% |
| Only moving between four camps, same land | 49% | 15 | 10% |
| Only food spoiling 5% a day | 39% | 1 | 4% |
| Only a limited water source | 58% | 28 | 15% |
| All of these | 33% | 2 | 23% |
| All of these, with burial and mourning at a cost | 36% | 6 | 23% |
| The same, with founders starting as families | 36% | 3 | 23% |
| The same, with age gap, miscarriage and death in childbirth | 35% | 6 | 22% |

**The rows above do not show a working band.** Checked on 2026-12-30: with everything on there
are only about 4 births per band in 50 years. People cut wood only once they hold
`food_days_wanted` (10) days of food, which spoiling food rarely allows. The houses fall apart,
nobody without shelter conceives, and lack of shelter is the commonest cause of death. The
share dying before 5 therefore rests on very few children. Whether other rows share the fault
was not checked.

| Days of food wanted before building | Births in 50 years | Band at the end | Dying before 5 | Bands that died out | Person-days hungry |
|---|---|---|---|---|---|
| 10 (the setting now) | 4 | 12 | 35% | 6 | 22% |
| 5 | 12 | 17 | 35% | 3 | 27% |
| 3 | 23 | 25 | 34% | 2 | 37% |
| 2 | 33 | 30 | 34% | 1 | 49% |

- The child deaths come mostly from hunger. Removing the extra early-life risk lowers them
  only to 50%, and more bands die out (44), since more mouths share the same food.
- Burial takes 3 days of work a body and mourners lose 30% of their work for 30 days (both
  guesses). Only close family and partners mourn (not cousins): a small band would
  mourn together.
- Founders start as couples, siblings, cousins, parents and children. This shape is assumed.
- With all on, the death rate of young children looks near the target, but see below: the band
  has almost no children. **This is not yet a sound band.**
- With children eating first, adults starve and 55 of 100 bands die out (71% of children).
- Food spoiling lowers hunger here, probably because it holds numbers down before the land is
  overused. This has not been checked.

The first version of this file recorded 53% for the first setup, computed differently.

## Foraging band with mending, households and debris, 2026-12-30
A share of workers (15%) now mends houses even when food is short, which ends the collapse of
births. Households keep their own food, share half of what they bring in, give away what is
beyond 3 days, and steal when short. Debris takes 5 days to clear. All these figures are
guesses. 100 runs of 50 years.

| Setup | Dying before 5 | Bands that died out | Person-days hungry | Band at the end | Births | Thefts |
|---|---|---|---|---|---|---|
| As set | 41% | 1 | 61% | 35 | 77 | 8,300 |
| No mending | 35% | 0 | 15% | 12 | 3 | 2,700 |
| No debris | 41% | 0 | 60% | 35 | 73 | 8,100 |
| No sharing or giving | 39% | 0 | 58% | 41 | 86 | 10,700 |
| No theft | 44% | 0 | 57% | 29 | 66 | 0 |
| Each household decides by its own store | 42% | 0 | 60% | 33 | 73 | 7,900 |

- The band now lasts and renews itself, but it is hungry on most days. **Still not sound.**
- About 170 thefts a year is implausible. The chance of stealing is a guess and too high, or
  hunger is, or both.
- Why the band is larger without sharing has not been looked into.

## When the foraging band counts as good [proposed]
Over 100 runs of 50 years, with every food source and need switched on:

| Measure | Required | From |
|---|---|---|
| The four sustainability conditions | 90% of runs pass | [spec.md](spec.md); hunger below 5% in any year |
| Dying before age 5 | 30 to 40% | [GK], about 35% |
| Thefts | under 0.1 per person a year | a guess at "rare"; no source |

A figure used to set an input cannot also be used to check the model.

## Why the band is hungry, 2026-12-30
Each row changes one thing (or two, where named) on the same seeds. The first five years
compare bands of about the same size; over 50 years a better-fed band also grows.

| Change | Hungry, years 1-5 | Food brought in per person a day, years 1-5 | Hungry, 50 years | Band at the end | Bands that died out |
|---|---|---|---|---|---|
| None | 56% | 0.78 | 61% | 35 | 1 |
| Work not dependent on age (adults from 16 work fully) | 17% | 0.86 | 30% | 36 | 0 |
| Gathering 2.5 a day in place of 1.5 | 4% | 1.01 | 15% | 37 | 2 |
| No mending | 44% | 0.83 | 15% | 12 | 0 |
| No water fetching or limit | 47% | 0.79 | 54% | 39 | 0 |
| No spoilage | 49% | 0.76 | 54% | 33 | 0 |
| One common larder, no households or theft | 68% | 0.83 | 58% | 13 | 18 |
| No camp moves, same land | 61% | 0.75 | 65% | 38 | 0 |
| Burial at no cost | 55% | 0.78 | 62% | 40 | 0 |
| Store 30 days before stopping | 56% | 0.78 | 60% | 33 | 0 |

- **Too little food is brought in.** A founding band needs roughly 0.85 to 0.9 meals a person a
  day and gets 0.78, before spoilage.
- The gathering and hunting yields were set before work depended on age, which lowered what
  the band as a whole brings in. They were not revised.
- Better yields alone do not meet the hunger limit over 50 years: the band grows into it.
- No setup tried meets the criteria above.

## With the sourced work-by-age curve, 2026-12-30
The curve now comes from [K], Fig. 3 (research/behaviour-sources.md). 100 runs of 50 years.

| Curve | Hungry, years 1-5 | Hungry, 50 years | Dying before 5 | Band at the end | Births | Thefts per person a year |
|---|---|---|---|---|---|---|
| Guessed, as before | 56% | 61% | 41% | 35 | 77 | 4.8 |
| From the source | 58% | 62% | 43% | 33 | 66 | 5.0 |

- The source does not remove the hunger: the guess was already close.
- Against the criteria: 0% of runs pass the sustainability test. Survival passes in 77% of
  runs, renewal in 42%, eating in none, and the food stocks in none, so the land is also run
  down. Theft is about 50 times the limit.

## Sources
- [GK] [Gurven and Kaplan 2007, Population and Development Review 33(2)](https://gurven.anth.ucsb.edu/sites/secure.lsit.ucsb.edu.anth.d7_gurven/files/sitefiles/papers/GurvenKaplan2007pdr.pdf): Table 2 and the text around it.
- [K] [Kaplan, Hill, Lancaster and Hurtado 2000, Evolutionary Anthropology 9](https://www.unm.edu/~hkaplan/KaplanHillLancasterHurtado_2000_LHEvolution.pdf): Fig. 2 and the text on Fig. 3.
- [E] [Kraft et al. 2021, Science 374](https://doi.org/10.1126/science.abf0130): Fig. 2 and the text beside it.
- [R] [Reiff et al. 2025, Peer Community Journal 5, e17](https://doi.org/10.24072/pcjournal.521): abstract, methods, results and part of the discussion.

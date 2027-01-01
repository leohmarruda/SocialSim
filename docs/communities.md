# Reference communities

The basic module levels should handle small communities well: what they need to survive and
to last. These four say what "well" means. They are defined by how people get their living,
not by who they are; a real community is usually a mix.

Sources were read on 2026-12-30, each only as far as stated. Values "read off a chart" are
approximate.

## 1. Foraging band
**Status 2027-01-01: usable, not validated** (see [investigation.md](investigation.md)).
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
| Camp moves a year | median 5.5, mean 7.4, range 0 to 58 (312 societies); Hadza 6.5 to 7; Ache before settlement 75 to 100 | [S], text and Table 3; [GKr] |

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
| Storage and spoilage | yes | partly | partly | partly |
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
| The four sustainability conditions | 90% of runs pass | [spec.md](spec.md); "people eat" as accepted on 2027-01-01 |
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

## Which stock runs out, and drying and smoking, 2026-12-31
100 runs of 50 years. Average by year, as the band was before preserving.

- **The fish run out.** They fall in year 1 from half of what the lake holds to about 370 of
  5,000 and stay there; the catch drops from 10.9 meals a day in year 1 to about 2.9.
- Wild food stays at about two thirds of full across the four camps, so gathering is held
  back by the work there is, not the land. Game falls to about 40%.
- The camp moves only when wild food is low, never for game. With four times the wild land it
  moves less, and hunting falls from 4.0 to 1.2 meals a day.
- The land and game have still not been compared with what real foragers had: no source read.

One change at a time (share of person-days hungry over 50 years; 62% as it was):

| Change | Hungry |
|---|---|
| No spoilage | 58% |
| Every worker hunts | 60% |
| Wild land four times larger | 65% |
| Game land four times larger | 38% |
| Lake four times larger (the band shrinks to 20) | 27% |
| Gathering 2.5 a day in place of 1.5 | 16% |
| No mending (but the band shrinks to 13) | 11% |

**Drying and smoking** (now switched on): fish and game are smoked, which burns wood, and
gathered food is dried. Preserved food spoils 0.5% a day instead of 5%. These figures, the wood
per meal (0.05) and the one day of food kept fresh are guesses; the work is not counted.

| Setup | Hungry, years 1-5, without -> with | Hungry, 50 years, without -> with |
|---|---|---|
| As set | 58% -> 52% | 62% -> 57% |
| Gathering 2.5 | 5% -> 3% | 16% -> 11% |
| Gathering 2.5 and four times the game land | 0% -> 7% | 7% -> 9% |

- It helps a hungry band a little and does not make it sound.
- Where food is plentiful it can do slight harm, above all in the first years. Why is not known.
  One likely cause: the band stops getting food when its average store looks full.
- A first version that never handed preserved food to others did more harm (13% in the last row).

## Food brought in and land used, read 2026-12-31

**Food one adult brings in a day, kcal** ([K], Table 2; men and women, then their plain mean):

| Society | Men | Women | Mean |
|---|---|---|---|
| Anbarra | 2,742 | 1,174 | 1,958 |
| Hiwi | 3,489 | 916 | 2,202 |
| Onge | 4,000 | 1,021 | 2,511 |
| Gwi | 2,412 | 3,200 | 2,806 |
| Arnhem | 4,578 | 2,012 | 3,295 |
| Ache | 5,590 | 1,055 | 3,323 |
| !Kung | 3,221 | 3,864 | 3,543 |
| Nukak | 4,556 | 2,988 | 3,772 |
| Hadza | 8,089 | 4,397 | 6,243 |

- [E], across 14 foraging societies: men 3,879, women 2,243; 4.5 hours a day on getting food
  (range 2.6 to 7.0).
- [K] says the Hadza figures may be unrealistically high.
- Food eaten per person a day: 2,355 kcal assumed for the !Kung ([K], notes to Table 2).

**The model.** Over 100 runs its adults bring in about 1.1 to 1.3 meals a day (approximate:
the share of adults was estimated from the run files). If a meal is about 2,500 kcal (our
assumption), that is about 2,800 to 3,200 kcal: inside the real range, a little under the
middle. So the yields are **not clearly too low**, and raising gathering to stop the hunger
is not supported by these figures. It would be supported only for a band like the Hadza.

**Land.** [H] gives home range area against group size for 339 societies: ln(area in km²) =
4.44 + 0.70 ln(people) for all, and 4.61 + 0.64 ln(people) for those living mostly by
gathering. For 30 people both give about **900 km²**. The model's band has 10 km² of wild
food and 10 km² of game (four camps of 250 ha). The scatter in [H] is large (two orders of
magnitude at any group size; r² about 0.23), but the model is still far at the small end.
Enlarging the land alone would not work: yields per hectare would need to fall with it, and
the camp now moves only for wild food.

**Camp moves a year** (read later the same day): see the table for the foraging band.

## Moving camp for game, 2026-12-31
The camp now also moves when game runs low ("for_game"), but then only to a camp where
neither wild food nor game is under half. 100 runs of 50 years.

| Share of person-days hungry, 50 years | Without | With |
|---|---|---|
| As set | 57% | 62% |
| Gathering 2.5 | 11% | 13% |

- As set, with it on: moves a year 10 -> 17, people at the end 31 -> 37, dying before 5
  44% -> 41%, game left 868 -> 666. No band died out. Why hunger rises while the band grows
  is not checked; more mouths on the same food is one likely reason.
- A first rule, moving to whichever camp had more of the two together, was far worse: 99
  moves a year, gathering down from 17 to 7 meals a day, 71% hungry.
- How often real foragers move has not been read, so 17 a year is not checked.
- It does not cure the hunger.

## Why the band overfishes the lake, 2026-12-31
A hungry adult fishes whenever a day's catch (4 meals times the share of fish still there,
full from 1,000 fish) is at least a day's gathering (1.5). Fishing therefore stays worth it
until the stock is near 1.5 / 4 x 1,000 = 375. Nothing in the band holds anyone back.

| Catch per fisher per day at a full lake | Predicted stock | Stock in years 10-50 | Catch per day |
|---|---|---|---|
| 2 | 750 | 755 | 4.3 |
| 4 (as set) | 375 | 361 | 2.9 |
| 8 | 188 | 172 | 1.4 |

The better they are at fishing, the less they get from the lake.

- By our arithmetic the lake can give at most about 5 meals a day, at about 1,000-1,500 fish.
  The band needs roughly 30, so even a well-kept lake covers about a sixth.
- Closing the fishing under 1,200 fish: stock 1,201, catch 4.8, hunger over 50 years 62% -> 42%.
- A town quota of 4.5 a day left the stock at 3,300 and the catch at 2.9, with 67% hungry:
  split among all adults, much of it goes unused.
- The comparison ignored that only 80% of fishing days bring anything ("luck"). **Fixed**:
  stock 361 -> 449, catch 2.9 -> 3.4, hunger 62% -> 60%. The table above is from before.
- No custom of leaving a depleted lake alone is added: a basic simulation should not carry
  customs particular to one community (decided 2026-12-31).
- The four camps share one lake, so moving camp never rests it.

## Sources
- [S] [Smith et al. 2010, Current Anthropology 51](https://www.gurven.anth.ucsb.edu/sites/secure.lsit.ucsb.edu.anth.d7_gurven/files/sitefiles/papers/smithetal2010HGs.pdf): the section on production systems and Table 3; figures as compiled by Marlowe 2005.
- [GKr] [Greaves and Kramer, chapter 4, ANU Press](https://press-files.anu.edu.au/downloads/press/n4128/pdf/ch04.pdf): Hadza, 6.5 moves a year on average, range 4 to 20 (citing Marlowe 2010).
- [H] [Hamilton et al. 2007, PNAS 104](https://doi.org/10.1073/pnas.0611197104): Table 1 and the results; data from Binford 2001.
- [GK] [Gurven and Kaplan 2007, Population and Development Review 33(2)](https://gurven.anth.ucsb.edu/sites/secure.lsit.ucsb.edu.anth.d7_gurven/files/sitefiles/papers/GurvenKaplan2007pdr.pdf): Table 2 and the text around it.
- [K] [Kaplan, Hill, Lancaster and Hurtado 2000, Evolutionary Anthropology 9](https://www.unm.edu/~hkaplan/KaplanHillLancasterHurtado_2000_LHEvolution.pdf): Fig. 2 and the text on Fig. 3.
- [E] [Kraft et al. 2021, Science 374](https://doi.org/10.1126/science.abf0130): Fig. 2 and the text beside it.
- [R] [Reiff et al. 2025, Peer Community Journal 5, e17](https://doi.org/10.24072/pcjournal.521): abstract, methods, results and part of the discussion.

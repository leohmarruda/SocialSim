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

- The child deaths come mostly from hunger. Removing the extra early-life risk lowers them
  only to 50%, and more bands die out (44), since more mouths share the same food.
- With all on, the death rate of young children is near the target, but the band shrinks from
  30 to about 13 on average and is hungry far too often. **This is not yet a sound band.**
- With children eating first, adults starve and 55 of 100 bands die out (71% of children).
- Food spoiling lowers hunger here, probably because it holds numbers down before the land is
  overused. This has not been checked.

The first version of this file recorded 53% for the first setup, computed differently.

## Sources
- [GK] [Gurven and Kaplan 2007, Population and Development Review 33(2)](https://gurven.anth.ucsb.edu/sites/secure.lsit.ucsb.edu.anth.d7_gurven/files/sitefiles/papers/GurvenKaplan2007pdr.pdf): Table 2 and the text around it.
- [K] [Kaplan, Hill, Lancaster and Hurtado 2000, Evolutionary Anthropology 9](https://www.unm.edu/~hkaplan/KaplanHillLancasterHurtado_2000_LHEvolution.pdf): Fig. 2 and the text on Fig. 3.
- [E] [Kraft et al. 2021, Science 374](https://doi.org/10.1126/science.abf0130): Fig. 2 and the text beside it.
- [R] [Reiff et al. 2025, Peer Community Journal 5, e17](https://doi.org/10.24072/pcjournal.521): abstract, methods, results and part of the discussion.

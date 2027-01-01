# Sources for the behaviour numbers

Searched 2026-12-29. **Nothing here has been read in full.** Every figure comes from search summaries of abstracts, secondary citations or press coverage. Read the source before citing it or setting a parameter from it.

## Cooperating and free riding (our `temptation`, `contagion`)
- Public goods experiments: about 50% of people are conditional cooperators and about a third free ride ([Fischbacher, Gächter and Fehr 2001](https://econpapers.repec.org/RePEc:zur:iewwpx:016)). A later study gives 55% and 23% ([CeDEx paper](https://nottingham.ac.uk/cedex/documents/papers/2009-04.pdf)); across the US, Japan and Austria the shares vary widely (conditional cooperators 42 to 81%, free riders 8 to 36%).
- **For the model:** types of people (conditional, free rider, other) instead of one smooth "honesty". These are contribution games, not fishing quotas.

## Communication, penalties and commons
- [Janssen, Holahan, Lee and Ostrom 2010, Science](https://doi.org/10.1126/science.1183532): without communication people overharvest; communication helped strongly; stronger rules did not always help.
- **For the model:** we have no communication at all. This is probably the largest missing mechanism.
- [Cox, Arnold and Villamayor-Tomás 2010](https://doaj.org/article/4d0e363695e147a98796da286efd6a0a): review of 91 studies, design principles well supported. Graduated sanctions were **not** checked separately.

## Penalties and being caught (our `deterrence`, `detection`, `ban_days`)
- Certainty of punishment deters more than severity ([NIJ summary of Nagin](https://nij.ojp.gov/topics/articles/five-things-about-deterrence)). This is criminal justice, not commons.
- **For the model:** our fear term grows with detection only, which agrees in direction. Ban length deters nobody; a small severity effect is worth testing.

## Fishing rule compliance
- Legitimacy and personal morals predict compliance about as well as economic deterrence, and a small group breaks rules persistently (Kuperan and Sutinen, seen only as cited elsewhere).
- A [2024 review of co-managed small-scale fisheries](https://ecologyandsociety.org/vol29/iss4/art10/) counts case studies, not fishers, so it gives **no violation rate**.
- [Binary compliance measures hide why people break rules](https://ecologyandsociety.org/vol29/iss4/art39/).

## Hunger and rule breaking (our `hunger_push`)
- Poverty and food insecurity are named as pressures toward illegal fishing ([Pew 2022](https://www.pew.org/ru/research-and-analysis/issue-briefs/2022/11/more-than-100000-fishing-related-deaths-occur-each-year-study-finds)). **No causal estimate found.** A [2025 study of Indonesian fishers](https://link.springer.com/article/10.1007/s40152-025-00451-y) is worth reading.

## Who eats when food is short (our `sharing`)
- South Sudan: young children first, adult women last, even in scarcity ([study](https://pmc.ncbi.nlm.nih.gov/articles/PMC4096807)).
- South Asia: allocation between adults depends on income, status and season ([systematic review](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5480108/)).
- A Brazilian Amazon study found children better fed than their mothers; other studies find men favoured.
- **For the model:** some priority for children is supported. Adults getting *nothing* so that children eat fully is our assumption; weighted shares would be closer.

## Models to compare with
- [Janssen, DeCaro and Lee 2022, JASSS](https://doi.org/10.18564/jasss.4706): agent model of trust and communication in commons experiments, calibrated on data. **Best candidate to reproduce first.**
- [CoMSES model library](https://arbutus.comses.net/codebases/8a059ef7-7e5e-4d04-8643-075f15c07a29/): small commons models with code (norms, sanctions).

## Early-life deaths (our `infant_death_rate`, `infant_death_decline`)
- [Gurven and Kaplan 2007, Population and Development Review 33(2)](https://gurven.anth.ucsb.edu/sites/secure.lsit.ucsb.edu.anth.d7_gurven/files/sitefiles/papers/GurvenKaplan2007pdr.pdf), Table 2: Siler model, hazard = a1 exp(-b1 x) + a2 + a3 exp(b3 x). Average hunter-gatherer: a1 0.422, b1 1.131, a2 0.013, a3 1.47e-4, b3 0.086; 57% survive to 15. **Table 2 and the model description read** (2026-12-30); the rest of the paper not.
- **For the model:** by default we take a1 and b1 only, and the other terms stay our own. The foraging band takes all five (2026-12-31). The figures cover all causes, so they double count with the health, violence and disaster modules, and with the band's own deaths from hunger, thirst and childbirth.

## Wild food (our `gather.per_day`, `ecology.wild`)
- [Kraft et al. 2021, Science 374](https://doi.org/10.1126/science.abf0130), Fig. 2: Hadza women acquire about 2,100 kcal of food a day in about 5.7 hours of subsistence, men about 5,000 in 7; Tsimane about 4,200 (women) and 7,200 (men). These cover **all** subsistence, not gathering alone, and are read off the bars. **Only that figure and the text beside it read** (2026-12-30).
- **For the model:** 1.5 meals a gatherer-day is our order of magnitude, against 3.2 for fishing. Treating a woman's Hadza total as mostly gathered food is our assumption.
- **No figure found** for how much wild food land yields per hectare or how fast it regrows: `hectares`, `per_hectare`, `rate`, `seed_share` and `full_below` are guesses. Two searches, not exhaustive.

## Food brought in and eaten by age (foragers)
Read on 2026-12-30: [Kaplan, Hill, Lancaster and Hurtado 2000](https://www.unm.edu/~hkaplan/KaplanHillLancasterHurtado_2000_LHEvolution.pdf),
pages 156-163 (PDF read directly). Figure 3 averages the Ache, Hiwi and Hadza; values below
are **read off its curves**, so approximate. kcal a day, women / men.

| Age | 5 | 10 | 15 | 20 | 25 | 35 | 45 | 55 | 65 | 75 |
|---|---|---|---|---|---|---|---|---|---|---|
| Brought in | 50 / 50 | 400 / 200 | 1000 / 1300 | 1500 / 5000 | 1800 / 6000 | 1850 / 6600 | 2700 / 6400 | 2900 / 4300 | 2700 / 900 | 900 / 700 |
| Eaten | 1700 / 1800 | 2000 / 2200 | 2700 / 2800 | 2600 / 3000 | 2600 / 3200 | 2600 / 3200 | 2600 / 3200 | 2600 / 3100 | 2200 / 2500 | 1700 / 1900 |

- Table 2: adult production in ten societies ranges from about 2,400 to 8,100 kcal for men and
  900 to 4,400 for women (one society has no figure for women).
- Consumption in Figure 3 is not measured by person: it is total production shared out by body
  weight, so it cannot show hunger. The authors call the Hadza total probably too high.
- **Used:** the foraging band's work-by-age curve is the mean of the two sexes brought in, as
  a share of its peak at 45 (about 4,500 kcal, or 1.6 adult days of food at 2,900 kcal). That
  agrees with the model's 1.5 meals gathered a day, which was left as it was.
- **Not used:** eating by age. The model still gives children 0.6 of a meal and adults 1.
- **Not found:** spoilage of stored food, and any figure for theft.

## Not yet searched
Fish life history (birth and death rates by species), birth and death rates in small pre-industrial communities, hunter-gatherer food sharing.


## Walking and foraging distance (read 2027-01-01, for the movement cost of H7)
- [Wood et al. 2021, Nature Human Behaviour 5](https://doi.org/10.1038/s41562-020-01002-7), Hadza GPS, 2,078 person-days: adult women walked 7.6 km a day, men 12.9 km (men 14.3 km at age 25). This is **all** walking over an average 11.49 recorded hours, in camp too. **Only the figures found by searching the text were read** (Discussion). PDF: `research/papers/wood-2021-hadza-gps.pdf`.
- [K] (Kaplan et al. 2000), text: Ache men walk about 15 km a day.
- Day-trip radius, **secondhand, primary not read**: Binford (1982) suggested 10 km; a review cites Kelly (2013) for an effective radius of about 5 to 7 km.
- Walking speed of foragers: **no figure found** (one search; the paper likely to hold it was behind a browser check). Any speed in the model is an assumption.

**What the yields already include.** The yields rest on food brought in per person per day ([K] Fig. 2 and Table 2, Kraft Fig. 2). Those are whole days, so **walking is already inside them**, at the distances those people walked (about 8 to 15 km a day for the Hadza and Ache). [K] also says its Hiwi return rates count walking to and from the patch. So a walking cost must not be subtracted on top. It should change the yield only as the walk differs from the walk in the source:
yield = source yield x (working hours - walk here) / (working hours - walk in the source).
At the model's present land this would raise yields, because its ground is far smaller than what those people covered. That is a reason to fix the land and the walk together, from the same societies.

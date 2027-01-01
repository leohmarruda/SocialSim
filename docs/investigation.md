# Why is the foraging band hungry?

## Closed 2027-01-01: usable, not validated
- The food accounting adds up. With published risks of death the band survives.
- It is hungry mostly because it grows until food runs short (H4). A limit on births from body
  reserves brings it close to fed (H12), with bodies that stay thinner than real ones would.
- It fails the every-year sustainability test, with or without reserves.
- What would settle the rest is data we do not have: [research-request.md](research-request.md).
- **Use the band** to compare settings with each other. **Do not** quote its hunger or its
  hunger deaths as what foragers experience. `walk` and `reserves` are off unless set.

A planned investigation, started 2026-12-31. Earlier changes, tried one after another, are in
[communities.md](communities.md): none cured the hunger.

## Method
- One hypothesis at a time, with the prediction and the pass mark written before the run.
- Start from the simplest band that shows the question, then add parts back one at a time.
- One change per run, same seeds, 100 runs. Report years 1, 2-5 and 6-10 apart; go to 50
  years only for questions about growth or depletion.
- A change to the model is kept only if it corrects something wrong or has a source. Never to
  make a result come out. No customs particular to one community.

## Steps

| # | Question or hypothesis | Test | Narrows to |
|---|---|---|---|
| V1 | Does the food add up: brought in = eaten + spoiled + still stored + lost? | record eaten and spoiled; check each year | a bug, or go on |
| V2 | "Hungry" counts any day short of a full meal. How big is the shortfall? | record meals eaten as a share of meals needed | whether this is starvation or small daily gaps |
| H1 | A band of 30 with no births or arrivals can be fed (under 5% hungry) | births and arrivals off | pass: growth is the cause (H4). Fail: supply or work (H2, H3) |
| H2 | Work limits the food, not the land | double the workers' yield, then the land, one at a time | if yield matters and land does not, H3 |
| H3 | Work is lost to mending, mourning, water and camp moves | switch off each | which task, if any |
| H4 | The band grows until food runs short, so any gain becomes more people | compare people and hunger after gains; births against sources | whether "under 5% hungry" can be met without another limit on numbers |
| H5 | Fish, game or wild food run down over the years | 50 years, stocks by year | which stock, and whether the rules allow recovery |
| H7 | Land size sets how much the band can get and how big it grows (after H4) | vary land widely, with walking time growing with the area; needs yields per area from a source | where hunger and band size stop responding |
| R | Add the parts back one at a time | each part on top of the last working band | the first part that breaks it |

Stop at the first step that fails, explain it, then continue.

## Results

### V1: passes (2026-12-31)
What the food module takes in is eaten, spoils or is still in store (largest yearly gap about
0.000000001 meals). It matches what the work module says was brought in to within 0.03%, the
rest being the last day's food, not yet counted. A test now checks the balance. Theft, gifts
and sharing only move food.

### V2: the shortfall is mostly small (2026-12-31)
The band as set, 100 runs of 50 years. "Under half" is the share of person-days with less
than half a meal.

| Years | People | Meals needed a day | Eaten, of needed | "Hungry" days | Under half |
|---|---|---|---|---|---|
| 1 | 31 | 26.0 | 97% | 18% | 1% |
| 2-5 | 34 | 28.8 | 87% | 57% | 5% |
| 6-10 | 37 | 31.1 | 85% | 63% | 5% |
| 11-50 | 39 | 33.1 | 86% | 60% | 6% |

- "Hungry on most days" means mostly a day some way short of a full meal, not starvation.
- When food is short, next to none is left to spoil or store.
- To decide: should the sustainability test count the size of the shortfall, not only the days?
  That would change [spec.md](spec.md), so it is not done here.

### H1: fails in the early years (2026-12-31)
100 runs of 10 years, births and arrivals off.

| Years | Hungry | People | Meals needed a day | Meals brought in a day |
|---|---|---|---|---|
| 1 | 16% | 30 | 25.8 | 26.0 |
| 2-5 | 24% | 29 | 26.2 | 25.0 |
| 6-10 | 7% | 28 | 26.4 | 26.5 |

The first figures given for H1 (30%, 35%, 12%) came from a program built before the fishing
fix, and were wrong.

- Growth is not needed for hunger, so H4 is not the first cause.
- Over years 2-5 the fixed band gets 96% of what it needs. The growing band gets 87%.
- In year 1 it takes in as much as it needs and is still hungry 16% of days: the food does
  not reach everyone on every day. Why is not checked (luck in the hunt, or households).
- The total hardly changes when the catch falls from 11.2 to 3.5 a day: gathering rises to
  fill the gap. This points to the work available (H2), not yet tested.
- Hunger falls in years 6-10, probably as founding children reach working age. Not checked.
- With no mending or no spoilage, the figures hardly change.

**Next:** H2. The uneven days of year 1 are a second question, to add as H6 if H2 does not
explain them.

### H2: prediction, written before the run (2026-12-31)
The fixed band (no births or arrivals), 100 runs of 10 years, years 2-5.
**H2 holds** if doubling the yield of a day's work raises the food brought in by at least 10%
and takes hunger under 5%, while doubling the land or the lake raises the food brought in by
less than 5%. "Yield" is gathering, hunting and fishing per day; each is also doubled alone.

### H2: passes by the letter, but land matters too (2026-12-31)
Years 2-5. The fixed band needs 26.2 meals a day.

| Change (doubled) | Meals brought in a day | Change | Hungry | Gathered / hunted / fished |
|---|---|---|---|---|
| None | 25.0 | | 24% | 17.0 / 4.6 / 3.5 |
| All three yields | 27.5 | +10% | 4% | 19.6 / 4.4 / 3.4 |
| Gathering yield | 27.4 | +10% | 0% | 22.7 / 0.0 / 4.7 |
| Hunting yield | 25.7 | +3% | 17% | 18.8 / 3.3 / 3.5 |
| Fishing yield | 24.9 | 0% | 26% | 18.5 / 4.6 / 1.9 |
| Wild and game land | 26.2 | +5% | 8% | 13.2 / 9.5 / 3.5 |
| Lake | 25.3 | +1% | 19% | 12.7 / 4.6 / 8.0 |

- All three marks are met: yields +10% and 4% hungry; land +4.8% and lake +1.2%.
- **The mark was badly chosen.** People stop getting food once they have enough, so the food
  brought in cannot rise much above need. Land alone takes hunger from 24% to 8%.
- So **work and game land both limit the band.** Gathering is held back by work. Hunting is held
  back by the game: more land doubles the catch, while a better hunter gets less in all.
- The shortfall is small (about 5% of need), so a small gain of either kind closes most of it.
- Doubling the gathering yield ends hunting, since gathering then pays better. That is the same
  rule that emptied the lake: each person takes the best return that day.

**Next:** H3, work lost to other tasks. The land against real foragers' (far smaller, see
[communities.md](communities.md)) is now worth testing with a source for yields per area.

### H3: pass mark, written before the run (2026-12-31)
The fixed band, 100 runs of 10 years, years 2-5 (24% hungry as set).
**H3 holds** if with all four tasks costing no time, hunger is under 5%. A task **matters** if
switching off its cost alone takes at least 5 points off hunger. Tasks: mending, burial and
mourning, carrying water, and the day lost to a camp move (the move still happens).

### H3: holds (2026-12-31)
Years 2-5, the fixed band.

| Cost switched off | Hungry | Eaten, of needed |
|---|---|---|
| None | 24% | 95% |
| Mending | 23% | 95% |
| Burial and mourning | 24% | 95% |
| Carrying water | 5% | 99% |
| The day lost to a camp move | 15% | 98% |
| All four | 2% | 100% |

- **Water and camp moves matter; mending and burial do not.**
- Carrying water takes 5% of each day and the 14 moves a year about 4% of days, against a
  shortfall of about 5%.
- Both inputs are unsourced: the time to fetch water (0.05 of a day) is a guess, and how often
  foragers move has not been read. Neither is changed to make the band pass.
- The move was made free with a temporary build; the code is as before.

**So far:** a band that does not grow is a little short of food because a few percent of its
work goes on water and moving, on game land that is probably too small. No single error
explains it. **Next:** find sources for water-fetching time, moves a year and yields per area;
then H4, whether a growing band eats up any gain.

### H4: pass mark, written before the run (2026-12-31)
The growing band (births and arrivals as set), 100 runs of 50 years, compared over years 41-50.
**H4 holds** if each gain that fed the fixed band (no water cost; gathering yield doubled; wild
and game land doubled) gives at least 10% more people, and hunger stays above 5%.

### H4: holds for land, fails for yield (2026-12-31)
The growing band, years 41-50. "Plentiful water" is ten times the source's inflow.

| Change | People | Hungry | People, plentiful water | Hungry, plentiful water |
|---|---|---|---|---|
| None | 38.5 | 59% | 39.0 | 59% |
| No water cost | 37.2 | 45% | | |
| Gathering yield doubled | 37.5 | 8% | 38.0 | 9% |
| Wild and game land doubled | 35.4 | 38% | **75.0** | **64%** |

- **As marked, H4 fails:** no gain gave 10% more people.
- **With doubled land the cause was water.** Deaths from thirst appeared in 98 of 100 runs (5
  before). A band of more than about 40 outgrows the source in the dry season of a dry year.
  With plentiful water the band nearly doubles and is as hungry as before: **land turns into
  people**, so more land alone cannot end hunger.
- **A better yield does not turn into people.** Numbers rise at first (44.5 in years 11-20,
  against 39.5) and then fall back, with less wild food left standing. Likely the land is drawn
  down; not tested (H5).
- The source's inflow (150) is a guess, and it is a second limit on numbers, unnoticed until now.

**Next:** H5, stocks over the years, with the gathering gain. Then H7, land size, which must
vary water with it.

### H5: pass mark, written before the run (2026-12-31)
The growing band, 100 runs of 50 years, as set and with the gathering yield doubled, both with
plentiful water. **H5 holds** if wild food, game or fish in years 41-50 is under half of full
and at least 10% below years 2-5. Also recorded, as another explanation of gains that fade: the
share of people under 16.

### H5: stocks fall early, then hold (2026-12-31)
Share of full, plentiful water. All in the growing band.

| Years | As set: wild / game / fish | Gathering doubled: wild / game / fish |
|---|---|---|
| 1 | 78 / 37 / 9% | 56 / 100 / 18% |
| 2-5 | 68 / 36 / 9% | 46 / 91 / 16% |
| 11-20 | 59 / 32 / 9% | 36 / 51 / 12% |
| 41-50 | 58 / 31 / 9% | 45 / 64 / 14% |

- **No stock keeps running down over 50 years.** Most of the fall is in the first years.
- The mark did not say whether "10% below" meant points or a share. In points, H5 fails for
  every stock. As a share, game (as set, 36 -> 31%) and fish (gathering doubled, 16 -> 14%) just
  pass. Either way the fall is small.
- Fish end at 9% of full as set and never recover, as the fishing rule implies.
- **The gathering gain fades** (45.3 people in years 11-20, 38.0 in 41-50). Two things coincide,
  not yet separated:
  - **camp moves rise from 11 to 72 a year**, each losing a day's work: up to a fifth of all
    days;
  - under-16s rise from 41% to 48% of the band, so more eaters for each worker.
- So the camp rule is suspect: it moves whenever a patch is under half and another is better,
  however little better.

**Camp moves, read after this run** ([communities.md](communities.md)): median 5.5 a year,
mean 7.4, range 0 to 58 over 312 societies, the Hadza 6.5 to 7, the Ache before settlement 75
to 100. The model's 14 to 20 as set is above the average but usual enough; 54 to 72 with
doubled gathering is like the Ache only. An earlier note here that no real band would move so
often was wrong.

**Next:** test the gathering gain with moves limited, to separate the two causes. Then H7.

### H5a: pass mark, written before the run (2026-12-31)
As H5, with and without a cap on camp moves (a move is decided only every 52nd day, so at most
7 a year). **The moving is why the gathering gain fades** if, with the cap, people in years
41-50 are less than 8% below years 11-20 (16% without) and at least 10% above the capped band
with gathering as set.

### H5a: fails; moving is not why the gain disappears (2026-12-31)
People, with plentiful water. The cap held moves to 6.5-7 a year.

| Band | Years 11-20 | Years 41-50 | Hungry, 41-50 | Hunger deaths per 1,000 a year, from year 11 |
|---|---|---|---|---|
| As set | 39.5 | 39.0 | 59% | 27 |
| As set, moves capped | 38.6 | 38.6 | 60% | 26 |
| Gathering doubled | 45.3 | 38.0 | 9% | 39 |
| Gathering doubled, moves capped | 34.5 | 34.3 | 10% | 35 |

- With the cap the band no longer rises and falls, but it is **smaller than as set** (34.3 against
  38.6), so the second mark is not met. Frequent moving is what lets the gain show at first.
- **The better-gathering band is hungry on far fewer days and yet starves more.** It has more
  births and more children, who are more of its dead (59% against 51%).
- So "days hungry" does not tell how dangerous the hunger is. A death needs hunger to build up,
  which it does only over unbroken days. A likely cause, **not checked**: with hunting ended, the
  band depends on seasonal wild food and has long lean stretches instead of many small gaps.
- The camp rule matters little as set: the cap changes nothing there.

**Next:** record how long unbroken hungry stretches last, by season (this also answers the
open question under V2).

### H6: prediction, written before the run (2026-12-31)
Why does the better-gathering band starve more? A person risks death once the meals missed
since their last full meal pass 20. **The guess holds** if, with gathering doubled, unbroken
hungry stretches are longer than as set, and at least two thirds of the person-days past that
line fall in the second half of the year, when wild food grows slowly.

### H6: the guess fails (2026-12-31)
From year 11, plentiful water. Quarters of the model year; wild food grows fast in the first two
and slowly in the last two. "Past the line" is the share of person-days with more than 20
meals missed since the last full one.

| Band | Days hungry, quarters 1-4 | Past the line, quarters 1-4 | Mean stretch | Longest in a year |
|---|---|---|---|---|
| As set | 67 / 55 / 58 / 64% | 0.39 / 0.03 / 0.02 / 0.18% | 8.6 days | 59 |
| As set, moves capped | 70 / 58 / 57 / 64% | 0.41 / 0.05 / 0.02 / 0.09% | 11.7 | 58 |
| Gathering doubled | 22 / 1 / 2 / 21% | 0.85 / 0.00 / 0.00 / 0.12% | 1.9 | 22 |
| Gathering doubled, capped | 22 / 2 / 2 / 14% | 0.77 / 0.00 / 0.00 / 0.07% | 4.5 | 17 |

- **Stretches are shorter, not longer**, with gathering doubled.
- **The danger is in quarter 1**, not the second half. It follows the slow-growing half, so wild
  food is probably at its lowest then; stocks by quarter are not recorded to show it.
- Still, the better-gathering band has about half as much time again past the line as the band as
  set, nearly all in quarter 1. This fits its higher hunger deaths.
- A stretch of about three weeks that passes 20 missed meals means next to nothing to eat. A
  band that is 22% hungry should not have that unless **food fails to reach some households**.
  That is the next thing to test.

**Next:** hunger by household in quarter 1: who gets nothing, and whether there is food elsewhere
in the band at the same time.

### H6a: predictions, written before the run (2026-12-31)
Quarter 1, from year 11. **Food fails to reach some households** if people past the line eat
under a quarter of a meal a day while others in the band have food to spare. A second guess, from
reading the code: some "hungry" days may be full meals lost to rounding in the sharing sums.

### H6a: not shown (2026-12-31)
Quarter 1, from year 11, plentiful water, from a temporary build.

| | As set | Gathering doubled |
|---|---|---|
| Person-days hungry | 68% | 24% |
| Past the line | 0.38% | 0.74% |
| Meal eaten on those days, mean | 0.62 | 0.48 |
| Those days with under a quarter meal | 12% | 33% |
| Household size, past the line (adults) | 3.3 (1.8) | 4.2 (1.9) |
| Band's food in store after meals, all quarter-1 days | 0.3 days | 4.1 days |
| Hungry days that are only rounding | 1.5% | 2.6% |

- **The first prediction fails as written:** past the line people eat about half a meal, not under
  a quarter.
- With gathering doubled the band does hold food in quarter 1, but this was averaged over all
  days, **not only the days someone was past the line**. So it does not show that food was there
  while they went short.
- **Households keeping three days of food before giving is not the cause.** Keeping one day left
  hunger deaths no lower (gathering doubled: 39 -> 42 per 1,000 a year; as set: 27 -> 24).
- **Rounding is a real fault, though small:** a meal of 0.999999999 counts as missed, so the
  meals missed are not reset. Not yet fixed.

**Next:** fix the rounding; then record the food in other households on the very days someone
is past the line.

### H6b: prediction, written before the run (2026-12-31)
After the rounding fix. **Food fails to reach the starving** if, on at least half of the
person-days past the line (quarter 1, from year 11), other households hold after meals at least
as much food as that person's household was short that day.

### Rounding fixed (2026-12-31)
A share a hair under 1 now counts as a full meal, also under the "children first" and "adults
first" rules, where it could have left a person with nothing.
- 27 stored results changed, in 9 experiments, the village ones included. Earlier reports and the
  tables above were made before the fix; how much their figures move is not measured.
- It also showed that **in the band, fresh food never rots**: households keep one day fresh,
  which is today's meal, and preserve the rest. A test of spoilage had passed only through
  rounding noise, and now checks spoilage without preserving.

### H6b: fails (2026-12-31)
Quarter 1, from year 11, plentiful water, after the fix, from a temporary build.

| On person-days past the line | As set | Gathering doubled |
|---|---|---|
| Others hold at least what the household is short | 37% | 18% |
| Mean shortfall of the household, meals | 1.03 | 1.70 |
| Mean food others hold after meals (all of it preserved) | 1.60 | 0.57 |
| Share of the band fed in full that day | 12% | 9% |

- **The starving days are mostly days when the whole band is short.** About nine people in ten
  get less than a full meal.
- Food does sit with others on a part of those days (37% as set), held as preserved stores under
  the three-day rule. Keeping one day instead changed hunger deaths little (H6a).
- So the danger is a **lean season the band cannot bridge**: too little is put by before it.

**Next:** why stores are not built up in the good quarters. People stop getting food once the
average store looks full (10 days wanted), and the work of preserving is not counted.

### H6c: prediction, written before the run (2026-12-31)
Why are stores not built up? **As set**, there is nothing to build from: food brought in does not
exceed the need in any quarter. **With gathering doubled**, people stop because the store has
reached the 10 days wanted on most days of quarters 2 and 3. Wanting 60 days then gives a larger
store in quarter 1 and fewer hunger deaths.

### H6c: partly holds, and more store does not help (2026-12-31)
From year 11, plentiful water. Store recorded every fifth day by a temporary build.

| Band, days of food wanted | Food in, of need, quarters 1-4 | Store in days, quarters 1-4 | Hunger deaths per 1,000 a year |
|---|---|---|---|
| As set, 10 | 85 / 88 / 88 / 82% | 0.4 / 0.6 / 0.6 / 0.4 | 27.4 |
| As set, 60 | 85 / 89 / 89 / 82% | 0.4 / 0.6 / 0.5 / 0.4 | 26.6 |
| Gathering doubled, 10 | 95 / 107 / 102 / 92% | 4.4 / 8.2 / 8.6 / 5.7 | 39.7 |
| Gathering doubled, 60 | 98 / 128 / 111 / 93% | 15.7 / 25.2 / 30.3 / 22.3 | 39.5 |

- **As set, holds:** food never exceeds the need in any quarter, so nothing can be put by.
- **Gathering doubled, fails as written:** the store had reached 10 days on only about a quarter
  of days in quarters 2 and 3. Wanting 60 days does build far larger stores.
- **The larger stores save no one:** hunger deaths stay the same.

**A likely reason, from arithmetic more than from any one mechanism.** The band stays near 40
people in all these runs. A population that does not grow has about as many deaths as births
and arrivals. Births need a well-fed mother, so more food at some seasons means more births, and
the land then cannot feed them all. Hunger deaths would then be set by **how many are born**, and
not mainly by how food is stored or shared. This fits the better-gathering band, which has both
more births and more hunger deaths. **Not yet tested.**

**Next:** compare births per woman with published foragers (mean 5.4, median 5.5 over 47
societies, [S] in [communities.md](communities.md)), and vary the chance of conceiving to see
whether hunger deaths follow it.

### H8: pass mark, written before the run (2026-12-31)
Births per woman is the sum over ages of births per woman-year, from year 11, plentiful water,
against the published mean of 5.4. The chance of conceiving (0.004 a day as set) is halved and
doubled. **Hunger deaths are set by births** if halving it cuts hunger deaths per 1,000 by at
least a quarter, doubling it raises them by at least 15%, and the number of people changes by
less than 15%.

### H8: close, but fails on one mark (2026-12-31)
From year 11, plentiful water. Deaths and births per 1,000 people a year.

| Chance of conceiving a day | Births per woman | People | Hungry | Births | Hunger deaths | All deaths | Dying before 5 |
|---|---|---|---|---|---|---|---|
| 0.001 | 3.1 | 36.9 | 34% | 27 | 16.0 | 31.1 | 36% |
| 0.002 | 4.1 | 37.7 | 48% | 34 | 22.2 | 38.4 | 38% |
| 0.004 (as set) | 5.2 | 38.6 | 59% | 41 | 27.4 | 45.2 | 40% |
| 0.008 | 6.3 | 38.6 | 66% | 47 | 32.3 | 52.2 | 44% |

- **Births per woman as set (5.2) is close to the published mean** of 5.4.
- Hunger deaths and hunger rise and fall with births, while the number of people hardly changes.
- **The marks:** doubling raised hunger deaths 18% (mark: 15%); halving cut them 19% (mark: 25%,
  **missed**). The response is there, but weaker than marked.
- So the band is hungry mostly because it has more children than the land can feed, at a
  realistic number of births. Deaths from other causes are only about 16 to 20 per 1,000 a year.
- **The likely gap: the band has too few other causes of death.** Illness, injury and violence
  are not switched on as separate risks. With them, fewer deaths would be left for hunger to
  cause, with no change to food. Lowering births to hide this would be tuning the result.

**Next:** read what foragers die of ([GK] in [communities.md](communities.md)) and compare
with the model's death risks by age.

### What children eat, and what foragers die of (2026-12-31)
**Meals.** The model gives everyone under 16 a meal of 0.6 of an adult's. [K] puts young children
at 0.3 of a young adult's consumption, rising with age; the shape between is not read here.
Plentiful water, from year 11:

| Child's meal | People | Hungry | Births a year | Hunger deaths per 1,000 | Share of deaths from hunger |
|---|---|---|---|---|---|
| 0.6 (as set) | 38.9 | 59% | 1.58 | 27.4 | 61% |
| 0.45 | 43.1 | 50% | 1.91 | 28.6 | 60% |
| 0.3 | 47.0 | 32% | 2.25 | 31.0 | 61% |

Smaller meals feed more people and cut hungry days, but **hunger stays at about 61% of deaths**.

**Causes of death** ([GK], Table 5, 3,328 deaths in forager and forager-horticulturalist
groups): illness about 70%, violence and accidents 19%, degenerative disease 9%, other 2%.
Starvation has no line of its own; the authors say malnutrition and infection are hard to
separate.

| Cause | Published | The model as set |
|---|---|---|
| Illness and degenerative disease | about 79% | 39% (with old age) |
| Violence and accidents | 19% | none |
| Hunger alone | not listed (at most within 2% "other") | 61% |

- **This is the clearest fault found.** In the model hunger kills directly and does most of the
  killing. In the sources people die of illness, which poor food makes more likely.
- Proposed: risks of illness and accident by age taken from [GK]; hunger raises the risk of
  illness and kills directly only when it is long and severe. Then meals by age.

### H9: new death rules, marks written before the run (2026-12-31)
Added one at a time, each on the one before: (1) adult risks of death from [GK] Table 2 (the
average hunter-gatherer); (2) hunger multiplies that risk, and kills directly only after far
more missed meals; (3) meals that grow with age, from [K]. Births from year 11, plentiful water.
**The band is better if** direct hunger is under 10% of deaths, 50 to 64% survive to 15 (published
57%), 30 to 40% die before 5 (published about 35%), and fewer than 10 of 100 bands die out.

### H9: meets the marks; two settings behind it are guesses (2026-12-31)
From year 11, plentiful water, 100 runs of 50 years. No band died out in any row.

| Step | People | Days hungry | Hunger, share of deaths | Die before 5 | Survive to 15 |
|---|---|---|---|---|---|
| As set before | 38.9 | 59% | 61% | 40% | 47% |
| 1. Published risks | 36.4 | 57% | 30% | 38% | 49% |
| 2. and hunger worsens illness | 40.8 | 63% | 8% | 38% | 54% |
| 3. and meals by age (**adopted**) | 41.7 | 62% | 9% | 37% | 54% |
| 3 with no hunger effect on illness | 43.2 | 65% | 14% | 34% | 56% |
| 3 with three times the effect | 39.8 | 59% | 4% | 40% | 52% |
| 3 with direct death after 30 missed meals | 39.9 | 60% | 21% | 37% | 51% |

- **Sourced:** the adult risks ([GK], Table 2, average hunter-gatherer) and the start of the meal
  curve ([K]: young children 0.3). **Guessed:** that hunger doubles the risk at 20 meals missed,
  that it kills directly after 60, and the straight line from 0.3 at birth to 1 at 18.
- Survival figures hold across the guesses. **Hunger's share of deaths does not**: it is under
  10% only with direct death after 60 missed meals and hunger worsening illness.
- **The band is still hungry on 62% of days.** What changed is what that does to it.
- The published risks cover every cause, so the band's thirst and childbirth deaths are counted
  twice; both are small.
- Only the foraging band uses these settings. Other experiments behave as before.

### H10: do the H9 results depend on the two guesses? Marks written before the run (2027-01-01)
H9 varied each guess once. H10 crosses them: `hunger_illness` 0, 0.5, 1, 3 and `starve_after`
30, 60, 90, each with 100 runs of 50 years, otherwise as in H9 (`reports/h10_guesses.py`).

- **Prediction:** in all 12 cells 50 to 64% survive to 15, 30 to 40% die before 5 (42% at most
  where the effect is strongest) and fewer than 10 of 100 bands die out. Hunger's share of
  deaths falls as either setting rises and is under 10% only in part of the grid.
- **The survival results stand** if all 12 cells meet the three H9 marks for survival, death
  before 5 and bands dying out. Any cell that misses one is reported as a dependence on a guess.
- Nothing is tuned to the result: the adopted settings stay whatever the grid shows.

### H10: fails in one cell of 12; survival to 15 depends slightly on the guesses (2027-01-01)
Plentiful water, from year 11, 100 runs of 50 years per cell (`results/h10.txt`).

| `hunger_illness` | `starve_after` | People | Bands died out | Days hungry | Hunger, share of deaths | Die before 5 | Survive to 15 |
|---|---|---|---|---|---|---|---|
| 0 | 30 | 40.2 | 0 | 60% | 26% | 36% | 51% |
| 0.5 | 30 | 40.0 | 0 | 61% | 23% | 36% | 51% |
| 1 | 30 | 39.9 | 0 | 60% | 21% | 37% | 51% |
| 3 | 30 | 38.3 | 0 | 57% | 14% | 40% | **49%** |
| 0 | 60 | 43.2 | 0 | 65% | 14% | 34% | 56% |
| 0.5 | 60 | 42.4 | 0 | 64% | 12% | 36% | 56% |
| 1 (adopted) | 60 (adopted) | 41.7 | 0 | 62% | 9% | 37% | 54% |
| 3 | 60 | 39.8 | 0 | 59% | 4% | 40% | 52% |
| 0 | 90 | 44.3 | 0 | 67% | 7% | 33% | 59% |
| 0.5 | 90 | 43.3 | 0 | 65% | 5% | 34% | 58% |
| 1 | 90 | 42.4 | 0 | 64% | 3% | 36% | 57% |
| 3 | 90 | 40.2 | 0 | 60% | 1% | 39% | 53% |

- **By the mark, the survival results do not stand across the whole grid.** With hunger
  worsening illness most (3) and direct death soonest (30), 49.3% survive to 15, under the 50%
  mark. The miss is 0.7 points, and the prediction of 50 to 64% in all cells was wrong there.
- **The other marks are met in all 12 cells:** 33.4 to 39.9% die before 5 (two cells are within
  0.2 points of the 40% limit) and no band died out.
- **Hunger's share of deaths depends strongly on both guesses**, as predicted: 1 to 26%, falling
  as either rises. It is under 10% in 6 of the 12 cells, including the adopted one.
- The band is still hungry on 57 to 67% of days in every cell.
- The adopted settings are unchanged.

### H7: design worked through, not run (2027-01-01)
The yields already include the walking of the societies they come from (behaviour-sources.md),
so a walking cost can only charge the difference from that walk:
yield = source yield x (hours - walk) / (hours - source walk).

Arithmetic, not a model run. Assumed: a 6.5 hour day on food, 4.5 km/h (no source), a source
round trip of 10 km (between the Hadza women's and men's daily walking), four camps with
round grounds that do not overlap, food spread evenly.

| Total land | Round trip | Yield against the source's |
|---|---|---|
| 10 km² (as labelled now) | 1.2 km | 146% |
| 450 km² | 8 km | 110% |
| 900 km² (published for 30 people) | 11 km | 93% |
| 1800 km² | 16 km | 69% |

- **At the published land size the cost is close to what the yields already contain.** The
  model uses the yields as they are, so for walking it already behaves like a band on real-sized
  ground. Its "10 km²" only sets the size of the stocks, together with a guessed food per
  hectare; ten times the land with a tenth of the food per hectare is the same model.
- **With total food held fixed, more land can only make the band worse off**, by the table.
  Running it would repeat the arithmetic. With food per hectare held fixed, more land is more
  food, which H4 tested.
- A day lost to a camp move also fits: camps 900 km² apart by four are about 15 km from each
  other, about a day's walk.
- **Where walking could matter:** if the ground near camp empties first, the walk grows as the
  band eats it down, and a large band pays more than a small one. The model has no such thing:
  a stock is equally easy to reach until it is low. **[proposed]**, not built.

### H7b: the walk grows as the ground empties. Marks written before the run (2027-01-01)
Built as an ecology setting, `walk`. Ground empties from the camp outward, so with a share s of
a patch's stock left the food starts at R x sqrt(1 - s), R being the patch's radius. A round
trip longer than the source's 10 km comes out of a 6.5 hour day at 4.5 km/h; a shorter one
changes nothing, so no cell gains from walking. Speed, hours and shape are assumptions.
100 runs of 50 years a cell, people counted as the mean of years 11 to 50
(`reports/h7_walking.py`). "Total land" is the gathering ground of four camps; game has as much.

| Cell | Walk | Total land | Food |
|---|---|---|---|
| A (as now) | off | any | as now |
| B, C | off | any | half, double |
| D, E, F | on | 450, 900, 1800 km² | as now |
| G, H | on | 450, 1800 km² | half, double (the same per hectare as E) |

- **Walking limits band size if** doubling land and food together, from E to H, adds less than
  half as many people (as a share) as doubling food without walking, from A to C.
- **Predictions:** D is within 3% of A; E has under 10% fewer people than A; F has at least 10%
  fewer; days hungry fall in no cell with walking, against the cell without it and the same food.
- The yields, and the food per hectare behind the totals, are not tuned to any result.

### H7b: walking matters on large land, but misses the main mark (2027-01-01)
100 runs of 50 years a cell (`results/h7.txt`). No band died out.

| Cell | Walk | Total land | Food | People | Days hungry | Under half a meal | Gathered a day | Round trip, km |
|---|---|---|---|---|---|---|---|---|
| A | off | any | as now | 41.7 | 62% | 7.6% | 21.6 | - |
| B | off | any | half | 24.8 | 57% | 9.9% | 12.1 | - |
| C | off | any | double | 49.2 | 53% | 5.5% | 22.4 | - |
| D | on | 450 km² | as now | 42.0 | 63% | 7.7% | 21.6 | 6.5 |
| E | on | 900 km² | as now | 40.8 | 65% | 8.1% | 20.3 | 8.8 |
| F | on | 1800 km² | as now | 36.6 | 71% | 14.9% | 15.5 | 10.1 |
| G | on | 450 km² | half | 24.8 | 58% | 10.1% | 11.9 | 7.0 |
| H | on | 1800 km² | double | 44.8 | 62% | 14.9% | 15.8 | 6.9 |

- **Main mark, not met:** from E to H (twice the land and food, walking) the band grows 9.8%;
  from A to C (twice the food, no walking) 18.0%. The mark was under half, 9.0%.
- **Predictions, all held:** D is within 1% of A; E has 2% fewer people than A; F has 12%
  fewer; hunger fell in no cell through walking.
- So walking takes roughly half of what more land would give, and on 1800 km² doubles the
  person-days under half a meal. At the published 900 km² it changes little.
- The trip is the average for gathering. Speed, day length, the circular ground and the food
  per hectare are assumptions; none was varied.
- The foraging band experiment is unchanged: `walk` is off unless an experiment sets it.

### H11: would real foragers pass "people eat"? Marks written before searching (2027-01-01)
The band eats about 85% of what it needs and has about 7% of person-days under half a meal.

- **Real foragers go short about as much, so the threshold is too strict for them, if** sources
  that were read show, for at least two societies, either intake under 90% of need taken over a
  whole year, or less than half the usual food on 5% or more of days.
- **They go clearly less short, so something is missing in the model, if** sources show for at
  least two societies that a year's intake meets 90% of need and that days under half the usual
  food are fewer than 5%, and none read shows otherwise.
- **Otherwise it is undecided,** and said so. A lean season, weight lost and regained, or a
  hunter coming home with nothing do not by themselves meet either mark: food is shared and
  stored in the body.

### H11: undecided; the pattern differs more than the amount (2027-01-01)
**Neither mark is met.** Nothing read gives, for any foraging society, a year's intake as a share
of need, or how many days fall under half the usual food.

What was read (passages found by searching the text, not the whole works):
- **!Kung:** "lose up to 6% of their body weight by the end of the dry season" (Speth 1990,
  citing Wilmsen 1978 and 1982, who weighed over 80 adults seven times in a year; Wilmsen not
  read). Speth also reports Howell (1986) calling them chronically undernourished.
- **!Kung:** "People are extremely thin ... and they say that they are often hungry" (Howell,
  chapter 1).
- **Hadza:** lean, body fat at the low end of the healthy range; intake not measured
  (Pontzer et al. 2012).
- **In general:** extreme seasonal shortages of plant food characterise some foraging societies
  (Gurven and Hill 2009).
- Not obtained: Berbesque et al. 2014 on famine, Hurtado and Hill 1990 on the Hiwi.

**Inference, not from a source:** 6% of a 48 kg body is about 3 kg, some 22,000 kcal, which
over four months is a shortfall of roughly 8% in the lean season, made up later. The band eats
85% of its need over whole years and is short in every season (H6). A body cannot run such a
deficit for decades. So either the model's "need" is set too high, or what is missing is a body
that stores and spends energy. **[proposed]**, not built: each person has reserves, filled and
drawn down by what they eat, with low reserves stopping conception (Speth cites studies of
moderate weight loss lowering ovulation). Today only a shortfall since the last full meal does.

### H12: do body reserves close the gap? Marks written before the run (2027-01-01)
Built: `food.reserves` (days of meals a full body holds; extra eaten a day to refill, from what
the household still holds) and `demography.conceive_reserve`. With it a woman conceives only
with reserves at that share of full or more, **in place of** "not short since her last full
meal". Death and illness from hunger are as before.

**Settings, all guesses, fixed now:** 30 days; 0.2 of a meal extra; conceiving needs 0.7, which
is 9 days of meals down, about the 6% of body weight worked out above.

100 runs of 50 years, plentiful water, years 11 to 50 (`reports/h12_reserves.py`).
- **Reserves close the gap if** with them the band eats at least 90% of what it needs, under 5%
  of person-days are under half a meal, fewer than 10 of 100 bands die out, 50 to 64% survive
  to 15 and 30 to 40% die before 5.
- **Predictions:** 10 to 30% fewer people than without; more of the need eaten; fewer hungry
  days; under half a meal falls but I do not know whether below 5%.
- **Robustness**, one setting at a time, reported and not used to choose: 15 and 60 days;
  conceiving at 0.5 and 0.9; 0.1 and 0.4 extra.


### H12: reserves meet the marks, narrowly, and leave two gaps (2027-01-01)
100 runs of 50 years, years 11 to 50 (`results/h12.txt`). No band died out in any cell.

| Cell | People | Eaten of need | Under half a meal | Days hungry | Die before 5 | Survive to 15 | Mean reserve |
|---|---|---|---|---|---|---|---|
| without | 41.7 | 83.3% | 7.6% | 62% | 37% | 54% | - |
| **as set** (30 days, 0.7, 0.2) | 31.0 | 94.5% | 4.6% | 41% | 32% | 62% | 37% |
| 15 days | 31.3 | 94.3% | 4.7% | 42% | 32% | 63% | 36% |
| 60 days | 31.0 | 94.7% | 4.7% | 41% | 33% | 60% | 39% |
| conceive at 0.5 | 31.4 | 94.2% | 4.8% | 43% | 33% | 62% | 34% |
| conceive at 0.9 | 30.3 | 95.2% | 4.3% | 38% | 34% | 62% | 41% |
| extra 0.1 | 30.4 | 95.0% | 4.0% | 34% | 32% | 63% | 38% |
| extra 0.4 | 31.4 | 94.0% | **5.2%** | 47% | 32% | 62% | 36% |

- **Marks, as set: all met.** 94.5% of need eaten, 4.6% of person-days under half a meal, no
  band dies out, 62% survive to 15, 32% die before 5. The margin on "under half" is small, and
  one robustness cell misses it. The prediction of 10 to 30% fewer people held (26%).
- **How it works:** the band is smaller, because reserves hold births down through lean spells.
- **The stricter test still fails in every run.** The marks are means over years. The accepted
  measure asks for every year, and no run passes "people eat". "Renew" falls from 66% of runs
  to 24%: births are under 90% of deaths more often. Why is not looked into.
- **Bodies stay thin:** the mean reserve is 37% of full, about 19 days of meals down, far more
  than the seasonal 6% of body weight the !Kung lose and regain. Hunger is also still spread
  over the whole year (36 to 44% between quarters). The pattern H11 pointed at is not reproduced.
- The settings are not changed after seeing this. `reserves` is off unless an experiment sets it.

**Added later the same day (H11):** Hurtado and Hill 1990 was read ([research/hiwi-1990.md](../research/hiwi-1990.md)).
H11 stays undecided, since it gives no need figure. But the Hiwi complained of hunger all year,
so the band's year-round hunger is less clearly wrong than the note above made it. What stands
out is the body: Hiwi weight varies 3 to 5% through the year, while the model's reserves sit
far down and stay there.

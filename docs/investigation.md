# Why is the foraging band hungry?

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

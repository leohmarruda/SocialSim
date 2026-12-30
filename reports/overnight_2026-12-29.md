# Overnight experiments, run 2026-12-30 (queued 2026-12-29)

Run by `run-overnight.ps1` (exit code 0, "Finished ... after 1.4 hours"). All five `results.json` have `"complete": true`. Code commit `0d437bf` (log of the run file: no uncommitted changes). Tables come from `reports/overnight_2026-12-29_analysis.py` (output saved in `reports/overnight_2026-12-29_tables.txt`). Nothing in the code or experiment files was changed.

All statements below are about the model with its guessed behaviour numbers, not about real towns. "Extinct" means the town died out within 100 simulated years. Percentages are extinct runs out of the runs in that condition. With 500 runs per condition, a difference below about 5 points (screens, migration) or about 8 points (grid, 300 runs) near 50% is within sampling noise; I did not compute intervals.

| Experiment | Conditions x runs | Runs |
|---|---|---|
| night-screen-children_first | 29 x 500 | 14,500 |
| night-screen-adults_first | 29 x 500 | 14,500 |
| night-screen-equal | 29 x 500 | 14,500 |
| night-migration | 36 x 500 | 18,000 |
| night-grid | 120 x 300 | 36,000 |
| Total | | 97,500 |

## Q1. Which guessed numbers change the outcome, under each eating rule? (night-screen-*)

One setting is moved at a time from a baseline (lake, 200 ha, quota 10, graduated penalty, detection 0.2, temptation 0.2, and so on) to a low and a high value. Baseline extinction: **children first 76.2%** (380 of 381 deaths by starvation), **adults first 0.4%**, **equal 6.2%**.

What holds under all three rules:
- The fish-ecology settings (birth rate, death rate, `full_catch_above`, hectares in the range 150 to 300) move extinction by at most 2 points under children-first and equal, and 1 point under adults-first. At this quota the fish settings do not matter in the model.
- Nothing moved adults-first by more than 2.6 points from its 0.4% baseline. Under that rule the town survives almost every setting tried.

What depends on the rule:
- Under **children first** (extinction is high at baseline), almost every law setting matters, and the direction is: more cheating pressure, more extinction. Temptation 0 / 0.4: 33.2% / 94.2%. Hunger push 0 / 0.6: 33.4% / 91.2%. Contagion 0 / 1: 48.8% / 93.0%. Ban days 3 / 30: 49.6% / 96.4%. Detection 0.05 / 0.5: 99.4% / 78.6%. Deterrence 0 / 0.6: 89.2% / 53.2%. Luck 0.7 / 0.9: 85.8% / 58.2%. Arrivals 0.1 / 0.5 per year: 54.2% / 87.6% (more arrivals, more extinction; see Q2).
- Penalty under children-first: none 60.2%, graduated 76.2%, fixed 98.8%. So here the penalty makes extinction worse than no penalty.
- Under **equal** (low baseline), most settings move extinction only modestly (temptation, deterrence, contagion, luck: within about 8 points of baseline), but **ban days** (3 / 30: 2.4% / 65.2%), **forget days** (90 / 1000: 3.0% / 32.2%) and **penalty** (none 49.6%, graduated 6.2%, fixed 19.4%) matter a lot. Here the penalty helps relative to none, which is the opposite sign to children-first.
- Direction of penalty effect, therefore, depends on the eating rule: none is better than graduated under children-first, worse under equal, and about equal (3.0% vs 0.4%, 2.4% fixed) under adults-first, where all values are low.
- Arrivals 0.1 / 0.5 raised extinction under children-first (54% / 88%) and equal (6.6% / 12.2%) but not adults-first (0.2% / 0.0%). I did not test why.

## Q2. How much arrival does the town need, and how much leaving can it stand? (night-migration)

36 conditions: three eating rules x arrivals 0 / 0.1 / 0.2 / 0.5 per year x departures 0 / 0.1 / 0.3 per year, 500 runs each. This experiment has no law module (no cheating), and **the three eating rules give the same result to within sampling noise** (every cell differs by at most about 4 points between rules), so the conclusion holds under all three.

Extinct within 100 years (%), rows arrivals, columns departures 0 / 0.1 / 0.3 (children first; the other rules are within noise, see `overnight_2026-12-29_tables.txt`):

| Arrivals/yr | dep 0 | dep 0.1 | dep 0.3 |
|---|---|---|---|
| 0 | 34.2 | 98.0 | 100.0 |
| 0.1 | 1.4 | 38.4 | 97.2 |
| 0.2 | 0.2 | 18.2 | 83.4 |
| 0.5 | 0.0 | 4.6 | 34.4 |

- With no arrivals and no departures about a third of towns still die out, almost all of them "not replaced" (161 of 171 under children-first, 178 of 182 under adults-first; starvation 8 and 2), so without migration these small towns lose population mostly through failing to replace themselves, not hunger.
- With departures of 0.1 per year, 0.1 to 0.2 arrivals per year are not enough (38% and 18% extinct); with 0.3 departures per year even 0.5 arrivals per year leave about a third extinct. In this model arrivals have to be roughly in step with departures for the town to hold, and small arrival rates fully protect the town only when nobody leaves.
- Not tested: departures larger than 0.3, arrivals between 0 and 0.1, town size (the town is the minimal lake town of about 10 people).

## Q3. Do the quota, penalty and water conclusions hold under every eating rule? (night-grid)

120 conditions: three eating rules x quota (none, 10, 15, 20, 30) x penalty (none, graduated) x water (lake, river) x hectares (200, 400), 300 runs each. Full tables are in `overnight_2026-12-29_tables.txt`. I read "quota none" as the column the experiment labels `null`.

Holds under all three rules:
- **No quota** is bad when children-first or equal and the town is small: 100% / 74% extinct (lake, 200 ha) and 97% / 51% (lake, 400 ha). Under adults-first it is mostly fine (0.7% to 6.3%). So "no quota is safe" holds only under adults-first.
- A **quota of 10 on 400 ha with no penalty** has extinction of 0.3% under all three rules on the lake, and 0.3% / 0.3% / 1.3% (children-first / adults-first / equal) on the river. This holds under every rule and for both water types.
- **Larger quotas (20, 30) are worse than 10 or 15 on 200 ha** under children-first and equal in nearly every case (children-first: 98.7% to 100% for quota 20 and 30; equal with no penalty: 73% to 74%).
- Adults-first stays below about 8% in every cell. Rule dependence is therefore mostly "children-first and equal collapse under many settings, adults-first rarely does".

Depends on the rule or on other settings:
- The **graduated penalty** is not uniformly helpful. Under equal it lowers extinction a lot in most cells (lake 200 ha, quota 10: 50.0% to 7.7%; quota 20: 73.7% to 44.3%; lake 400 ha, quota 20: 22.7% to 1.0%). Under children-first it makes the 400 ha, quota 10 and 15 towns much worse (lake 400 ha quota 10: 0.3% to 76.0%; quota 15: 7.7% to 72.3%; river 400 ha: 0.3% to 75.7%) and helps only at quota 20 and 30 on 400 ha (lake, quota 20: 37.3% to 19.3%; quota 30: 94.7% to 33.7%). On the river at quota 30 it barely helps (100% to 95%).
- At 200 ha under children-first, extinction is 61% to 77% at quota 10, 80% to 99.7% at quota 15 and 98.7% to 100% at quota 20 and 30, for both penalties and both water types, so no tested combination saves the small town under that rule.
- **Water**: lake and river results are close in most cells, with some larger differences (children-first, no penalty, 400 ha, quota 30: lake 94.7% vs river 100%; equal, graduated, 400 ha, quota 30: lake 4.0% vs river 12.0%). I did not test this systematically.
- **Hectares**: 400 ha instead of 200 ha helps most at quota 10 to 20 (children-first, no penalty, lake, quota 10: 61.3% to 0.3%); the effect size depends on the rule and the penalty.

## Caveats
- Behaviour numbers are guesses; nothing here is compared with real data (see NOTES.md).
- The screens and the grid share one base city and one eating-rule contrast, so the large rule effect found before (77% vs 0.5%) is reproduced (76.2% vs 0.4% here) but not independent evidence.
- The screen baseline and the matching grid cell agree within noise: children-first 76.2% vs 75.0% (lake, 200 ha, quota 10, graduated).
- I did not examine `runs/` or the per-year indicators beyond the extinction counts and causes, so statements about how towns decline (population, hunger, fish stock over time) are not made here.
- No multiple-comparison correction; differences under about 5 points should be read as noise.

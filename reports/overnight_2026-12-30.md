# Overnight experiments rerun with early-life mortality (run 2026-12-31, queued as T37)

Rerun of `reports/overnight_2026-12-29.md` (commit `0d437bf`). Run by `run-overnight.ps1` once (exit code 0, "Finished ... after 2.8 hours"). All five new `results.json` have `"complete": true` and record commit `4b5d423` (no uncommitted changes), which contains `8c7add1` (early-life mortality in demography level 1). The old results folders were kept. Tables: `reports/overnight_2026-12-30_tables.txt`, made by `reports/overnight_2026-12-30_analysis.py` (a copy of the old script, unchanged; it reads the newest results folder of each experiment). Code and experiment files were not changed and nothing was committed.

Caveat on the cause: between `0d437bf` and `4b5d423` the commits also include other changes (see `git log`). I did not isolate early-life mortality; "new" below means "new code", and I attribute differences to early-life mortality only where the mechanism is plausible.

All statements are about the model with guessed behaviour numbers, not real towns. "Extinct" is extinct within 100 simulated years. Old and new figures are given as old -> new. The runs are random, so differences under about 5 points (screens, migration, 500 runs per condition) or 8 points (grid, 300 runs) are treated as noise.

Runs: screens 3 x 14,500 = 43,500; migration 18,000; grid 36,000; total 97,500 (same design as before).

## Summary of what changed

- **Changed (large):** extinction under *children first* is lower throughout the screens (baseline 76.2% -> 55.4%) and in many grid cells. The ordering of settings is unchanged.
- **Changed (large):** migration with no arrivals and no departures: extinct 34-36% -> 46% under every rule, with more "not replaced" (161 -> 226 of 500 under children first). Starvation causes there fell (8 -> 2).
- **Changed (qualitative):** under children first the penalty is no longer clearly worse than no penalty at baseline (none 60.2% -> 52.6%, graduated 76.2% -> 55.4%; difference now within noise). Fixed penalty is still worst (98.8% -> 95.0%).
- **Held:** adults-first near zero; fish ecology settings do not matter; the ban-days / forget-days / penalty sensitivity under *equal*; quota 10 on 400 ha with no penalty is safe under every rule; no combination saves the small (200 ha) town under children first; arrivals must keep pace with departures; the three rules agree in the migration experiment (except as noted).
- **Reversed:** none found.

## Q1. Which guessed numbers change the outcome, under each rule? (night-screen-*)

Baseline extinction (old -> new): children first 76.2% (380 of 381 by starvation) -> **55.4%** (276 of 277); adults first 0.4% -> 0.2%; equal 6.2% -> 7.0% (starved 30 of 31 -> 34 of 35). Only children first moved beyond noise.

Holds under all three rules (old -> new):
- Fish-ecology settings (birth rate, death rate, `full_catch_above`, hectares 150 to 300) still move extinction by at most about 3 points in every rule (children first 52.8-55.8%, equal 6.8-8.2%, adults first 0.2-1.0%). In the model they do not matter at this quota.
- Adults first: no setting moves extinction more than 2.0 points from baseline (largest: penalty none 2.2%, ban days 30 2.0%). The old report's 2.6 -> now 2.0.

Same direction as before, smaller extinction under children first (old -> new):
- Temptation 0 / 0.4: 33.2 / 94.2 -> 19.0 / 77.4. Hunger push 0 / 0.6: 33.4 / 91.2 -> 18.0 / 76.8. Contagion 0 / 1: 48.8 / 93.0 -> 26.2 / 70.4. Ban days 3 / 30: 49.6 / 96.4 -> 19.0 / 87.6. Forget days 90 / 1000 (old report did not list; new 40.8 / 80.2). Detection 0.05 / 0.5: 99.4 / 78.6 -> 96.0 / 57.6. Deterrence 0 / 0.6: 89.2 / 53.2 -> 73.4 / 34.8. Luck 0.7 / 0.9: 85.8 / 58.2 -> 66.2 / 34.4. Arrivals 0.1 / 0.5: 54.2 / 87.6 -> 37.4 / 70.4.
- Penalty: none 60.2 -> 52.6, graduated 76.2 -> 55.4, fixed 98.8 -> 95.0. **Changed:** the old finding "the penalty makes extinction worse than none" no longer holds at the graduated level (3 points apart, noise); it holds only for the fixed penalty.

Under equal (old -> new): ban days 3 / 30: 2.4 / 65.2 -> 1.2 / 55.0; forget days 90 / 1000: 3.0 / 32.2 -> 1.0 / 23.0; penalty none 49.6 -> 49.8, fixed 19.4 -> 15.8 (graduated baseline 7.0). The penalty still helps relative to none here, the opposite sign to children first at the old figures; with the new figures the sign contrast is weaker (none vs graduated is no worse than baseline under children first, but is strongly worse under equal). Temptation, deterrence, contagion, luck stay within about 8 points of baseline, as before. Arrivals 0.1 / 0.5: 6.6 / 12.2 -> 3.4 / 9.4 (same direction, small).

Arrivals under adults first: 0.2 / 0.0 -> 0.6 / 0.0, no effect. I did not test why more arrivals raise extinction under children first and equal.

## Q2. How much arrival does the town need, and how much leaving can it stand? (night-migration)

Extinct %, children first (old -> new); the other rules are within noise of it in every cell (maximum difference between rules 3.6 points in the new run), so the conclusion that the eating rule does not matter here holds:

| Arrivals/yr | dep 0 | dep 0.1 | dep 0.3 |
|---|---|---|---|
| 0 | 34.2 -> **46.0** | 98.0 -> 98.4 | 100 -> 100 |
| 0.1 | 1.4 -> 0.4 | 38.4 -> 41.8 | 97.2 -> 98.8 |
| 0.2 | 0.2 -> 0.2 | 18.2 -> 18.8 | 83.4 -> 85.8 |
| 0.5 | 0.0 -> 0.0 | 4.6 -> 4.6 | 34.4 -> 34.2 |

- Only the no-arrival, no-departure cell changed beyond noise (+12 points; adults first 36.4 -> 46.4; equal 35.0 -> 46.2). The causes are almost all "not replaced" (226 of 500 under children first versus 161; adults first 230 versus 178; equal 226 versus 165), with starvation down (8 -> 2, 2 -> 0, 8 -> 3). So, as before, a closed small town fails mostly by not replacing itself, not by hunger, and in the new code it fails more often. This is consistent with early-life deaths cutting the number of children who reach adulthood, but I did not test that.
- The conclusion about pace holds: with 0.1 departures per year, 0.1-0.2 arrivals do not secure the town (42% and 19% extinct); with 0.3 departures even 0.5 arrivals leave about a third extinct. Small arrivals (0.1 per year) still fully protect it when nobody leaves (0.4% extinct).
- Not tested (unchanged): departures above 0.3, arrivals between 0 and 0.1, town size.

## Q3. Do the quota, penalty and water conclusions hold under every rule? (night-grid)

Full tables in `overnight_2026-12-30_tables.txt`. Quota "None" is the experiment's `null`.

Holds under all three rules:
- **No quota** is bad under children first and equal on 200 ha and mostly bad on 400 ha; fine under adults first (lake 200 ha: 100 -> 98.7, 74.0 -> 72.0, 6.3 -> 7.0 for children / equal / adults; lake 400 ha: 97.3 -> 94.0, 50.7 -> 42.0, 2.3 -> 3.3).
- **Quota 10 on 400 ha with no penalty** is safe under every rule (lake 0.3 / 0.3 / 0.3 -> 0.3 / 0.3 / 0.7; river 0.3 / 0.3 / 1.3 -> 0.3 / 0.3 / 1.3, children / adults / equal).
- **Quotas 20 and 30 are worse than 10 on 200 ha** under children first and equal (e.g. children, lake, none: quota 10 51.0 versus 20 and 30 at 98.7; equal, lake, graduated: 4.7 versus 41.3 and 69.3). For children first the old claim "quota 15 is worse than 10 too" still holds without penalty (93.7 vs 51.0) but is weaker with the graduated penalty on the lake (53.3 vs 57.7, noise; old 79.7 vs 75.0).
- Adults first stays at or below 8.0% in every cell (old 7.3%).
- Under children first, **no tested setting saves the 200 ha town**: best cells 51.0% (lake, none, quota 10) and 53.0% (river, graduated, quota 10) extinct; old best 61.3% and 74.3%. The old range at 200 ha "61 to 77% at quota 10" is now 51 to 63%; "80 to 99.7% at quota 15" is now 53 to 99.3%; "98.7 to 100% at quota 20 and 30" is now 97.3 to 99.7%.

Changed in size or detail (old -> new):
- **Graduated penalty under children first on 400 ha**, still worse at quotas 10 and 15 (lake quota 10: 0.3 -> 0.3 without, 76.0 -> **54.7** with; quota 15: 7.7 / 72.3 -> 5.0 / 42.0; river quota 10: 0.3 / 75.7 -> 0.3 / 55.3). It still helps at quotas 20 and 30 (lake quota 20: 37.3 / 19.3 -> 26.7 / **1.3**; quota 30: 94.7 / 33.7 -> 87.3 / 24.0; river quota 20: 58.7 / 26.0 -> 45.3 / 5.7). At river quota 30 it helps little (100 / 95.0 -> 96.0 / 90.3, noise). So the sign pattern holds; the harm at quotas 10 and 15 is smaller and the help at quota 20 is larger.
- **Graduated penalty under equal** still lowers extinction in most cells (lake 200 ha quota 10: 50.0 / 7.7 -> 47.7 / 4.7; quota 20: 73.7 / 44.3 -> 65.7 / 41.3; lake 400 ha quota 20: 22.7 / 1.0 -> 24.3 / 0.3), unchanged within noise.
- **Water** (corrected 2026-12-31; this bullet first said lake and river were close in most cells, which was wrong): **water type matters in many cells.** Of 60 matching pairs, 15 differ by more than 8 points (11 at 200 ha, 4 at 400 ha), in both directions: lake safer in 7, river safer in 8. Largest, lake against river, all % extinct: children first, graduated, 400 ha, quota 30: 24.0 / 90.3; children first, graduated, 200 ha, quota 15: 53.3 / 94.3; children first, no penalty, 400 ha, quota 20: 26.7 / 45.3; equal, no penalty, 200 ha, quota 10: 47.7 / 30.7; equal, 200 ha, no quota: 72.0 / 57.0. Why it differs is not tested.
- **Hectares**: 400 ha still helps most at quotas 10-20 (children first, no penalty, lake, quota 10: 51.0 -> 0.3, old 61.3 -> 0.3).
- Equal, no quota (no-penalty column): lake 200 ha 74.0 -> 72.0; river 200 ha 67.7 -> 57.0 (about 11 points lower, beyond the 8-point noise level). Equal, lake 400 ha: 50.7 -> 42.0 (about 9 points lower).

## Caveats
- Behaviour numbers are guesses; nothing here is compared with real data (NOTES.md).
- The screens and the grid share one base city, so the screen baseline and the matching grid cell are not independent: children first 55.4% (screen) versus 57.7% (grid, lake, 200 ha, quota 10, graduated), consistent within noise (old 76.2 vs 75.0).
- Differences between old and new runs also reflect other code changes since `0d437bf` and random variation; I did not run `0d437bf` alongside as a control, so I have not separated early-life mortality from the rest.
- No multiple-comparison correction; no confidence intervals. I did not look at population over time, hunger days or fish stock over time.

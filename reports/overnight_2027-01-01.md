# Overnight experiments rerun after the meal rounding fix (run 2027-01-01, queued as T39)

Rerun of `reports/overnight_2026-12-30.md` (commit `4b5d423`). `run-overnight.ps1` was run once on branch `foraging-band-investigation` (exit code 0, "Finished ... after 1.7 hours"). All five new `results.json` have `"complete": true` and record commit `a0e6c35`, which includes the rounding fix (`45e7497`). Old results folders were kept. Tables: `reports/overnight_2027-01-01_tables.txt`, made by `reports/overnight_2027-01-01_analysis.py` (an unchanged copy of the previous script). No code or experiment file was changed and nothing was committed.

All statements are about the model with guessed behaviour numbers, not real towns. Figures are % of runs extinct within 100 simulated years, old -> new. Differences under about 5 points (screens and migration, 500 runs per condition) or 8 points (grid, 300 runs) are treated as noise.

Runs: screens 3 x 14,500 = 43,500; migration 18,000; grid 36,000; total 97,500.

## Summary

- **No conclusion of the 2026-12-30 report changed or reversed.** No condition moved by more than the noise level.
- Largest absolute change by experiment: screens 2.6 points (children first), 0.2 (adults first), 2.4 (equal); migration 0.2; grid 2.3.
- Many conditions give exactly the same extinct share as before (screens 5, 25 and 7 of 29; migration 32 of 36; grid 89 of 120). This suggests both runs use the same seeds, which I did not check. If so, the small differences come from the code change between the two commits and not from new random draws.
- The commits between `4b5d423` and `a0e6c35` contain more than the rounding fix; I did not isolate it.

## Q1. Which guessed numbers change the outcome, under each rule? (night-screen-*)

Baseline: children first 55.4 -> 54.6 (starved 276 -> 272 of 500 runs); adults first 0.2 -> 0.2; equal 7.0 -> 6.0 (starved 34 -> 29).

Holds under all three rules:
- The fish-ecology settings (birth rate, death rate, `full_catch_above`, hectares 150 to 300) move extinction by at most about 2 points from baseline (children first 52.4 to 56.6, adults first 0.2 to 0.8, equal 5.8 to 8.2). In the model they do not matter at this quota.

Depends on the rule:
- Children first: temptation, hunger push, contagion, ban days, forget days, detection, deterrence, luck and arrivals all move extinction strongly. The fixed penalty is worst (95.0). No penalty (52.6) and graduated (54.6) are within noise of each other.
- Adults first: no setting moves extinction more than 2.0 points from baseline.
- Equal: ban days (1.2 to 54.4), forget days (1.2 to 25.4) and penalty (none 47.6, fixed 14.2, graduated 6.0) matter. Temptation, hunger push, deterrence, contagion and luck stay within about 6 points of baseline.

| Setting | value | children first | adults first | equal |
|---|---|---|---|---|
| baseline |  | 55.4 -> 54.6 | 0.2 -> 0.2 | 7.0 -> 6.0 |
| law.penalty | none | 52.6 -> 52.6 | 2.2 -> 2.2 | 49.8 -> 47.6 |
| law.penalty | fixed | 95.0 -> 95.0 | 1.4 -> 1.2 | 15.8 -> 14.2 |
| law.detection | 0.05 | 96.0 -> 96.0 | 1.2 -> 1.2 | 10.2 -> 12.0 |
| law.detection | 0.5 | 57.6 -> 57.4 | 0.2 -> 0.2 | 7.4 -> 7.6 |
| law.ban_days | 3 | 19.0 -> 19.4 | 0.2 -> 0.2 | 1.2 -> 1.2 |
| law.ban_days | 30 | 87.6 -> 87.6 | 2.0 -> 1.8 | 55.0 -> 54.4 |
| law.forget_days | 90 | 40.8 -> 41.0 | 0.4 -> 0.4 | 1.0 -> 1.2 |
| law.forget_days | 1000 | 80.2 -> 78.8 | 0.2 -> 0.2 | 23.0 -> 25.4 |
| law.temptation | 0 | 19.0 -> 18.2 | 0.2 -> 0.2 | 4.4 -> 4.2 |
| law.temptation | 0.4 | 77.4 -> 74.8 | 0.2 -> 0.2 | 6.0 -> 6.0 |
| law.hunger_push | 0 | 18.0 -> 17.8 | 0.2 -> 0.2 | 0.4 -> 0.4 |
| law.hunger_push | 0.6 | 76.8 -> 76.0 | 0.2 -> 0.2 | 7.0 -> 7.0 |
| law.contagion | 0 | 26.2 -> 26.6 | 0.4 -> 0.4 | 3.8 -> 3.8 |
| law.contagion | 1 | 70.4 -> 69.0 | 0.4 -> 0.4 | 7.6 -> 8.8 |
| law.deterrence | 0 | 73.4 -> 72.0 | 0.2 -> 0.2 | 6.0 -> 5.6 |
| law.deterrence | 0.6 | 34.8 -> 33.8 | 0.2 -> 0.2 | 2.4 -> 3.4 |
| ecology.fish.birth_rate | 0.02 | 53.4 -> 53.8 | 0.4 -> 0.4 | 7.4 -> 6.4 |
| ecology.fish.birth_rate | 0.035 | 54.0 -> 53.6 | 0.2 -> 0.2 | 6.8 -> 5.8 |
| ecology.fish.death_rate | 0.0015 | 55.4 -> 54.0 | 0.2 -> 0.2 | 7.2 -> 6.4 |
| ecology.fish.death_rate | 0.003 | 54.4 -> 54.4 | 0.2 -> 0.2 | 7.6 -> 6.6 |
| ecology.fish.full_catch_above | 10 | 52.8 -> 52.4 | 0.8 -> 0.8 | 6.8 -> 5.8 |
| ecology.fish.full_catch_above | 30 | 55.0 -> 54.6 | 0.2 -> 0.2 | 6.8 -> 5.8 |
| ecology.hectares | 150 | 55.8 -> 56.6 | 1.0 -> 0.8 | 8.2 -> 8.2 |
| ecology.hectares | 300 | 52.8 -> 52.4 | 0.2 -> 0.2 | 6.8 -> 5.8 |
| industry.luck | 0.7 | 66.2 -> 64.0 | 0.2 -> 0.4 | 5.2 -> 4.6 |
| industry.luck | 0.9 | 34.4 -> 34.6 | 0.2 -> 0.2 | 6.2 -> 6.0 |
| migration.arrivals_per_year | 0.1 | 37.4 -> 37.6 | 0.6 -> 0.6 | 3.4 -> 3.4 |
| migration.arrivals_per_year | 0.5 | 70.4 -> 70.6 | 0.0 -> 0.0 | 9.4 -> 8.4 |

## Q2. How much arrival does the town need, and how much leaving can it stand? (night-migration)

Holds under all three rules (the rules differ by at most 4 points in any cell):
- A closed town (no arrivals, no departures) is extinct in 46.0 to 46.4% of runs, almost all "not replaced" (226 to 230 of 500), as before.
- 0.1 arrivals a year protect the town when nobody leaves (0.2 to 0.4%). With 0.1 departures a year, 0.1 to 0.2 arrivals do not secure it (about 42% and 19%). With 0.3 departures, 0.5 arrivals still leave 34 to 38% extinct.

Nothing in this experiment depends on the eating rule beyond noise. Not tested: departures above 0.3, arrivals between 0 and 0.1, town size.

| Rule | Arrivals/yr | dep 0 | dep 0.1 | dep 0.3 |
|---|---|---|---|---|
| children first | 0 | 46.0 -> 46.0 | 98.4 -> 98.4 | 100.0 -> 100.0 |
| children first | 0.1 | 0.4 -> 0.4 | 41.8 -> 42.0 | 98.8 -> 98.8 |
| children first | 0.2 | 0.2 -> 0.2 | 18.8 -> 18.8 | 85.8 -> 85.8 |
| children first | 0.5 | 0.0 -> 0.0 | 4.6 -> 4.6 | 34.2 -> 34.0 |
| adults first | 0 | 46.4 -> 46.4 | 98.4 -> 98.4 | 100.0 -> 100.0 |
| adults first | 0.1 | 0.4 -> 0.4 | 41.4 -> 41.6 | 99.0 -> 99.0 |
| adults first | 0.2 | 0.2 -> 0.2 | 19.4 -> 19.4 | 86.0 -> 86.0 |
| adults first | 0.5 | 0.0 -> 0.0 | 4.6 -> 4.6 | 35.6 -> 35.6 |
| equal | 0 | 46.2 -> 46.2 | 98.4 -> 98.4 | 100.0 -> 100.0 |
| equal | 0.1 | 0.2 -> 0.2 | 42.2 -> 42.2 | 99.0 -> 99.0 |
| equal | 0.2 | 0.2 -> 0.2 | 18.8 -> 18.8 | 87.4 -> 87.4 |
| equal | 0.5 | 0.0 -> 0.0 | 4.6 -> 4.6 | 37.8 -> 38.0 |

## Q3. Do the quota, penalty and water conclusions hold under every rule? (night-grid)

Holds under all three rules:
- Quota 10 on 400 ha with no penalty is safe (0.3 to 1.0% across rules and both waters).

Holds under children first and equal, but not adults first:
- No quota is bad on 200 ha (57.0 to 99.0) and mostly bad on 400 ha (34.0 to 97.3).
- On 200 ha, quotas 20 and 30 are worse than 10.

Depends on the rule:
- Adults first stays at or below 8.0% in every cell, so quota, penalty and water make little difference.
- Children first: no tested setting saves the 200 ha town (best cells 51.0 lake, no penalty, quota 10, and 55.0 river, graduated, quota 10). Quota 10 gives 51.0 to 63.3, quota 15 53.0 to 99.3, quotas 20 and 30 97.3 to 99.7.
- Children first on 400 ha: the graduated penalty is worse at quotas 10 and 15 (lake 0.3 without and 53.3 with; 5.0 and 42.0) and better at quota 20 on both waters and at 30 on the lake (lake: 26.7 without and 1.3 with; 87.3 and 24.0). On the river at quota 30 the difference (96.0 and 90.3) is within noise.
- Equal: the graduated penalty lowers extinction sharply on 200 ha at quotas 10 and 15 and on 400 ha at quotas 20 and 30. On 400 ha at quotas 10 and 15 the difference is within noise.

| Water, ha, penalty | Rule | no quota | 10 | 15 | 20 | 30 |
|---|---|---|---|---|---|---|
| lake, 200, none | children first | 98.7 -> 98.7 | 51.0 -> 51.0 | 93.7 -> 94.0 | 98.7 -> 98.7 | 98.7 -> 98.7 |
| lake, 200, none | adults first | 7.0 -> 7.0 | 2.3 -> 2.3 | 5.0 -> 5.0 | 5.7 -> 5.7 | 6.0 -> 6.0 |
| lake, 200, none | equal | 72.0 -> 72.0 | 47.7 -> 45.7 | 57.7 -> 59.3 | 65.7 -> 65.7 | 71.0 -> 71.0 |
| lake, 200, graduated | children first | 98.7 -> 98.7 | 57.7 -> 55.7 | 53.3 -> 53.0 | 97.3 -> 97.3 | 99.0 -> 99.0 |
| lake, 200, graduated | adults first | 7.0 -> 7.0 | 0.3 -> 0.3 | 3.7 -> 3.7 | 8.0 -> 8.0 | 7.0 -> 7.0 |
| lake, 200, graduated | equal | 72.0 -> 72.0 | 4.7 -> 5.0 | 7.7 -> 8.0 | 41.3 -> 43.7 | 69.3 -> 69.0 |
| lake, 400, none | children first | 94.0 -> 94.0 | 0.3 -> 0.3 | 5.0 -> 5.0 | 26.7 -> 26.7 | 87.3 -> 87.3 |
| lake, 400, none | adults first | 3.3 -> 3.3 | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.7 -> 0.7 | 3.3 -> 3.3 |
| lake, 400, none | equal | 42.0 -> 42.0 | 0.7 -> 0.7 | 7.0 -> 7.7 | 24.3 -> 23.3 | 36.0 -> 36.0 |
| lake, 400, graduated | children first | 94.0 -> 94.0 | 54.7 -> 53.3 | 42.0 -> 42.0 | 1.3 -> 1.3 | 24.0 -> 24.0 |
| lake, 400, graduated | adults first | 3.3 -> 3.3 | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.3 -> 0.3 | 1.7 -> 1.7 |
| lake, 400, graduated | equal | 42.0 -> 42.0 | 5.0 -> 5.3 | 1.7 -> 2.3 | 0.3 -> 1.3 | 2.3 -> 2.0 |
| river, 200, none | children first | 99.0 -> 99.0 | 63.3 -> 63.3 | 99.3 -> 99.3 | 98.7 -> 98.7 | 98.3 -> 98.3 |
| river, 200, none | adults first | 0.7 -> 0.7 | 0.3 -> 0.3 | 0.7 -> 0.7 | 0.7 -> 0.7 | 0.7 -> 0.7 |
| river, 200, none | equal | 57.0 -> 57.0 | 30.7 -> 32.0 | 48.0 -> 48.7 | 53.7 -> 53.7 | 56.7 -> 56.7 |
| river, 200, graduated | children first | 99.0 -> 99.0 | 53.0 -> 55.0 | 94.3 -> 94.7 | 99.7 -> 99.7 | 98.7 -> 98.7 |
| river, 200, graduated | adults first | 0.7 -> 0.7 | 0.3 -> 0.3 | 0.7 -> 0.7 | 0.7 -> 0.7 | 0.7 -> 0.7 |
| river, 200, graduated | equal | 57.0 -> 57.0 | 5.0 -> 5.3 | 19.0 -> 17.7 | 49.7 -> 50.0 | 57.3 -> 57.3 |
| river, 400, none | children first | 97.3 -> 97.3 | 0.3 -> 0.3 | 6.0 -> 6.0 | 45.3 -> 45.3 | 96.0 -> 96.0 |
| river, 400, none | adults first | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.3 -> 0.3 |
| river, 400, none | equal | 34.0 -> 34.0 | 1.3 -> 1.0 | 7.0 -> 7.3 | 12.0 -> 12.0 | 30.0 -> 30.0 |
| river, 400, graduated | children first | 97.3 -> 97.3 | 55.3 -> 54.0 | 45.7 -> 45.3 | 5.7 -> 5.7 | 90.3 -> 90.3 |
| river, 400, graduated | adults first | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.3 -> 0.3 | 0.3 -> 0.3 |
| river, 400, graduated | equal | 34.0 -> 34.0 | 4.7 -> 5.0 | 1.7 -> 2.3 | 1.0 -> 1.7 | 10.0 -> 7.7 |

### Water: lake against river, all 60 matching pairs

A pair is two grid conditions that differ only in water type.

| | 2026-12-30 | 2027-01-01 |
|---|---|---|
| Pairs differing by more than 8 points | 15 | 14 |
| of which lake safer / river safer | 7 / 8 | 6 / 8 |
| of which 200 ha / 400 ha | 11 / 4 | 10 / 4 |
| Mean lake minus river (points) | -0.16 | -0.17 |
| Mean absolute difference (points) | 6.54 | 6.32 |

The conclusion holds: water type matters in many cells, in both directions. The one pair that dropped below the threshold is equal, graduated, 200 ha, quota 20 (41.3 / 49.7 -> 43.7 / 50.0).

Largest new differences, lake / river: children first, graduated, 400 ha, quota 30: 24.0 / 90.3; children first, graduated, 200 ha, quota 15: 53.0 / 94.7; children first, no penalty, 400 ha, quota 20: 26.7 / 45.3; equal, 200 ha, no quota (either penalty): 72.0 / 57.0. Why the waters differ is not tested.

## Caveats
- Behaviour numbers are guesses; nothing here is compared with real data.
- The screens and the grid share one base city, so the screen baseline and the matching grid cell are not independent (children first 54.6 and 55.7).
- No multiple-comparison correction and no confidence intervals. Only extinction and its recorded cause were examined, not population, hunger days or fish stock over time.

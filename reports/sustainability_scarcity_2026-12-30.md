# Sustainability test on the scarcity experiments, 2026-12-30

A village of 100, 50 years, 100 seeds a condition. All behaviour numbers are guesses, so these
are statements about the model.

Runs: `results/scarcity/2026-12-30T141425Z` (48 conditions) and
`results/scarcity-council/2026-12-30T142510Z` (36 conditions). Test: `src/sustain.rs`, by
`livesocialsim judge <results folder>`, which marks every run in `sustainability.json`.

## Result

No condition passes (needs 90% of runs), and no run passes all four.

| Condition | Share of runs passing, lowest to highest condition | What limits it |
|---|---|---|
| People survive | 0 to 99% | smaller quotas cannot feed 100 people |
| People renew | 0 to 99% | shortage and lake collapse |
| People eat | 0% in every condition | a binding quota causes hunger; no quota ends in overshoot |
| Resource lasts | 0 to 96% | fish running down under no or loose limits |

## The lake
"Emptied" is fish below 10% of an unfished lake at some yearly record; ranges over the three
eating rules.

| Lake | No limit | Fixed quota 40 | Town sets its quota |
|---|---|---|---|
| 500 ha | 51 to 90% | 4 to 28% | 38 to 82% |
| 700 ha | 61 to 83% | 0 to 1% | 16 to 34% |
| 1000 ha | 47 to 79% | 0% | 0 to 3% |
| 2000 ha | 36 to 74% | 0% | 0% |

## The bar

The first version asked for births at least equal to deaths, and called the lake falling below
90% of the decade before. Both could fail by chance in a steady town (28 of 100 lightly fished
lakes counted as falling). The author accepted looser bars, **after seeing those results**:
births at least 90% of deaths, and the last 10 years at least 75% of the 10 before. The figures
above use the new ones. A 2000 ha lake with a quota of 40 now passes "resource" in 93 to 96 of
100 runs. "Renew" there is 20 to 60%.

## Correction
The first scarcity runs used a wood capacity of 500, copied from a town of 10. Houses could not
be kept up and about half the deaths were from lack of shelter. The capacity is now 5000 and
both experiments were rerun. Figures from the earlier runs should not be used.

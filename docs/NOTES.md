# Where things stand (2027-01-01)

The plan is in [dev-plan.md](dev-plan.md). The current goal: the basic module levels should
handle small communities, as set out in [communities.md](communities.md).

[assumptions.md](assumptions.md) lists the decisions that rest on unconfirmed assumptions, and the
open research topics; [research-request.md](research-request.md) asks for the missing data.

## Latest results
- [reports/overnight_2027-01-01.md](../reports/overnight_2027-01-01.md): the night
  experiments, rerun after the meal rounding fix. No conclusion changed.
- [investigation.md](investigation.md): why the foraging band is hungry. With published risks
  of death it survives, but is still hungry on most days.
- [reports/sustainability_scarcity_2026-12-30.md](../reports/sustainability_scarcity_2026-12-30.md):
  no setup of the scarcity village passes the sustainability test.
- Gathering in the scarcity village cuts hunger under a fishing quota and spares no fish.
  Under a quota it runs down the wild food instead: in the last 20 years that stock fell to
  30% or less in 64 to 80% of runs. Nothing limits gathering.
- Water is now a basic need in every city. It is plentiful unless an experiment limits it.
- Every town buries its dead and close family mourn. It costs nothing unless an experiment
  sets the work it takes.
- The foraging band now mends its houses and renews itself, but is hungry on 62% of days and
  steals far too much (about 5 thefts a person a year). A work-by-age curve taken from a
  source did not change that (communities.md). Next: find which food stock runs out.
- Demography level 1 is now couples of two. Several partners, casual bonds and conception per
  act are level 2, which every earlier experiment uses, so their results did not change.
- Teenagers now date from 14 unless an experiment turns it off, so results with teenagers
  differ from those in the reports.

To rerun the night experiments: `powershell -ExecutionPolicy Bypass -File run-overnight.ps1`.

## Known limits of the results so far
- The eating rule drives much of the starvation. With the youngest eating first, cheating
  left 77% of towns extinct; with the oldest first, 0.5% (200 runs each).
- All behaviour numbers are guesses. Nothing is compared with real data.
- Fish settings barely mattered at a quota of 10, where the lake is never short.
- Most experiments use towns of about 10 people.
- The combined villages were often hungry beside a full lake: the council cut the quota on
  seasonal dips. Fixed on 2026-12-29 (it now judges a whole year). Some hunger remains while
  the quota catches up with a growing town, since each adult's share is kept even if unused.

## Speed
One year at 10,000 citizens with `whole.json`: 67 s on one core (`run-bench.ps1`,
2026-12-29, first year only). Motivation takes about half, relationships about a fifth.
Later years may be slower, and memory use has not been measured.

## Modules
All grade 0 unless `evidence` in `src/domains/mod.rs` says otherwise. Each file lists what it
does, what it leaves out and future ideas.
- `experiments/whole.json`: the village with the modules built before the five below.
- `experiments/extended.json`: adds history, anthropology, geography and innovation.
- Invented modules (`supernatural`) are off: an experiment must set `"allow_fiction": true`.
- `experiments/places.json`: adds the spatial level (`geography` level 2), police, courts,
  government, association and real estate.
- `experiments/level2.json`: adds level 2 of `values` (decisions with talk and three biases),
  `economy` (outside buyers), `association` (members and votes) and `government` (elections).
  In it the lake stays plentiful, so it does not yet test whether people protect a scarce
  resource.
- History and anthropology act through the values domain. Innovation and the spirit act on
  level 1 industry. Tax and rent act through the economy domain.
- Gathering is off unless asked for: `industry.gather` plus `ecology.wild` (level 2), with a
  city that has the food (`cities/village-wild.json`, `experiments/scarcity-gathering.json`).
  Adults gather, or with `industry.by_age` anyone old enough to bring something in. The
  land's yield and regrowth are guesses.
- Also off unless asked for: game and hunting, camps, food spoilage, a limited water source,
  burial and mourning costs, debris (`housing.clear_days`), mending while hungry
  (`industry.mend_share`), founder families, the age gap, miscarriage and death in childbirth
  (`demography`), and household sharing and theft (`food` level 2).
- `demography` level 1 is couples of two; level 2 adds several partners, casual bonds and
  conception per act. The more detailed `food` module applies spoilage too; level 1 of
  `industry` applies age, water, burial and mending, level 0 does not.
- Level 0 is either a single input or leaving the module out; weather's is a fixed mild day.

## Behaviour worth knowing
- Effects of personality and motivation on others are 0 unless set.
- Sex is an interaction between adults in a couple. Where it is on, pregnancy needs it.
- Adolescents date from 14 by default, never sexually, and a pair still together when both
  are adults stays a couple. Sexual violence is between adults.
- Relatives bond only rarely (`DESPITE_KINSHIP` in `src/domains/shared/kinship.rs`).
- Every run file holds the family tree under `people`.
- Trust lives in relationships only.

Choices made because of AI content policy are logged in
[content-policy-log.md](../content-policy-log.md).

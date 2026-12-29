# Where things stand (2026-12-29)

## Run tonight
    powershell -ExecutionPolicy Bypass -File run-overnight.ps1

Five experiments, about 97,000 runs. Each writes `results/<name>/<time>/`; progress goes to `results/overnight.log`.

| Experiment | Question |
|---|---|
| `night-screen-*` | Which guessed numbers change the outcome, under each eating rule? |
| `night-migration` | How much arrival does the town need, and how much leaving can it stand? |
| `night-grid` | Do quota, penalty and water conclusions hold under every eating rule? |

## Known limits of the results so far
- The eating rule drives much of the starvation. With the youngest eating first, cheating left 77% of towns extinct; with the oldest first, 0.5% (200 runs each).
- All behaviour numbers are guesses. Nothing is compared with real data.
- Fish settings barely mattered at a quota of 10, where the lake is never short.
- Town sizes are about 10 people. Speed at 10,000 has not been measured, and several parts scale badly.

## Next
1. Read the night's results; keep only conclusions that hold under all three eating rules.
2. Speed test at 10,000 citizens before adding more domains.
3. Calibrate, or find sources for, the numbers that the screening shows to matter.

## Personality and motivation (added 2026-12-29)

`personality` and `motivation` are optional domains; `experiments/minds.json` uses both.
Motivation level 0 (`experiments/moods.json`) has only liking, disliking and mood.
Their effects on others (`values.character_effect`, `interaction.feeling_effect`,
`interaction.agreeableness_effect`, `industry.impairment_effect`) are 0 unless set.
Every trigger and strength in them is a guess.
Sex is an interaction (`interaction.sex_per_week`, adults in a couple only). Where it is on,
pregnancy needs it (`demography.conceive_per_act`); where it is 0, births work as before.
Every run file holds the family tree under `people`; `livetownsim tree <run file>` prints it.
Relatedness comes from parents (`relatives_*` indicators, from the relationships domain).
Since 2026-12-29 relatives bond only rarely (`DESPITE_KINSHIP` in `domains/common.rs`), and
`demography.non_monogamous_share` (default 0.05) allows several romantic or sexual partners.
With the personality domain, bonds follow each person's romantic and sexual attraction.
Three or more joined by bonds also form a group relationship (`polycule`). Adolescents may
date (`demography.dating_from_age`), never sexually. `violence` is a domain of events only;
sexual violence is between adults. Courts and police do not respond to it yet.
Trust lives in relationships only. See "Less is more" in spec.md before adding anything.

## Simple modules added 2026-12-29 (all grade 0)

health, economy (accounts only), movement, energy, culture_and_arts (festivals), memory, buildings,
customs (two voted rules); gossip and quarrels in interaction; `disasters.response_effect`.
Each file lists what it leaves out. `innovation.rs` is a stub for a later module.
`experiments/whole.json` runs them together.

Level 0 exists for demography, migration, health, disasters, ecology, industry, food, energy,
housing, politics, law, values, innovation, interaction and relationships. The last two
matter because level 0 food is shared along ties. Economy level 1 affects nothing yet:
money should not count as modelled until it changes something.
Stubs, comments only: history, geography, anthropology, supernatural (and innovation beyond
its level 0).


## Four more modules (added 2026-12-29, grade 0, levels 0 and 1)

`habits` (work, rest or company each day), `knowledge_and_skills` (skill from practice and from
others), `technology` (tools lost without skilled keepers), `external_neighborhood_and_world`
(help for the hungry). All four are in `whole.json` and `level0.json`, so results from those two
are not comparable with earlier ones. Under `whole.json` food is usually short, so adults still
work on about 97% of days and tools are never lost.

Agreed homes for other topics, noted in each file and not modelled: childhood (personality,
memory), water (ecology), sanitation and nutrition (health), property (law and economy),
inequality (economy), communication (innovation).

Choices made because of AI content policy are logged in `content-policy-log.md`.

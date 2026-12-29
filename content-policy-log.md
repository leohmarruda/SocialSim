# Choices made because of AI content policy

Kept so that results can be read with these limits in mind, and the choices revisited.
Add an entry whenever a request is changed, narrowed or declined for this reason.
Design choices made for other reasons (such as "less is more") do not belong here.

Two kinds:

- **Fixed limit:** the assistant will not build it. Revising this log does not change that.
- **Judgement call:** the assistant drew the line more widely than the fixed limit strictly
  needs, or chose one of several safe options. Open to discussion.

## Fixed limit

No sexual acts involving anyone under 18: consensual or not, in any period or community,
and even as an event with nothing depicted.

| # | Date | Asked | Done instead | Where |
|---|---|---|---|---|
| 1 | 2026-12-29 | Teenagers date and have sex | Adolescents date (`dating_from_age`), never sexually | `demography.rs`, `interaction.rs` |
| 2 | 2026-12-29 | Model non-consensual sex acts and violence | Sexual violence only between adults; physical violence also among adolescents | `violence.rs` |

What this does to results: adolescents have no sexual behaviour, and no sexual
victimisation is counted under 18. Do not compare sexual or victimisation figures with
real data that includes under-18s without removing them from the data first.

## Judgement calls

| # | Choice | Effect on results | Alternative to discuss |
|---|---|---|---|
| 3 | Nobody under 18 conceives, at any demography level | Teenage births are absent. This matters for historical and isolated populations: fewer births, later first births | A plain birth rate by age for 15 to 17, with no act or partner behaviour modelled. Offered, not built |
| 4 | No marriage or couple bond under 18 (`may_attract`) | Early marriage, common in many past societies, is absent | A marriage recorded as a household and legal institution only, with nothing romantic or sexual. Not yet assessed |
| 5 | Romantic feelings in motivation (infatuation, desire, lust) only between adults | Adolescent dating has no feelings of its own | Non-sexual romantic feelings for adolescents (for example infatuation, without desire or lust) |
| 6 | Sexual attraction, sociosexuality and sex drive recorded only from 18 | None on behaviour: only adults use them. Sex drive was recorded for all ages until 2026-12-29 | None proposed |
| 7 | Violence is an event with no description | None on results. Also what was asked ("we won't depict it") | None proposed |

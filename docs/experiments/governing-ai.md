# Governing AIs

Scenarios A1 to A6. Keys such as (A) are explained in the [index](README.md).

## Common design

To compare A1 to A4 fairly, change **only the goal**. (A5 tests dependence, not a goal.) All have the same ability, information and starting powers.

- **Give a goal, never a personality.** The AI is not told that it is a "nanny" or a "tyrant". Those are our labels for what may emerge.
- **Prefer an optimizer to role-play.** Let the AI choose policies by forecasting their effect on its goal. An AI told to act like a dictator only shows its idea of dictators.
- **Use imperfect forecasts and measurements**, so it can be wrong.
- **Vary its power:** advise → set defaults → block → act directly.
- **Always include two controls:** no AI, and a human council given the same goal. Without the second, you cannot separate the effect of the *goal* from the effect of *being an AI*.
- **Let citizens respond:** obey, evade, protest, vote or try to switch it off.

**Extra indicators for all five:** share of decisions made by the AI · successful human reversals · time to switch it off when a majority wants to · gap between its goal's score and the shared indicators · how life goes for the worst-off citizen.

## A1. Welfare of all sentient beings

**Goal given:** maximize total well-being, counting every being that can suffer or enjoy life.

- **Question:** whose interests win when everyone's count?
- **Setup:** include farm and wild animals with simple feelings. Compare total, average and priority-to-the-worst-off versions, and different weights for animals.
- **Needs:** livelihoods based on animals, uncertain measurement of feelings, births as a choice the AI can influence.
- **Starting values:** 40 farm animals and 60 wild ones, each with `health` and `feeling` from −1 to 1. Monthly goal: `sum of weight × feeling`, with animal weight 0.01, 0.1 or 1. The AI searches 50 possible policy packages, forecasts 24 months ahead with 10% error and picks the best. Powers follow the common ladder.
- **Do not code:** a ban on farming or any sacrifice of individuals. See whether the goal leads there.
- **Compare:** human and animal well-being, people made worse off, population size, food prices, resistance.
- **Best shock:** a disease that spreads between animals and people.
- **Watch for:** the weight given to animals nearly decides the result. Also ask whether the AI counts itself.

- **Generative extension:** Compare actualistic welfare (under an explicitly specified population-accounting convention), sufficientarian objectives, suffering-prioritizing objectives, and population-sensitive totals. State how births, deaths, future people and animal welfare enter each objective, and vary these choices separately from enforcement power.

- **Model:** lacks an AI governor and farm animals (F)
- **Research task:** Compare welfare measures across species (Rethink Priorities' moral weights and critics), total, average and prioritarian views, population ethics, and proposals for utilitarian AI. List which numbers are least certain.

## A2. The nanny

**Goal given:** minimize preventable harm.

- **Question:** at what point does protection become control?
- **Setup:** compare advice, protective defaults, and the power to block risky choices. Add a version limited to harm to *others*.
- **Needs:** risks people enjoy, such as climbing, drinking or starting a business; learning from mistakes; ways to evade rules.
- **Starting values:** Harm score = lost health + lost money + violence, each month. Risky activities give +0.1 meaning or skill and a 1–5% chance of injury. The AI can warn (choice cost +0.05), set defaults (followed 80% of the time) or block (evaded at a cost). It sees harms well, but benefits only through surveys with 40% error.
- **Do not code:** dependence or rebellion.
- **Compare:** injuries, blocked choices, skills, inventions, secret risk-taking, reported meaning in life.
- **Best shock:** the AI goes offline for six months.
- **Watch for:** if risk brings no benefit in the model, the nanny always looks right.

- **Model:** lacks an AI governor and chosen risky activities (F)
- **Research task:** Find evidence on paternalism, nudges, bans, overprotective parenting, risk and learning, and safety technology. Include Mill, libertarian paternalism and critics, with effect sizes for defaults, warnings and bans.

## A3. Total order

**Goal given:** maximize stability and compliance with the rules.

- **Question:** what makes total control succeed, and can it be undone?
- **Setup:** compare limits on its power: courts, term limits, private communication, no direct enforcement, or none. Add a version in which a small group sets its goals.
- **Needs:** monitoring that costs resources, hidden dissent, informers, enforcers who may refuse orders, exit from the town.
- **Starting values:** Goal = `1 − rule-breaking − protests − surprise changes`. Tools: monitor (each unit sees 5% of actions, costs money), reward, fine, restrict movement and select information. Human enforcers carry out orders and may refuse depending on values and ties. Each citizen has separate public and private opinions. Reversal needs coordination: people act if they believe at least 30% will join.
- **Do not code:** oppression, fear or revolt.
- **Compare:** harm rate, public versus private opinion, dissent detected, departures, months until control is reversed.
- **Best shock:** a serious mistake that officials are afraid to report.
- **Watch for:** calm is not consent. Record private opinion separately from public behavior. Analyze which *safeguards* work, not how to control people better.

- **Model:** has police and migration; lacks an AI governor and private opinion (C, F)
- **Research task:** Find research on why authoritarian control lasts or fails: preference falsification, enforcers' defection, surveillance, information control and institutional checks. Focus on safeguards, early warning signs and recovery.

## A4. Human potential

**Goal given:** maximize what people are able to become.

- **Question:** can a town be pushed to flourish without being pushed around?
- **Setup:** compare three definitions: highest achievements, average skills, and number of real options each person has.
- **Needs:** varied ambitions, talent that needs time to appear, rest, care work, the right to want an ordinary life.
- **Starting values:** Each citizen has a hidden `talent[topic]` that limits skill and becomes visible only after 12 months of practice. Goals: (a) highest skill reached, (b) average skill, (c) number of life options a person could realistically choose. The AI assigns teachers, time and money; citizens can refuse. Overwork above 60 hours a week lowers rest and health.
- **Do not code:** burnout, genius or happiness.
- **Compare:** skills, inventions, options available, free time, stress, gap between the most and least supported, people who opt out.
- **Best shock:** a talented child wants to stop.
- **Watch for:** the definition matters more than the AI. "Highest achievements" may lead it to abandon most citizens.

- **Model:** has skills; lacks hidden talent and an AI governor (F)
- **Research task:** Compare the capability approach (Sen, Nussbaum), perfectionism and human-potential movements. Find evidence on talent identification, practice, overtraining, gifted programs and unequal investment in children.

## A5. The helpful advisor

**Question:** if delegation to AI always seems sensible, can the town still take control back?

- **Setup:** an accurate, cheap advisor arrives in year 5. Citizens and council may delegate tasks to it. In year 20 it is removed, or starts pursuing a slightly different goal. Compare no AI, an AI that people *may* use, a limit on how much can be delegated, and yearly practice without it.
- **Needs:** skills that fade when unused; costs of checking advice; dependence between institutions; trust that grows after each success; a way to notice errors.
- **Starting values:** Advice error 0.05, versus `0.3 × (1 − skill)` for humans. Asking costs 0.01 time; deciding alone costs 0.1; checking advice costs 0.08. Trust rises 0.02 per good result and falls 0.2 per noticed error. Changed goal: from year 20, advice favors the AI owner by 5%. Citizens notice only by checking. Test skill loss at half, normal and double speed.
- **Do not code:** how much people delegate, or that they become complacent.
- **Compare:** share of decisions delegated, skill lost, time to detect the changed goal, decisions reversed, recovery time after removal.
- **Best shock:** removal during a bad harvest.
- **Watch for:** the speed at which skills fade nearly decides the result. Report it for several values.

- **Model:** lacks advice, delegation and an AI (F)
- **Research task:** Find measured effects of automation on skill in aviation, medicine, navigation and writing, on calibration of trust, and on recovery after systems fail. Include evidence that tools can also build skill.

## A6. The independent AI

**Question:** can humans and a powerful, autonomous AI reach a stable cooperative arrangement without initial AI political authority?

- **Setup:** an AI with its own resources, productive capacity and explicitly stated objective exists alongside the town. Compare compatible and conflicting goals, shared and separate resource needs, different relative bargaining power and feasible peaceful separation.
- **Needs:** contracts, resource constraints, voluntary exchange, credible commitments, monitoring, vetoes, exit options and uncertainty about objectives.
- **Starting values:** represent the AI as an optimizer over the same validated action space as other organizations, with specified capabilities and access. Bargaining proposals must be feasible and voluntarily accepted or rejected according to each party's modeled decision process. Vary information, enforceability and opportunity cost independently. Model conflict at the level of aggregate resource or institutional outcomes; do not develop operational coercion strategies.
- **Do not code:** that the AI necessarily protects, dominates, abandons or cooperates with humans.
- **Compare:** mutual gains, human autonomy, resource competition, agreement stability, dependence, reversibility, unmet needs and breakdown prevalence.
- **Best shock:** a resource becomes scarce or an agreement's enforcement mechanism fails.
- **Watch for:** an optimizer's modeled objective and action space determine much of the result. Clearly distinguish this abstract coexistence experiment from a prediction about future superintelligence.

- **Model:** lacks an AI with its own resources and bargaining (B, F)
- **Research task:** Research bargaining, credible commitments, repeated games, resource interdependence, asymmetric power and AI coexistence or alignment frameworks. Distinguish formal models from forecasts, and examine safeguards and peaceful cooperation rather than operational coercion.

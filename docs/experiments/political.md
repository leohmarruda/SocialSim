# Political systems

Scenarios P1 to P11. Keys such as (A) are explained in the [index](README.md).

## P1. Lottery council

**Question:** do randomly chosen citizens govern better or worse than elected ones?

- **Setup:** compare an elected council, a council chosen by lottery for one year, and a mixed system with one of each.
- **Needs:** competence that improves with time in office; lobbying; refusal to serve; a rule that keeps the council representative by age and wealth.
- **Starting values:** 7 council seats. Lottery: draw 7 adults, stratified by age third and wealth third; each may refuse with probability `0.5 × (1 − ambition)`. Members estimate proposals with `skill[governing]`, which grows in office. A lobbyist can offer money; accepting is an action with detection chance 0.2.
- **Do not code:** that lottery members are less competent or less corrupt. Draw their traits from the same population.
- **Compare:** policy quality, similarity between council and population, corruption, speed of decisions, accepted losses.
- **Best shock:** epidemic, which demands quick and unpopular choices.
- **Watch for:** if experience has no value in your model, the lottery wins by design.
- **Real reference:** the OECD studied [close to 300 deliberative processes](https://one.oecd.org/document/GOV/PGC/OG%282020%293/en/pdf) using random selection. Most advised governments rather than replacing them, so they say little about full government by lottery.

- **Model:** has elections and a council; lacks lottery selection, proposals and lobbying (A)
- **Research task:** Find evidence on citizens' assemblies and historical lotteries (Athens, Venice, juries): refusal rates, dropout, learning during service, influence of experts and staff, and exposure to lobbying. Compare with evidence on elected councillors.

## P2. Delegated votes (liquid democracy)

**Question:** does letting people lend their vote produce expertise or a new elite?

- **Setup:** citizens vote directly or delegate by topic, and can withdraw at any time. Compare unlimited delegation, a cap of 10 votes† per person, and ordinary elections.
- **Needs:** topic-specific skill; reputation; forgetfulness, so unused delegations persist; visible or secret delegation.
- **Starting values:** Each topic has a delegation link `d[i,topic]` to a person or to oneself. Citizens delegate if `cost of attention > expected gain from voting`, to the contact with the highest `trust × perceived skill`. Links stay until changed; the monthly chance of reviewing one is 0.05, or 0.5 after a visible failure. Follow chains to the end; loops return the vote to its owner.
- **Do not code:** who becomes a super-voter. Let delegation follow from trust and convenience.
- **Compare:** votes held by the top 1% and 5%, length of delegation chains, withdrawal rate after a bad decision, decision quality.
- **Best shock:** a scandal involving the most trusted delegate.
- **Watch for:** citizens who always monitor their delegates are unrealistically attentive.
- **Real reference:** a study of the German Pirate Party found that ["super-voters" emerged](https://arxiv.org/abs/1503.07723) but often voted with the majority instead of using their full power.

- **Model:** lacks proposals, votes and delegation (A)
- **Research task:** Find data on delegation in LiquidFeedback, corporate proxy voting and online governance tokens: share who delegate, concentration, chain length, how often people revoke, and turnout over time.

## P3. Weighted votes (quadratic voting)

**Question:** can a minority that cares deeply be heard without ruling?

- **Setup:** each citizen gets 100 credits† a year. One vote on an issue costs 1 credit, two cost 4, three cost 9. Compare with one person, one vote.
- **Needs:** intensity of preference, not only direction; vote trading; collusion; variants with equal credits and with credits bought with money.
- **Starting values:** 100 credits a year, `cost = votes²`. Citizens split credits in proportion to `|estimated effect|`. Allow a pact: two citizens with a tie above 0.6 may trade votes; breaking a pact lowers trust by 0.3. In the paid version, extra credits cost money.
- **Do not code:** how often people collude. Let them discover that it pays.
- **Compare:** satisfaction weighted by how much people care, minority wins, majority losses, collusion rate.
- **Best shock:** a project that badly harms 10 households and slightly benefits everyone else.
- **Watch for:** if citizens never collude, the system looks better than it should.
- **Real reference:** Colorado legislators used it to [rank budget bills](https://www.radicalxchange.org/wiki/colorado-qv/), but the results were not binding.

- **Model:** lacks proposals, votes and credits (A)
- **Research task:** Find theory and experiments on quadratic voting and funding: how people distribute credits, collusion, identity fraud, wealth effects, and results compared with majority voting. Include critics.

## P4. Betting on policy (futarchy)

**Question:** can people agree on goals and let betting markets choose the means?

- **Setup:** citizens vote on a goal, such as needs met. Markets estimate which policy would best achieve it, and the winning policy is adopted.
- **Needs:** private information, unequal wealth, risk tolerance, manipulation, a way to settle bets on policies never tried.
- **Starting values:** Every quarter, open two markets per proposal: expected `needs met` if adopted and if rejected. Price moves with bets: `price += 0.05 × net money bet / market size`. Citizens bet if their estimate differs from the price by more than 0.05, up to `risk × 10%` of their money. Adopt if the first price is higher; cancel bets on the option not taken.
- **Do not code:** that markets are accurate. Accuracy should depend on who bets and what they know.
- **Compare:** forecast accuracy, needs met, gap between the chosen indicator and actual well-being, influence of the wealthy.
- **Best shock:** a rich citizen who gains from a harmful policy.
- **Watch for:** the town may improve the measured number while life gets worse. That may be the most interesting result.

- **Model:** has money and a market for fish; lacks proposals and betting markets (A)
- **Research task:** Find evidence on prediction-market accuracy, thin markets, manipulation attempts and conditional markets, and on futarchy proposals and trials. Include the problem that a price may show correlation, not cause.

## P5. Rule by the informed (epistocracy)

**Question:** does giving more power to knowledgeable citizens improve decisions, and for whom?

- **Setup:** use the forms discussed by Jason Brennan: only those who pass a test vote; everyone votes but some votes count more; a random group is trained and then votes; everyone votes but a council of the informed can veto; and a "simulated oracle" that estimates what the public would choose if informed. Compare with equal votes.
- **Needs:** separate knowledge, values and self-interest; unequal access to education; who writes the test; cheating and coaching.
- **Starting values:** Yearly test score = `skill[governing] + error (0.1)`; skill depends on 12 years of schooling quality, linked to parents' wealth at 0.4. Threshold: top 50%. Plural version: 1 to 3 votes by score. Veto council: 5 top scorers, 3 votes to block. Oracle: compute each citizen's vote again with error set to 0. Vary the link between school and wealth from 0 to 0.8.
- **Do not code:** that knowledge makes people wiser or less selfish. Knowledge should improve predictions only.
- **Compare:** forecast accuracy, needs met for those **without** full votes, makeup of the electorate, changes to the test, accepted losses.
- **Best shock:** a policy that helps test-passers and harms the rest.
- **Watch for:** the main objection is demographic: test-passers may share interests and blind spots. If knowledge is spread evenly across groups, you have removed that objection by design.
- **Real reference:** a [summary of the six forms](https://philarchive.org/archive/KULWNA), with a critique.

- **Generative extension:** Distinguish factual forecasting skill, knowledge of consequences, and normative preferences; experts need not agree about what citizens ought to value. Test identical forecast accuracy with different value distributions.

- **Model:** has skills and elections; lacks proposals, tests and weighted votes (A)
- **Research task:** Summarize Brennan's forms of epistocracy and the strongest replies (Estlund, Landemore, demographic objections). Find data on how political knowledge varies by income, sex and education, and whether knowledge changes policy views.

## P6. The ladder of councils (indirect elections)

**Question:** does electing leaders through several levels select for competence or for loyalty?

- **Setup:** citizens elect neighborhood councils, which elect a district council, which elects the town leader. Compare direct election, the ladder with free nominations, and the ladder with nominations approved by a single organization.
- **Needs:** personal knowledge of candidates at each level, favors, ambition, promotion records, information lost between levels.
- **Starting values:** 3 levels: 10 neighborhoods elect 3 members each; these 30 elect a council of 9; the 9 elect the leader. Voters judge people they know with small error (0.1) and strangers with large error (0.4). Reports passed upward can be softened: hiding a problem is an action that raises promotion chances. Approval version: a 5-person body removes candidates below its own trust threshold.
- **Do not code:** that higher levels choose better, or that approved candidates are loyal.
- **Compare:** leaders' competence, distance between citizens' and leaders' priorities, turnover, favors exchanged, time to remove a bad leader.
- **Best shock:** a local disaster that lower councils would prefer to hide.
- **Watch for:** the ladder and control over nominations are two different mechanisms. Test them separately.
- **Real reference:** in China, [local congresses are directly elected and higher levels are chosen by the level below](https://en.wikipedia.org/wiki/Elections_in_China), with Communist Party control over nominations. Only the third version resembles it.

- **Model:** has single elections; lacks levels of councils, proposals and reports (A)
- **Research task:** Find research on indirect elections (China's people's congresses, US Senate before 1913, electoral colleges, party conferences): candidate selection, loyalty versus performance in promotion, and information hidden by lower levels. Separate official rules from practice.

## P7. The pirate platform

**Question:** can a town govern itself through a permanent open platform?

- **Setup:** inspired by the Pirate parties. Anyone can propose; proposals need a minimum of support to advance; rivals can offer alternatives; people vote or delegate by topic; all public records are open. Test the complete package, then remove one element at a time.
- **Needs:** limited time and attention, unequal digital skill, fake accounts, organized groups, privacy of votes.
- **Starting values:** Anyone may propose at a time cost of 0.1. A proposal needs support from 10% of active members within 2 months, then has 1 month of discussion with rival versions, then a vote. Attention budget: 5 items a month. Delegation as in P2. Votes are public or secret by setting. Fake accounts: 1% chance per bad actor per month, detected at 0.3.
- **Do not code:** participation rates. Let people decide whether taking part is worth their time.
- **Compare:** active citizens over time, share of proposals by the top 5%, time to decide, quality of decisions, people harassed over public votes.
- **Best shock:** an urgent decision during a period of low participation.
- **Watch for:** P2 tests delegation alone. This tests whether the whole package survives fatigue.

- **Model:** lacks proposals, delegation and attention budgets (A)
- **Research task:** Study the Pirate parties of Germany, Sweden, Iceland and Czechia, LiquidFeedback, Decidim and vTaiwan: participation over time, quorums, harassment, conflicts about anonymity, and reasons for decline or success.

## P8. The expert government (technocracy)

**Question:** when do experts govern well, and who corrects them?

- **Setup:** ministries are led by people chosen through exams and performance. Compare full expert rule, experts who choose the means while voters choose the goals, and independent expert agencies beside an elected council.
- **Needs:** expertise limited to a field, honest disagreement among experts, career incentives, facts experts lack about daily life.
- **Starting values:** 4 ministries (economy, health, resources, order). Ministers are the highest scorers in a topic exam. Their error is small in their topic and normal elsewhere. They see average effects but not `effect[i]` for groups they have no ties with. Complaints reach them with probability 0.2 + 0.6 × trust. Separate each proposal's score into means (testable) and goals (value weights).
- **Do not code:** that experts are neutral, or that they are arrogant.
- **Compare:** needs met, errors and time to correct them, complaints answered, similarity between experts and population, performance on questions of **values** compared with technical ones.
- **Best shock:** a new problem outside every expert's field.
- **Watch for:** P5 changes who *votes*. This changes who *decides*.

- **Model:** has elected government; lacks ministries, exams and proposals (A)
- **Research task:** Find evidence on technocratic governments, independent central banks, city managers and exam-based civil services: performance, legitimacy, blind spots, and correction of errors. Include cases of success and failure.

## P9. AI politicians, seat by seat

**Question:** is there a point after which humans can no longer take power back?

- **Setup:** a 20-seat council† gains one AI member every two years†. Compare a fixed schedule, seats won only if citizens vote for an AI, a cap at half the seats, and a human council of the same competence.
- **Needs:** AI members that may have the same or different designs; citizens' political skills that fade or grow with use; the right to remove AI members; what happens to former politicians.
- **Starting values:** 20 seats; one AI seat every 24 months. AI members estimate effects with error 0.05 but share the *same* error, so they fail together. People's `skill[governing]` fades when they hold no role. Reversal is possible if (1) 60% support it, (2) at least 10 citizens have skill above 0.5 and (3) nobody with control over the systems blocks it. Test all three every 4 years.
- **Do not code:** a tipping point, or growing trust in the AI. Test every few years whether a vote to reverse it could pass **and** be carried out.
- **Compare:** seats held by AI, human candidates per seat, similarity among AI votes, attempts to reverse, share that succeed, needs met.
- **Best shock:** all AI members make the same mistake at once.
- **Watch for:** separate "citizens are satisfied" from "citizens could still change their minds".

- **Generative extension:** Compare heterogeneous AI models with different objective functions, forecast errors and capabilities against the correlated-error baseline. Do not assume diverse providers produce independent errors.

- **Model:** lacks an AI governor and proposals (A, F)
- **Research task:** Find research on automation bias, loss of skills through automation, algorithmic government, AI candidates and gradual disempowerment. Look for measured rates of skill loss and of people overriding automated advice.

## P10. Marketplace of governments

**Question:** does competition among governments select for institutions that people prefer or institutions that are good by other measures?

- **Setup:** two or more towns with different charters; citizens may found new communities and migrate. Compare fixed jurisdictions, low-cost exit, high-cost exit and portable benefits. Initially match resource endowments.
- **Needs:** identity, family ties, transport, assets, migration rights, public goods, trade and cross-border externalities.
- **Starting values:** settlements maintain separate charters and budgets; moving requires housing, travel time and any lawful entry requirements. Agents compare uncertain expected opportunities and social connections. New settlements require a viable founding group and resources; all transfers balance. Use two towns initially.
- **Do not code:** that the most popular government is best, or that competition improves institutions.
- **Compare:** mobility, satisfaction, welfare of stayers and movers, distribution of resources, institutional imitation, externalized costs, exit barriers.
- **Best shock:** one town loses its main source of revenue.
- **Watch for:** migration is selective; a desirable town can become inaccessible through housing scarcity. Successful institutions and prosperous populations need not be causally equivalent.

- **Model:** has arrivals and departures; lacks a second town (D)
- **Research task:** Study institutional competition, governance choice, migration, jurisdictional sorting and public-goods spillovers; distinguish sorting effects from institutional effects. Compare competing accounts of whether exit improves accountability.

## P11. Society from scratch

**Question:** what social institutions arise when a population begins without official government or established property rights?

- **Setup:** settlers start with sufficient basic resources but no charter, distribution rule, political office or formal ownership structure. Vary initial trust, diversity, scarcity, education and availability of exit.
- **Needs:** possession versus recognized property; negotiations, collective action, mutual aid, adjudication and enforcement costs.
- **Starting values:** support actions to claim, share, exchange, propose rules, form associations, accept or reject contracts and resolve disputes. A charter becomes operational only if its adoption and enforcement requirements are met. Physical access and possession exist even in the absence of recognized ownership.
- **Do not code:** that hierarchy, private property, democracy or communal ownership inevitably emerges.
- **Compare:** time to first stable institutions, diversity of institutional forms, violence, distribution, cooperation, legitimacy, reversibility and survival.
- **Best shock:** a shared resource becomes scarce.
- **Watch for:** the action grammar already encodes a theory of possible institutions. Compare alternative grammars and record institutions that could not be expressed.

- **Model:** has associations and no-government towns; lacks founding, contracts and property claims (A, B)
- **Research task:** Research spontaneous order, commons governance, collective action, bargaining and the emergence of property and authority. Seek evidence on founding and frontier communities while avoiding treating historical starting conditions as institution-free.

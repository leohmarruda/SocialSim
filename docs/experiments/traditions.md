# Ethical and spiritual traditions

Scenarios T1 to T15. Keys such as (A) are explained in the [index](README.md).

## Common design

These scenarios ask how a tradition's **reasons, practices and institutions** shape a town. They do not rank religions or say which is true.

**Generative extension for all T1–T15:** allow conversion, reinterpretation, dissent, hybrids, institutional fragmentation and secularization. Use several defensible interpretations of each tradition and let citizens dispute them. Avoid assigning adherence the same deterministic outcome as the moral doctrine it describes. Compare fixed-adherence and evolving-adherence treatments.

**Why extra care is needed.** AI models have been found to [stereotype Hinduism and Buddhism and stigmatize Judaism and Islam](https://arxiv.org/abs/2407.06908). If you tell a citizen "you are Muslim" or "you are Hindu", you may be measuring that bias.

**Encode four things, without naming the tradition to the AI:**

1. **Reasons:** what counts as a good reason to act
2. **Practices:** what people regularly do, such as gather, rest, give, confess, meditate or study
3. **Institutions:** who teaches, judges, cares and decides
4. **Failure:** what happens after someone does wrong

**Do not code, in any of them:** kindness, obedience, wealth, tolerance, violence or happiness as effects of the tradition.

**Always include these controls**

| Control | What it separates |
|---|---|
| Same gatherings and mutual aid, no doctrine | Belief from community |
| Invented doctrine with arbitrary rituals | This tradition from any shared tradition |
| Same doctrine, few practices | Ideas from habits |

**Vary three things:** share of followers (10%, 50%, 90%)†, how strictly each person follows, and how open the group is to others.

**Common indicators:** help given to followers and to **outsiders** · how wrongdoers and dissenters are treated · freedom to leave · gap between stated values and actions · care for the weakest · position of women · conflict and reconciliation · meaning reported in life.

**Before running:** have the rules reviewed by a knowledgeable follower and by a fair critic. Every tradition here contains major internal disagreements, so label results "this version of".

## T1. Utilitarian

**Question:** does aiming at the greatest total good protect individuals?

- **Encode:** choose what brings the most well-being overall, counting everyone equally. Test both judging each act and following rules that work best in general.
- **Starting values:** Value score = sum of expected gains over everyone affected, with weight 1 each. People can estimate effects for at most 10 others; beyond that, use averages. Rule version: choose among 10 fixed rules, reviewed every 5 years by results.
- **Revealing situation:** helping many requires breaking a promise to one person.
- **Compare:** total and worst-off well-being, promises kept, help to distant strangers, time spent calculating.
- **Watch for:** A1 gives this goal to a powerful AI. Here, ordinary people with limited knowledge follow it.

- **Model:** lacks scored choice over effects on others (G)
- **Research task:** Compare act and rule utilitarianism, demandingness, rights objections and limited knowledge. Find evidence on how people who hold utilitarian views actually give, keep promises and treat those close to them.

## T2. Virtue ethics

**Question:** what happens when people ask "who should I be?" instead of "what should I do?"

- **Encode:** character formed by habit and example; courage, justice, moderation and practical wisdom; mentors.
- **Starting values:** Each citizen has `habit[virtue]` for courage, justice, moderation, honesty and practical wisdom. Acting on one adds 0.01; acting against it removes 0.02. A strong habit makes the action cheaper. Young people copy the most admired adult, with admiration based on what they *see*.
- **Revealing situation:** a respected mentor turns out to be a fraud.
- **Compare:** consistency when nobody is watching, imitation of role models, handling of new situations, quality of mentors.
- **Watch for:** someone decides what counts as a virtue. Compare lists chosen by elders, by vote and by each person.

- **Model:** has habits; lacks virtues and copying admired people (G)
- **Research task:** Compare Aristotle, MacIntyre and modern virtue ethics with the situationist critique (Doris, Harman). Find evidence on habit formation, role models and whether honesty is stable across situations.

## T3. Nietzschean

**Question:** can a town live by creating its own values?

- **Encode:** self-overcoming, creating values, suspicion of herd morality and resentment, saying yes to life, including its suffering.
- **Starting values:** Replace `fit with values` by a personal table of 5 values that citizens can rewrite after a crisis, at a cost of 0.2 belonging. Meaning rises from difficult works completed. Resentment = blocked wishes attributed to others; it may turn into a moral claim that spreads like a belief.
- **Revealing situation:** a talented citizen must choose between a great work and a sick relative.
- **Compare:** original works and customs, conformity, resentment, isolation, care for the vulnerable.
- **Watch for:** reducing Nietzsche to "the strong rule the weak" is a caricature. He wrote no political program, so any town-wide version is an interpretation.

- **Model:** lacks personal value tables (G)
- **Research task:** Summarize self-overcoming, revaluation of values, ressentiment and the overman in Nietzsche's texts, the main scholarly disputes, and misuse by later movements. Suggest which ideas can be modeled without caricature.

## T4. Ethics of care

**Question:** can care for particular people be extended to a whole town?

- **Encode:** responsibility within relationships, attention to need, context over abstract rules, care recognized as work.
- **Starting values:** Value score = `tie × need of the other`, updated by contact. Care takes hours and lowers rest. Attention: citizens notice a need with probability equal to the tie, or 0.05 for strangers. Extension version: each month people may visit one stranger, creating a new tie.
- **Revealing situation:** a nurse must choose between her own mother and two strangers.
- **Compare:** care given and received, who does the caring, exhaustion, help for people with no relationships.
- **Watch for:** favoritism toward one's circle, and care falling mainly on women. Do not assign it by sex; see whether it drifts there.

- **Model:** has ties; lacks noticing need and giving care (G)
- **Research task:** Compare Gilligan, Noddings, Tronto and Held, and critics on favoritism and gender. Find time-use data on care, caregiver burnout and programs that extend care to strangers.

## T5. Nonviolent Communication

**Question:** can a town live without retribution?

- **Encode:** three principles from Marshall Rosenberg's work. **No retribution:** harm is not answered with punishment or moral blame; force is allowed only to protect. **Needs:** every action, even a harmful one, is an attempt to meet a need. **Compassion:** people express and listen through observation, feeling, need and request.
- **Starting values:** After harm, remove `punish` and `blame` from followers' preferred actions (value −1, still possible). Add `ask about needs`, `make a request` and `protect` (temporary separation, reviewed monthly). A dialogue raises understanding by `0.2 × listener's skill`; if both sides identify the unmet need, search for an action that improves both. The other person may lie or refuse. Versions: principle only, method only, both.
- **Revealing situation:** a person causes serious harm, expresses no regret and may do it again.
- **Compare:** needs met on both sides, repeat harm, victims' recovery and satisfaction, use of protective force, people taking advantage, unspoken anger.
- **Watch for:** two different things can fail: the *principle* (no retribution) and the *method* (the way of talking). Test each alone and together.

- **Model:** has quarrels and making up; lacks responses to harm (E, G)
- **Research task:** Study Rosenberg's Nonviolent Communication, especially needs, protective versus punitive force and restorative circles (including Dominic Barter's work in Brazil). Find outcome evidence, limits with abuse or unequal power, and critiques.

## T6. Catholic

**Question:** how do a universal church and local community share responsibility?

- **Encode:** human dignity, common good, solidarity, decisions made at the lowest capable level (subsidiarity), sacraments, confession and forgiveness, hierarchy, priority for the poor.
- **Starting values:** Weekly gathering (+0.02 ties); fund from 2% of income for the poorest; confession: admitted harm lowers guilt and asks for repair. Problems go first to the neighborhood, and move up only after 2 failed months. One priest per 100, one bishop appointed from outside.
- **Revealing situation:** the bishop and the local parish disagree about a popular but unjust custom.
- **Compare:** charity, local initiative, reconciliation, handling of wrongdoing by clergy, influence of the hierarchy.
- **Watch for:** large differences between, for example, liberation theology and traditionalist groups.

- **Model:** has a church that meets; lacks giving, confession and escalation (G)
- **Research task:** Summarize Catholic social teaching (dignity, common good, solidarity, subsidiarity), parish life, confession and church governance, with internal disagreements. Find evidence on charity, education, community and institutional failures, including abuse cases.

## T7. Protestant

**Question:** what follows when each person reads and interprets for themselves?

- **Encode:** salvation by faith, scripture as the main authority, priesthood of all believers, daily work as a calling, congregations that can split.
- **Starting values:** Everyone reads weekly: `skill[reading] += 0.02`. Each citizen forms their own interpretation (5 values). A congregation splits if the gap between two groups exceeds 0.4 and one has 10 or more members. Leaders are chosen locally. Run Lutheran-, Calvinist- and Pentecostal-inspired versions.
- **Revealing situation:** a disagreement over interpretation divides the congregation.
- **Compare:** literacy, new congregations, work and saving, mutual aid, pressure to conform.
- **Watch for:** Lutheran, Calvinist, Baptist and Pentecostal versions differ greatly. On prosperity, one study found that [literacy explained most of the advantage](https://www.diw.de/de/diw_01.c.763684.de/s_5368.html) in Prussia, not a work ethic; [others attribute it partly to national differences](https://www.cambridge.org/core/product/01BC8631DD2F8254C44DFD4DCD2D2627/core-reader). So code reading, not "hard work".

- **Model:** has beliefs and schooling; lacks reading and congregations that split (G)
- **Research task:** Compare Lutheran, Calvinist, Baptist and Pentecostal ethics, organization and social effects, including in Brazil. Review the debate on Weber, literacy and prosperity, and data on congregational splits and mutual aid.

## T8. Buddhist

**Question:** what happens to an economy and to conflict when people try to loosen attachment?

- **Encode:** reducing suffering, impermanence, compassion for all beings, five precepts, right livelihood, meditation, and lay support for monks and nuns.
- **Starting values:** Meditation is an optional action: after 6 months, a loss lowers needs by 20% less (test 0% too). Five precepts lower the value of killing, stealing, lying, sexual harm and intoxication. Monastics own nothing and depend on daily gifts; donors gain meaning. Animals count in the value score.
- **Revealing situation:** the town could become rich by selling something harmful.
- **Compare:** consumption, reactions to loss, conflicts escalated, treatment of animals, support for monastics.
- **Watch for:** detachment is not indifference. Theravada, Mahayana and secular mindfulness differ.

- **Model:** has beliefs; lacks meditation, precepts and gifts (G)
- **Research task:** Compare Theravada, Mahayana and secular approaches to attachment, compassion, livelihood and monastic economies. Find evidence on meditation's effects with good controls, and historical cases of Buddhist institutions and politics.

## T9. Islamic

**Question:** how do shared worship, law and required giving shape a town?

- **Encode:** five daily prayers, fasting in Ramadan, yearly giving from wealth (zakat, commonly 2.5% above a threshold), no interest on loans (riba), consultation (shura), several schools of law.
- **Starting values:** Prayer: 5 short daily breaks and a weekly gathering (+0.02 ties); one month of daytime fasting a year. Zakat: 2.5% a year on savings above a threshold held for a year, given to defined groups. Loans cannot charge interest: use shared profit and loss, or resale at an agreed margin. Two schools of law may give different answers.
- **Revealing situation:** a promising business needs funding, and interest is not allowed.
- **Compare:** poverty, forms of finance and shared risk, community contact, legal disagreements, treatment of minorities.
- **Watch for:** build in several schools and levels of practice. One uniform "Islamic town" would be a stereotype.

- **Model:** has beliefs; lacks giving on wealth, loans and schools of law (B, G)
- **Research task:** Summarize zakat, riba, shura and the main Sunni and Shia legal schools, with modern disagreements. Find evidence on Islamic finance, zakat's effect on poverty, Ramadan and work, and treatment of minorities in varied historical settings.

## T10. Jewish

**Question:** what does a culture of law, study and argument produce?

- **Encode:** commandments and their interpretation, study in pairs, recorded minority opinions, weekly rest (Shabbat), obligatory giving (tzedakah), saving a life above most rules, communal memory.
- **Starting values:** One day in seven without work (+0.1 rest, +0.03 ties); an emergency overrides it. Obligatory giving of 10% of income. Weekly study in pairs: `skill[argument] += 0.02`. Decisions store majority *and* minority reasons; later councils can reuse a minority reason at half the time cost.
- **Revealing situation:** an emergency falls on the day of rest.
- **Compare:** quality of debates, use of minority opinions later, literacy, rest, aid, continuity as a minority.
- **Watch for:** differences between Orthodox, Conservative, Reform and secular communities. Test as a minority as well as a majority.

- **Model:** has beliefs; lacks days of rest, giving and recorded reasons (A, G)
- **Research task:** Summarize halakha, tzedakah, Shabbat, saving a life, study in pairs and minority opinions, across Orthodox, Conservative, Reform and secular views. Find evidence on education, mutual aid and institutions of minority communities.

## T11. Kardecist

**Question:** how do belief in reincarnation and charity change responsibility and grief?

- **Encode:** many lives, moral progress through effort, charity as central, mediums, study groups, free spiritual assistance.
- **Starting values:** Weekly study group and volunteer shift (4 hours). Followers explain misfortune by past lives with probability equal to belief; this may raise helping *or* blaming, each coded as a separate choice. 3% act as mediums; messages come from their own memory and hopes, not from real knowledge.
- **Revealing situation:** a medium's message accuses an innocent person.
- **Compare:** volunteering, grief, reactions to misfortune, influence of mediums, use of medicine.
- **Watch for:** does a belief in past lives lead people to help those who suffer, or to blame them? Leave both possible. Here the messages are only beliefs; U11 makes them real.

- **Model:** has beliefs; lacks study groups and mediums (C, G)
- **Research task:** Study Allan Kardec's works and Brazilian Spiritism (Chico Xavier, spiritist centers, charity, spiritist hospitals): beliefs on reincarnation and suffering, volunteering, grief, relations with medicine and other religions, and criticism.

## T12. Hindu

**Question:** how do many paths and duties coexist in one town?

- **Encode:** duty that depends on role and stage of life (dharma), consequences of action (karma), several legitimate aims of life, nonharm (ahimsa), many forms of devotion.
- **Starting values:** Each citizen has duties by role (family, work, community, self) with personal weights; a conflict between duties has a cost whichever is chosen. Several paths (devotion, knowledge, action) use different practices but equal status. Ahimsa lowers the value of harming animals. Caste is **not** included by default.
- **Revealing situation:** a person's family duty conflicts with their conscience.
- **Compare:** variety of practices, duties and freedom by sex and age, conflict between paths, treatment of animals, social mobility.
- **Watch for:** traditions are extremely diverse. Do not build in caste as if it were the definition of Hinduism. If you study it, make it a separate scenario that includes anti-caste reform movements.

- **Model:** has beliefs and roles by age; lacks duties that conflict (G)
- **Research task:** Compare dharma, karma, the four aims of life, ahimsa and paths of devotion across Hindu traditions and reformers. Separately summarize scholarship on caste, including Ambedkar's critique and Hindu reform movements. Note regional diversity.

## T13. Taoist

**Question:** can a town prosper by interfering less?

- **Encode:** acting without forcing (wu wei), simplicity, balance of opposites, yielding, closeness to nature, light government.
- **Starting values:** Each problem has a hidden type: solves itself (40%), stays (30%), grows (30%); signs are uncertain. `Wait and observe` is an action that improves the estimate by 10% a month. New rules cost 0.02 of everyone's time a month until repealed. Leaders gain no status from passing rules.
- **Revealing situation:** a slow problem, such as a drying lake, that may or may not solve itself.
- **Compare:** number of rules, failed interventions avoided, slow problems missed, resource level, stress.
- **Watch for:** philosophical Taoism and organized Taoist religion are different. If all problems solve themselves in the model, this town wins by design.

- **Model:** lacks problems of hidden type and waiting as an act (A, G)
- **Research task:** Summarize wu wei, simplicity and government in the Daodejing and Zhuangzi, and organized Taoist religion. Find evidence on when intervention does more harm than good, policy overreaction, and slow problems made worse by waiting.

## T14. Naive egoism

**Question:** what happens when people take whatever benefits them now?

- **Encode:** only one's own benefit counts, judged by immediate results. No attention to reputation, retaliation or the future.
- **Starting values:** Set generosity to 0 and `fit with values` to 0. Horizon: this month only. Ignore how others will react. Everything else is normal, so others can still exclude or retaliate.
- **Revealing situation:** cheating a neighbor pays today, but that neighbor controls the water next month.
- **Compare:** own long-term needs met, cooperation, exclusion by others, damage to shared resources, needs met in the whole town.
- **Watch for:** philosophers who defend egoism rarely mean this version. It mainly serves as a contrast with T15.

- **Model:** has values that decide cheating; lacks selfishness and foresight as set traits (G)
- **Research task:** Find research on myopic self-interest, impulsivity, one-shot games and common-resource collapse. Explain the difference between psychological, rational and ethical egoism, with their main defenders and critics.

## T15. Tactical egoism

**Question:** how close can intelligent selfishness come to morality?

- **Encode:** only one's own benefit counts, but over the long term. People plan ahead, protect their reputation, form alliances and appear generous when it pays.
- **Starting values:** Set generosity to 0 and `fit with values` to 0, exactly as in T14. Horizon: 24 months, with a 2% monthly discount. Predict each contact's reaction from their last 6 interactions. Reputation is public with probability 0.3 per action. Extra actions: ally, promise, feign generosity, hide.
- **Revealing situation:** a perfect, undetectable opportunity to cheat a loyal partner.
- **Compare:** the same indicators as T14, plus behavior when watched and unwatched, betrayals, alliances, spending on reputation, treatment of people with nothing to offer.
- **Watch for:** T14 and T15 must have the **same selfishness**. Change only foresight and the ability to predict others. Mix each with generous citizens, since results may depend on who else is in town.

- **Model:** has reputation and values; lacks planning ahead and predicting others (G)
- **Research task:** Find research on repeated games, reputation, reciprocity, Machiavellianism, signaling and enlightened self-interest (Hobbes, Axelrod, Gauthier, Rand and critics). Give conditions under which selfish agents cooperate, and when they betray.

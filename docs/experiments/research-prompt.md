# Research prompt

For finding realistic rules and values for a scenario. Fill in the scenario's **Question** and
**Research task**, and paste the whole block into an AI with web search or a research mode.

- Use *input* values, such as costs, frequencies and reaction times, to set the simulation.
- Keep *final outcomes*, such as "crime fell 10%", aside to check the model. Do not code them.
- Open the most important sources yourself. AI research can misquote or invent them.

```text
I am preparing a simple agent-based simulation of a small town, simulated day by day. The question is: <question>

RESEARCH TASK
<research task>

Use primary studies, systematic reviews and original texts where possible. Cite and link every source, and say when you could not find or open one. Never fill gaps with invented references or numbers.

RETURN
1. MECHANISMS: 5 to 8 cause-and-effect steps at the level of individual people, each with its evidence.
2. PARAMETERS: a table with name, meaning, low / central / high value, unit, context, source and confidence. Write "unknown" when there is no evidence, and suggest a range to test.
3. DISAGREEMENTS: the strongest competing explanations, each presented as its best defenders would.
4. DO NOT CODE: final outcomes from the literature that should be kept to check the simulation, with their values; identify hypothetical variables that have no real counterpart.
5. MISSING PIECES: important people, costs or side effects that a simple model would probably overlook.
6. FIRST TEST: three predictions whose answer is obvious in advance, to check that the code works.

Separate evidence from assumption, note the country and period of each finding, and avoid stereotypes about any group.
```

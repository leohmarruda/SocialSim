# Economic systems

Scenarios E1 to E5. Keys such as (A) are explained in the [index](README.md).

## E1. Basic income

**Question:** what do people do when survival is guaranteed?

- **Setup:** compare no transfer, aid only for the poor, monthly income for all, and one large payment of the same total value. Vary how it is funded.
- **Needs:** unpaid care, study, small businesses, local prices, taxes, stigma, application errors.
- **Starting values:** Transfer = 50% of the cost of basic needs. Citizens divide 100 hours a week among paid work, care, study, business and rest. Value of money falls as they have more: `log(money)`. Starting a business needs savings of 6 months' income and fails with probability 0.1 a year. Fund it with (a) outside money or (b) a local tax.
- **Do not code:** how much work falls or rises. Let people weigh money, time and purpose.
- **Compare:** hours of paid and unpaid work, new businesses, needs met for the worst-off, prices, who pays.
- **Best shock:** a machine that replaces a third† of jobs.
- **Watch for:** money from outside the town and money from local taxes are different experiments.
- **Real reference:** in rural Kenya, [overall labor supply did not change](https://conference.nber.org/conf_papers/f192616.pdf), but work shifted from wages to self-employment. That money came from donors and the setting was poor and rural, so it may not transfer elsewhere.

- **Model:** has accounts, wages and prices; lacks transfers, time allocation and businesses (B)
- **Research task:** Find randomized and natural experiments on basic income and cash transfers: hours worked, care, businesses, prices and mental health. Separate rich and poor countries, short and long programs, and who paid.

## E2. Expiring money

**Question:** does money that loses value revive a stagnant town?

- **Setup:** start in a recession. Compare normal money, notes that lose 1% a month†, and **the same extra amount of normal money**.
- **Needs:** saving motives, alternative stores of value, trust in the notes, conversion to outside money, credit.
- **Starting values:** Notes lose 1% on the first day of each month. Citizens choose what share of money to spend, lend, convert or keep, using patience and beliefs about others accepting it. Shops accept notes if they believe suppliers will. Conversion to outside money costs 5%. Recession: start with 25% unemployment and demand 30% below capacity.
- **Do not code:** faster spending as a rule. Let people respond to the loss of value.
- **Compare:** how often money changes hands, unemployment, savings for old age, prices, hoarding of goods.
- **Best shock:** the town loses confidence in the issuer.
- **Watch for:** without the third version, you cannot tell expiry from simply adding money.
- **Real reference:** Wörgl, Austria, 1932. It is often called a miracle, but [later research disputes](https://www.ijccr.net/article/download/9551/9197/26316) how its notes actually circulated.

- **Model:** has money, never created or destroyed; lacks spending and saving choices (B)
- **Research task:** Study Wörgl, the Wära and US stamp scrip, Gesell, Fisher and Keynes, plus modern local currencies and negative interest rates. Look for circulation speed, conversion, trust and rival explanations for the results.

## E3. Who owns the workshop

**Question:** how does ownership change work, pay and risk?

- **Setup:** the same business as a private company, a worker cooperative, a town-owned service and a commons shared by users.
- **Needs:** investment, hiring and firing, free riding, internal politics, business failure, access to loans.
- **Starting values:** A workshop of 20 people with `output = 10 × workers^0.7 × average effort`. Effort is a choice that depends on pay, being seen by coworkers and sense of fairness. Private: the owner sets pay and keeps profit. Cooperative: equal vote, profit shared. Town: council sets pay. Commons: users work and take. Loans depend on collateral.
- **Do not code:** different productivity for each type of ownership.
- **Compare:** productivity, pay gap, job security, investment, survival rate, worker satisfaction, customer prices.
- **Best shock:** demand falls by 40%†. Does the business cut jobs, pay or hours?
- **Watch for:** give all types equal starting capital, then test unequal access to loans separately.

- **Model:** has work for food; lacks firms, ownership and loans (B)
- **Research task:** Find evidence on worker cooperatives, private firms, public companies and commons (Mondragon, Italian and Brazilian cooperatives, Ostrom's cases): productivity, survival, wages, investment and layoffs.

## E4. Georgism

**Question:** what happens if the town taxes what people *control* instead of what they *make*?

- **Setup:** replace taxes on work and trade with charges on economic rent: income from holding something scarce that the holder did not create.

| Source of rent | Charge |
|---|---|
| Land and location | Yearly charge on land value, excluding buildings |
| Lake, forest, minerals, water | Fee for extraction |
| Pollution | Fee for using up a shared resource |
| Limited licenses | Regular auctions instead of permanent rights |
| Natural monopolies, such as the bridge or water supply | Town ownership or a charge on excess profit |
| Oligopolies | Charge on profit above a normal return |

  Compare income tax, land charge only, and the full package. Then vary the use of the money: town services or an equal dividend for all.
- **Needs:** land value that depends on location; companies that can merge, collude, hide profit or raise prices; valuation errors; owners rich in land but poor in cash.
- **Starting values:** 100 plots; `land value = distance to center + nearby services + neighbors' activity`. Charge 80% of the estimated yearly land rent, with valuation error 15%. Resource fee per unit extracted. Licenses auctioned every 5 years. A firm's excess profit is what remains above a 7% return. Three shops may collude: a secret agreement that raises prices, broken if one can gain more by cheating.
- **Do not code:** that the charge cannot be passed on to customers, or that it does not affect effort. Let prices and investment respond.
- **Compare:** empty land, rents, prices, number of competitors, resource level, investment, inequality, valuation disputes, forced moves.
- **Best shock:** a new bridge makes one district valuable, or two companies merge.
- **Watch for:** land is fixed in supply, but oligopoly profit may partly reward risk or invention. Test that part separately, since the case for it is more disputed.
- **Real reference:** Georgism covers [land, natural monopolies, pollution rights and natural resources](https://en.wikipedia.org/wiki/Georgism). Extending it to oligopolies in general is a broader modern version.

- **Model:** has house ownership, rent and a tax; lacks land value, markets for land and firms (B)
- **Research task:** Find evidence on land value taxes, resource royalties, spectrum auctions, congestion charges and excess-profit taxes: valuation, who really pays, investment, and evasion. Include critics of extending Georgism to oligopolies and intellectual property.

## E5. Post-labor society

**Question:** what happens when human labor is no longer economically necessary for most production?

- **Setup:** automation gradually replaces task categories, from routine work to most productive labor. Compare private ownership, public ownership, broad individual ownership and cooperatives; cross these with alternative transfer policies and speeds of change.
- **Needs:** capital, energy and maintenance costs, task substitution, remaining scarcity, employment, bargaining, education, leisure and alternative sources of meaning and status.
- **Starting values:** machines consume inputs and deliver output according to production recipes. Adoption depends on cost, financing and expected returns. Labor demand for automated tasks falls only as machines are installed. Citizens choose paid work, learning, care, creative projects, leisure or politics according to their goals.
- **Do not code:** mass unemployment, abundance, boredom, flourishing or inequality as direct effects of automation.
- **Compare:** output, unmet needs, ownership concentration, working hours, access to scarce goods, voluntary activities, purpose, bargaining power and political participation.
- **Best shock:** sudden acceleration of automation or temporary machine downtime.
- **Watch for:** high productivity is not unlimited resources; ownership and allocation can determine who benefits.

- **Model:** has technology and know-how that raise yields; lacks capital, jobs and ownership (B)
- **Research task:** Research task-based automation, technological unemployment, ownership, economic distribution, meaning outside paid work and transitions to shorter work schedules. Treat near-total automation as counterfactual; distinguish empirical evidence from extrapolation.

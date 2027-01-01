# H12 in docs/investigation.md: do body reserves close the gap in the foraging band?
# Run from the project folder, after `cargo build --release`: python reports/h12_reserves.py
import collections, copy, glob, json, os, subprocess

base = json.load(open('experiments/foraging-band.json'))
base['domains']['water']['parameters']['inflow'] = 1500  # plentiful water, as in H9
# name, days, extra a day, share of full needed to conceive; None: no reserves
cells = [('without', None), ('as set', (30, 0.2, 0.7)),
         ('15 days', (15, 0.2, 0.7)), ('60 days', (60, 0.2, 0.7)),
         ('conceive 0.5', (30, 0.2, 0.5)), ('conceive 0.9', (30, 0.2, 0.9)),
         ('extra 0.1', (30, 0.1, 0.7)), ('extra 0.4', (30, 0.4, 0.7))]
exe = os.path.abspath('target/release/socialsim.exe')
os.makedirs('results', exist_ok=True)
for n, (name, reserves) in enumerate(cells):
    e = copy.deepcopy(base)
    e['name'] = f'zz-h12-{n}'
    if reserves:
        days, extra, least = reserves
        e['domains']['food']['parameters']['reserves'] = {'days': days, 'extra_per_day': extra}
        e['domains']['demography']['parameters']['conceive_reserve'] = least
        e['indicators']['record'] += ['reserve']
    path = f'results/{e["name"]}.json'
    json.dump(e, open(path, 'w'))
    subprocess.run([exe, path], check=True, capture_output=True)
    runs = [json.load(open(f)) for f in glob.glob(sorted(glob.glob(f'results/{e["name"]}/*/'))[-1] + 'runs/*.json')]

    def series(key):
        return [x for r in runs for x in r['indicators'][key][10:]]

    def mean(key):
        return sum(series(key)) / len(series(key))

    years = e['time']['years']
    out, under5, to15 = 0, [0, 0], [0, 0]
    for r in runs:
        pop = r['indicators']['population']
        out += len(pop) < years or pop[-1] == 0
        for p in r['people']:
            if p.get('ancestor') or p.get('left') is not None or p['born'] < 3650:
                continue
            for age, k in ((5, under5), (15, to15)):
                if p['born'] + age * 365 <= len(pop) * 365:
                    k[1] += 1
                    k[0] += p['died'] is None or p['died'] - p['born'] >= age * 365
    quarters = [mean(f'hungry_q{q}') for q in (1, 2, 3, 4)]
    reserve = f'{mean("reserve"):4.0%}' if reserves else '   -'
    print(f'{name:12} | people {mean("population"):5.1f} died out {out:3} | eaten of need {sum(series("food_eaten")) / sum(series("meals_needed")):5.1%} '
          f'| under half {mean("days_under_half"):5.1%} | days hungry {mean("days_hungry"):4.0%} | quarters {" ".join(f"{q:.0%}" for q in quarters)} '
          f'| die before 5 {1 - under5[0] / under5[1]:4.0%} | survive to 15 {to15[0] / to15[1]:4.0%} | reserve {reserve}', flush=True)

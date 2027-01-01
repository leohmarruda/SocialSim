# H10 in docs/investigation.md: do the H9 results depend on the two guessed hunger settings?
# Run from the project folder, after `cargo build --release`: python reports/h10_guesses.py
# "--trial" runs one cell with 2 runs of 12 years, only to show that the script works.
import collections, copy, glob, json, os, subprocess, sys

trial = '--trial' in sys.argv
base = json.load(open('experiments/foraging-band.json'))
base['domains']['water']['parameters']['inflow'] = 1500  # plentiful water, as in H9
grid = [(i, s) for s in (30, 60, 90) for i in (0.0, 0.5, 1.0, 3.0)]
if trial:
    base['replications'], base['time']['years'], grid = 2, 12, grid[:1]
exe = os.path.abspath('target/release/socialsim.exe')
os.makedirs('results', exist_ok=True)
for illness, starve in grid:
    e = copy.deepcopy(base)
    e['name'] = f'zz-h10-{"trial-" if trial else ""}i{int(illness * 10)}-s{starve}'
    e['domains']['demography']['parameters'].update(hunger_illness=illness, starve_after=starve)
    path = f'results/{e["name"]}.json'
    json.dump(e, open(path, 'w'))
    subprocess.run([exe, path], check=True, capture_output=True)
    runs = [json.load(open(f)) for f in glob.glob(sorted(glob.glob(f'results/{e["name"]}/*/'))[-1] + 'runs/*.json')]
    years = e['time']['years']
    dead, person_years, out = collections.Counter(), 0, 0
    under5, to15 = [0, 0], [0, 0]
    for r in runs:
        pop = r['indicators']['population']
        person_years += sum(pop[10:])
        out += len(pop) < years or pop[-1] == 0
        for p in r['people']:
            if p.get('ancestor') or p.get('left') is not None:
                continue
            if p['died'] is not None and p['died'] >= 3650:
                dead[p.get('cause')] += 1
            if p['born'] >= 3650:
                for age, k in ((5, under5), (15, to15)):
                    if p['born'] + age * 365 <= len(pop) * 365:
                        k[1] += 1
                        k[0] += p['died'] is None or p['died'] - p['born'] >= age * 365
    def mean(key):
        v = [x for r in runs for x in r['indicators'][key][10:]]
        return sum(v) / len(v) if v else float('nan')
    total = sum(dead.values()) or 1
    share = lambda k: 1 - k[0] / k[1] if k[1] else float('nan')
    print(f'hunger_illness {illness:<3} starve_after {starve:<2} | people {mean("population"):5.1f} died out {out:3} '
          f'| days hungry {mean("days_hungry"):4.0%} | hunger, of deaths {dead["hunger"] / total:4.0%} '
          f'| die before 5 {share(under5):4.0%} | survive to 15 {1 - share(to15):4.0%}', flush=True)

# H7b in docs/investigation.md: does walking farther as the ground empties limit the band?
# Run from the project folder, after `cargo build --release`: python reports/h7_walking.py
import copy, glob, json, os, subprocess

base = json.load(open('experiments/foraging-band.json'))
base['domains']['water']['parameters']['inflow'] = 1500  # plentiful water, as in H9
base['indicators']['record'] += ['walk_km']
walk = {'speed_km_h': 4.5, 'day_hours': 6.5, 'source_round_trip_km': 10}
# name, total gathering ground in km2 (None: as set), food against now
cells = [('A', None, 1), ('B', None, 0.5), ('C', None, 2), ('D', 450, 1), ('E', 900, 1), ('F', 1800, 1), ('G', 450, 0.5), ('H', 1800, 2)]
exe = os.path.abspath('target/release/socialsim.exe')
os.makedirs('results', exist_ok=True)
for name, km2, food in cells:
    e = copy.deepcopy(base)
    e['name'] = 'zz-h7-' + name
    ecology = e['domains']['ecology']['parameters']
    for land in ('wild', 'game'):
        now = ecology[land]['hectares']
        hectares = now if km2 is None else km2 * 100 / ecology['camps']['number']
        ecology[land]['per_hectare'] *= food * now / hectares
        ecology[land]['hectares'] = hectares
    if km2 is None:
        e['indicators']['record'].remove('walk_km')
    else:
        ecology['walk'] = walk
    path = f'results/{e["name"]}.json'
    json.dump(e, open(path, 'w'))
    subprocess.run([exe, path], check=True, capture_output=True)
    runs = [json.load(open(f)) for f in glob.glob(sorted(glob.glob(f'results/{e["name"]}/*/'))[-1] + 'runs/*.json')]

    def mean(key):
        v = [x for r in runs for x in r['indicators'][key][10:]]
        return sum(v) / len(v) if v else float('nan')

    out = sum(len(r['indicators']['population']) < e['time']['years'] or r['indicators']['population'][-1] == 0 for r in runs)
    trip = f'{mean("walk_km"):5.1f}' if km2 else '    -'
    print(f'{name} walk {"on " if km2 else "off"} land {km2 or "as set":>6} food x{food:<3} | people {mean("population"):5.1f} died out {out:3} '
          f'| days hungry {mean("days_hungry"):4.0%} | under half {mean("days_under_half"):5.1%} | gathered {mean("gathered_per_day"):5.1f} '
          f'| round trip km {trip}', flush=True)

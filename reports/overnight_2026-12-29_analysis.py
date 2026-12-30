import json,glob,collections,sys
def load(n):
    f=sorted(glob.glob(f'results/{n}/*/results.json'))[-1]
    j=json.load(open(f,encoding='utf-8')); assert j['complete']; return j
def ext(c):
    n=sum(c['ended'].values()); return c['ended'].get('extinct',0),n
rules=['children_first','adults_first','equal']
out=[]
P=lambda *a: out.append(' '.join(str(x) for x in a))
scr={r:load('night-screen-'+r) for r in rules}
P('## SCREEN')
tot=0
for r in rules:
    j=scr[r]; cs=j['conditions']; base=cs[0]; e,n=ext(base); tot+=sum(ext(c)[1] for c in cs)
    P(f'{r}: conditions={len(cs)} runs={sum(ext(c)[1] for c in cs)} baseline extinct {e}/{n} = {100*e/n:.1f}%  why={base["why_extinct"]}')
    for v in j['experiment']['variables']:
        p=v['path']; row=[]
        for val in v['values']:
            c=[c for c in cs if c['id']!=base['id'] and c['variables'].get(p)==val and all(c['variables'][q]==base['variables'][q] for q in c['variables'] if q!=p)]
            assert len(c)==1,(p,val,len(c))
            e2,n2=ext(c[0]); row.append((val,100*e2/n2))
        P(f'  {p}: base={base["variables"][p]} '+'  '.join(f'{a}->{b:.1f}%' for a,b in row))
P('total screen runs',tot)
P('## MIGRATION')
j=load('night-migration'); 
P('runs',sum(ext(c)[1] for c in j['conditions']))
tab={}
for c in j['conditions']:
    v=c['variables']; e,n=ext(c); tab[(v['food.sharing'],v['migration.arrivals_per_year'],v['migration.departures_per_year'])]=(100*e/n,c['why_extinct'])
for r in rules:
    P(r,'  % extinct by 100y; rows=arrivals, cols=departures 0/0.1/0.3')
    for a in [0,0.1,0.2,0.5]:
        P('  arr',a,'  '.join(f'{tab[(r,a,d)][0]:.1f}' for d in [0,0.1,0.3]), ' causes@dep0:',tab[(r,a,0)][1])
P('## GRID')
j=load('night-grid'); P('runs',sum(ext(c)[1] for c in j['conditions']))
g={}
for c in j['conditions']:
    v=c['variables']; e,n=ext(c); g[(v['food.sharing'],v['industry.daily_quota'],v['law.penalty'],v['ecology.water'],v['ecology.hectares'])]=(100*e/n,c['why_extinct'],n)
for w in ['lake','river']:
  for h in [200,400]:
    for pen in ['none','graduated']:
        P(f'water={w} ha={h} penalty={pen}: % extinct, cols quota None/10/15/20/30')
        for r in rules:
            P('  ',r.ljust(15),'  '.join(f'{g[(r,q,pen,w,h)][0]:5.1f}' for q in [None,10,15,20,30]))
# non-extinct runs: show last-year indicators? only counts
print('\n'.join(out))

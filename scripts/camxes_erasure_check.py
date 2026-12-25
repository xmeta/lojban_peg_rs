import sys,itertools,collections,random,multiprocessing as mp
sys.path[:0]=["scripts"]
import external_diff as e, camxes_erasure_draft as erp
from peg_oracle import Grammar
def init():
    global G; sys.setrecursionlimit(200000); G=Grammar(erp.source())
def f(t):
    try: return "OK" if e.accepts(G,t) else "FAIL"
    except RecursionError: return "DEPTH"
if __name__=='__main__':
    if sys.argv[1]=='det':
        T=[l.rstrip('\n').split('\t')[4] for l in open('../scratchpad/det.tsv')][1:]
    elif sys.argv[1]=='rand':
        W=sys.argv[2].split(','); r=random.Random(int(sys.argv[4])); T=[' '.join(r.choice(W) for _ in range(r.randint(2,9))) for _ in range(int(sys.argv[3]))]
    else:
        W=sys.argv[1].split(','); T=[' '.join(c) for k in range(1,int(sys.argv[2])+1) for c in itertools.product(W,repeat=k)]
    b=e.run_js('../scratchpad/up',T)
    with mp.Pool(initializer=init) as p: a=p.map(f,T,chunksize=20)
    d=[(t,x,y) for t,x,y in zip(T,a,b) if x!=y]
    print(len(T),'ok',b.count('OK'),'diff',len(d),collections.Counter((x,y) for _,x,y in d)); [print(' ',x) for x in sorted(d,key=lambda z:len(z[0]))[:25]]

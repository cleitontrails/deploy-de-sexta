import sys,re,statistics as s
L=open(sys.argv[1]).read().splitlines()
for who in ("cauteloso sabe","descuidado sabe","cauteloso perdido","cauteloso perdido sem ele","cauteloso","descuidado"):
    r=[m for l in L if l.startswith(who+" venceu") for m in re.findall(r"(\d+):(venceu|pego\(\w+\)|tempo\(\w+\))/(\d+)/(\d+)s",l)]
    if not r: continue
    w=[int(t) for _,e,_,t in r if e=="venceu"]
    jobs={}
    for _,e,j,_ in r:
        if e!="venceu": jobs[j]=jobs.get(j,0)+1
    kinds={}
    for _,e,_,_ in r: kinds[e]=kinds.get(e,0)+1
    print(who,len(r),"venceu",len(w),"media",round(s.mean(w)) if w else 0,"mediana",s.median(w) if w else 0,"perdas por tarefas feitas",dict(sorted(jobs.items())),kinds)

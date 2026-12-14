import csv,json,re,statistics
from pathlib import Path
base=Path('/home/zn/asterinas-build-env/op-log-async-overwrite-20261213')
rows=[]
for variant in ['baseline','async']:
 for r in range(1,4):
  for jobs in [4,16]:
   p=base/f'{variant}-r{r}'/f'rnvpce-randwrite-4k-overwrite-j{jobs}.log'
   if not p.exists(): continue
   s=p.read_text(); start=s.find('OVERWRITE_FIO_START'); end=s.find('OVERWRITE_FIO_END',start)
   if start<0 or end<0: continue
   t=s[start:end];j=json.JSONDecoder().raw_decode(t[t.index('{'):])[0]['jobs'][0];w=j['write'];m=re.search(r'start_ns=(\d+) fio_end_ns=(\d+) sync_end_ns=(\d+) umount_status=(\d+)',s)
   if not m:continue
   a,b,c,u=map(int,m.groups());fs=p.with_name(p.stem+'-e2fsck.log');check=re.findall(r'OVERWRITE_E2FSCK_STATUS (\d+)',fs.read_text()) if fs.exists() else []
   rows.append(dict(variant=variant,round=r,jobs=jobs,bytes=w['io_bytes'],bw_mib_s=w['bw_bytes']/1048576,lat_us=w['lat_ns']['mean']/1000,fio_s=(b-a)/1e9,sync_s=(c-b)/1e9,e2e_mib_s=w['io_bytes']/1048576/((c-a)/1e9),fio_error=j['error'],umount=u,e2fsck=check[-1] if check else 'missing'))
out=Path(__file__).resolve().parent.parent
if rows:
 with (out/'results.csv').open('w') as f:
  wr=csv.DictWriter(f,fieldnames=rows[0]);wr.writeheader();wr.writerows(rows)
for v in ['baseline','async']:
 for jobs in [4,16]:
  rr=[x for x in rows if x['variant']==v and x['jobs']==jobs];bw=[x['bw_mib_s'] for x in rr]
  if bw:print(v,jobs,'n',len(bw),'mean',statistics.mean(bw),'range',min(bw),max(bw),'lat_us',statistics.mean(x['lat_us'] for x in rr))

import csv,json,re,sys
from pathlib import Path
writer=csv.writer(sys.stdout)
writer.writerow(['variant','round','jobs','MiB_s','lat_us','sync_ms','fio_runtime_ms','MiB_s_with_sync'])
for log in sorted(Path(sys.argv[1]).glob('*/r[123]/*-j[0-9]*.log')):
    if 'e2fsck' in log.name: continue
    t=log.read_text(errors='replace')
    if log.parents[1].name not in ("A", "B", "C"): continue
    if 'OVERWRITE_COMPLETE' not in t: continue
    m=re.search(r'fio_status=0 start_ns=(\d+) fio_end_ns=(\d+) sync_end_ns=(\d+) umount_status=0',t)
    assert m and 'OVERWRITE_E2FSCK_STATUS 0' in log.with_name(log.stem+'-e2fsck.log').read_text(),log
    s=t.split('OVERWRITE_FIO_START')[-1].split('OVERWRITE_FIO_END')[0]
    w=json.loads(s[s.index('{'):s.rindex('}')+1])['jobs'][0]['write']
    assert w['io_bytes']==67108864
    sync=(int(m[3])-int(m[2]))/1e6
    writer.writerow([log.parents[1].name,log.parent.name,log.stem.split('-j')[-1],round(w['bw_bytes']/2**20,2),round(w['lat_ns']['mean']/1000,2),sync,w['runtime'],round(64000/(w['runtime']+sync),2)])

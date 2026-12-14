# SPDX-License-Identifier: MPL-2.0
import csv, json, re, sys
from pathlib import Path
w=csv.writer(sys.stdout,lineterminator='\n')
w.writerow(['version','mode','round','jobs','MiB_s','lat_us','sync_ms','runtime_ms','with_sync_MiB_s'])
for p in sorted(Path(sys.argv[1]).glob('*/*/r*/*-j[0-9]*.log')):
    if 'e2fsck' in p.name: continue
    text=p.read_text(errors='replace')
    if 'OVERWRITE_COMPLETE' not in text: continue
    m=re.search(r'fio_status=0 start_ns=(\d+) fio_end_ns=(\d+) sync_end_ns=(\d+) umount_status=0',text)
    assert m and 'OVERWRITE_E2FSCK_STATUS 0' in p.with_name(p.stem+'-e2fsck.log').read_text(),p
    assert not re.search('drain failed|panic|migration failed',text,re.I),p
    s=text.split('OVERWRITE_FIO_START')[-1].split('OVERWRITE_FIO_END')[0]
    job=json.loads(s[s.index('{'):s.rindex('}')+1])['jobs'][0]
    a=job['write']
    assert a['io_bytes']==67108864 and job['error']==0
    sync=(int(m[3])-int(m[2]))/1e6
    w.writerow([p.parents[2].name,p.parents[1].name,p.parent.name,p.stem.split('-j')[-1],round(a['bw_bytes']/2**20,2),round(a['lat_ns']['mean']/1000,2),sync,a['runtime'],round(64000/(a['runtime']+sync),2)])

import sys
import json
from concurrent.futures import ThreadPoolExecutor, as_completed
from rkn_checker.cli import main, WHITE_URLS, BLACK_URLS, check_url

if sys.stdout:
    sys.stdout.reconfigure(encoding="utf-8")
if sys.argv[1:2] != ["--progress"]:
    sys.exit(main())

sites = sys.argv[2:]
groups = {"ad_hoc": [(url, url) for url in sites]} if sites else {
    "whitelist": list(WHITE_URLS.items()), "blacklist": list(BLACK_URLS.items())
}
report = {key: [] for key in groups}
total = sum(map(len, groups.values()))
print("0", total, flush=True)
with ThreadPoolExecutor(max_workers=8) as pool:
    jobs = {pool.submit(check_url, name, url, 4): key
            for key, entries in groups.items() for name, url in entries}
    for completed, job in enumerate(as_completed(jobs), 1):
        report[jobs[job]].append(job.result().to_dict())
        print(completed, total, flush=True)
print(json.dumps(report))
